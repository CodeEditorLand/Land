//! # Eliminate::Emit: the one write stage every emitter flows through
//!
//! ## Contract
//!
//! - `Fn(At:&Path, Text:&str, Options:&Options::Struct) -> Result::Type<bool>`:
//!   inline `Text` by `At`'s extension through `Source::Fn`, then write it
//!   through `Hosted::File::Write_Changed`; the answer is whether the bytes on
//!   disk changed.
//! - `Checked(At:&Path, Text:&str, Options:&Options::Struct,
//!   Validate:TypeScript::Validator) -> Result::Type<bool>`: the same with the
//!   script error-count guard through `Source::Checked`.
//! - `MUST` write only when the inlined bytes differ from the file on disk
//!   (mechanism: `Hosted::File::Write_Changed`).
//! - Refuses a parse failure as `Error::Enum::Parse`/`Script` and a write
//!   failure as `Error::Enum::Write` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not render text, choose a path or print a report; the emitter owns
//!   those.
//! - Does not format the inlined text; the emitter formats before calling.
//! - Does not validate the script type-check unless `Checked` is used.
//!
//! Because: an emitter that hands its rendered text to this stage gets
//! elimination and write-if-changed by construction, so no generator repeats
//! them and no later pass has to detect generated files.

use std::path::Path;

use crate::{Options, Result, TypeScript};

/// Inline `Text` by `At`'s extension and write it when the bytes changed.
///
/// # Errors
///
/// Returns `Error::Enum::Parse`/`Script` for unparseable source and
/// `Error::Enum::Write` when the write fails.
pub fn Fn(At:&Path, Text:&str, Options:&Options::Struct) -> Result::Type<bool> {
	let FilePath = At.to_string_lossy();

	let Done = crate::Source::Fn(Text, &FilePath, Options)?;

	Write(At, Done.as_deref().unwrap_or(Text))
}

/// Inline `Text` with the script error-count guard and write it when the bytes
/// changed.
///
/// # Errors
///
/// Returns `Error::Enum::Parse`/`Script` for unparseable source and
/// `Error::Enum::Write` when the write fails.
pub fn Checked(
	At:&Path,

	Text:&str,

	Options:&Options::Struct,

	Validate:TypeScript::Validator,
) -> Result::Type<bool> {
	let FilePath = At.to_string_lossy();

	let Done = crate::Source::Checked(Text, &FilePath, Options, Validate)?;

	Write(At, Done.as_deref().unwrap_or(Text))
}

/// Write `Text` to `At` when the bytes differ.
fn Write(At:&Path, Text:&str) -> Result::Type<bool> {
	Hosted::File::Write_Changed(At, Text).map_err(|Why| {
		crate::Error::Enum::Write { Path:At.display().to_string(), Source:Why }
	})
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// A unique scratch file path for one test.
	fn Scratch(Name:&str) -> std::path::PathBuf {
		let Dir = std::env::temp_dir()
			.join(format!("eliminate-emit-{}-{Name}", std::process::id()));

		let _ = std::fs::create_dir_all(&Dir);

		Dir.join(Name)
	}

	/// A Rust file is inlined on write and a second emit reports unchanged.
	#[test]
	fn RustInlinedAndChanged() {
		let At = Scratch("Out.rs");

		let _ = std::fs::remove_file(&At);

		let Source = "fn f() { let X = 5; g(X); }\n";

		let Changed =
			Fn(&At, Source, &Options::Struct::Default()).expect("emit");

		assert!(Changed);

		let Written = std::fs::read_to_string(&At).expect("read");

		assert!(Written.contains("g(5)"));

		assert!(!Written.contains("let X"));

		let Again =
			Fn(&At, Source, &Options::Struct::Default()).expect("again");

		assert!(!Again, "second emit must report unchanged");

		let _ = std::fs::remove_file(&At);
	}

	/// A TypeScript file is inlined by extension through the same stage.
	#[test]
	fn ScriptInlined() {
		let At = Scratch("Out.ts");

		let _ = std::fs::remove_file(&At);

		let Source = "function f() { const X = 5; g(X); }\n";

		let Changed =
			Fn(&At, Source, &Options::Struct::Default()).expect("emit");

		assert!(Changed);

		let Written = std::fs::read_to_string(&At).expect("read");

		assert!(Written.contains("g(5)"));

		let _ = std::fs::remove_file(&At);
	}

	/// A parse failure is refused and the file is not created.
	#[test]
	fn ParseFailureRefusedAndNotWritten() {
		let At = Scratch("Bad.rs");

		let _ = std::fs::remove_file(&At);

		let Out = Fn(&At, "fn f( {", &Options::Struct::Default());

		assert!(Out.is_err());

		assert!(!At.exists());
	}

	/// A validator that rejects any text containing `g(f())` refuses the
	/// rewrite, so the file keeps the original binding.
	#[test]
	fn CheckedRefusesValidatorRegression() {
		fn Validate(
			Text:&str,

			_:&std::path::Path,
		) -> Option<std::collections::BTreeMap<String, usize>> {
			let mut Counts = std::collections::BTreeMap::new();

			if Text.contains("g(f())") {
				Counts.insert("TS1".to_string(), 1);
			}

			Some(Counts)
		}

		let At = Scratch("Checked.ts");

		let _ = std::fs::remove_file(&At);

		let Source = "function f() { const X = f(); g(X); }\n";

		let Changed =
			Checked(&At, Source, &Options::Struct::Default(), Validate)
				.expect("emit");

		assert!(Changed);

		let Written = std::fs::read_to_string(&At).expect("read");

		assert!(Written.contains("const X"), "got: {Written}");

		assert!(!Written.contains("g(f())"));

		let _ = std::fs::remove_file(&At);
	}
}

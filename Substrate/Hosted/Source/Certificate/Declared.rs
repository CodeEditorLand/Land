//! # Hosted::Certificate::Declared: generic declared input/output row classification and construction
//!
//! ## Contract
//!
//! - `Vocabulary`: the caller-owned declared-path policy: `Clean(Declared)`
//!   (trim and strip ledger annotations), `Pathish(Text)` (whether a declaration
//!   looks like a path or is a symbolic input) and `Is_Build_Only(Path)` (the
//!   output commit policy: `BuildOnly` when true, `CheckedIn` otherwise).
//! - `Source`: the digest source for declared rows: `File`, `Directory`,
//!   `Glob` and `Section` lookups; `Resolver_Source` wraps one
//!   `Hosted::Certificate::Resolver` with the canonical `Hosted::Digest::Tree`
//!   file/directory/glob reads, and `Hosted::Certificate::Session::Struct`
//!   implements it with its memoized reads.
//! - `Input(Root, Source, Vocabulary, Declared) -> DigestRow`: clean the
//!   declaration; an empty, non-pathish non-glob or annotation-only declaration
//!   is `Symbolic`; a `Target/Knowledge.redb#<Section>` declaration resolves
//!   through `Source::Section` as a `File` row when it yields a digest; an
//!   existing file is `File`, an existing directory is `Directory`, a glob
//!   declaration is `Glob`; every other pathish declaration is `Missing` and
//!   every other non-pathish one is `Symbolic`.
//! - `Inputs(Root, Source, Vocabulary, Declared) -> Vec<DigestRow>`: one
//!   classified input row per declaration in declaration order.
//! - `Output(Root, Source, Vocabulary, Declared) -> DigestRow`: one declared
//!   output row: the policy is `Vocabulary::Is_Build_Only` on the path before
//!   `#`; a `Target/Knowledge.redb#<Section>` selector resolves through
//!   `Source::Section` (`Section` or `Missing`), an existing file is `Section`
//!   for a `file#selector` declaration or `File` otherwise, an existing
//!   directory is `Directory`, and anything absent is `Missing` with an empty
//!   digest; `Path` keeps the whole declaration including any selector.
//! - `MUST` keep the exact declared-row shapes, kinds and policy spelling of
//!   the provenance ledger.
//!
//! ## Limits
//!
//! - In-memory projection only; path cleaning and policy vocabulary stay with
//!   the caller's `Vocabulary`, section codecs and derived snapshots stay with
//!   the caller's `Resolver`/`Source`, and output state checking stays with
//!   `Output_State`.

use std::path::Path;

use super::{DigestRow, Resolver::Resolver, Row_State};

/// Caller-owned declared-path vocabulary for row construction.
pub trait Vocabulary: Sync {
	/// The canonical declared path: trimmed with any ledger annotation removed.
	fn Clean(&self, Declared: &str) -> String;

	/// Whether a declaration looks like a path rather than a symbolic input.
	fn Pathish(&self, Text: &str) -> bool;

	/// Whether an output path is per-build only (`BuildOnly`).
	fn Is_Build_Only(&self, Path: &str) -> bool;
}

/// The digest source for declared input/output row construction.
pub trait Source: Sync {
	/// Digest one existing file.
	fn File(&self, Full: &Path) -> Option<(String, u64)>;

	/// Digest one existing directory tree.
	fn Directory(&self, Full: &Path) -> Option<(String, u64)>;

	/// Digest one root-relative glob pattern.
	fn Glob(&self, Root: &Path, Pattern: &str) -> Option<(String, u64)>;

	/// Resolve one section selector; `None` when no owner defines it.
	fn Section(
		&self,

		Root: &Path,

		Selector: &str,
	) -> Option<Result<(String, u64), String>>;
}

/// Canonical `Hosted::Digest::Tree` source with resolver-owned sections.
pub struct Resolver_Source<'a> {
	Resolver: &'a dyn Resolver,
}

impl<'a> Resolver_Source<'a> {
	/// Wrap one resolver as the declared-row digest source.
	pub fn New(Resolver: &'a dyn Resolver) -> Self {
		Resolver_Source { Resolver }
	}
}

impl Source for Resolver_Source<'_> {
	fn File(&self, Full: &Path) -> Option<(String, u64)> {
		crate::Digest::Tree::File(Full).ok()
	}

	fn Directory(&self, Full: &Path) -> Option<(String, u64)> {
		crate::Digest::Tree::Directory(Full).ok()
	}

	fn Glob(&self, Root: &Path, Pattern: &str) -> Option<(String, u64)> {
		crate::Digest::Tree::Glob(Root, Pattern).ok()
	}

	fn Section(
		&self,

		Root: &Path,

		Selector: &str,
	) -> Option<Result<(String, u64), String>> {
		self.Resolver.Resolve(&Row_State::Section_Row(Selector), Root)
	}
}

fn Symbolic(Path: &str) -> DigestRow {
	DigestRow {
		Path: Path.to_string(),

		Kind: String::from("Symbolic"),

		SHA256: String::new(),

		Bytes: 0,

		Policy: String::new(),
	}
}

fn Missing(Path: &str) -> DigestRow {
	DigestRow {
		Path: Path.to_string(),

		Kind: String::from("Missing"),

		SHA256: String::new(),

		Bytes: 0,

		Policy: String::new(),
	}
}

/// Classify and digest one declared input row.
pub fn Input(
	Root: &Path,

	Source: &dyn Source,

	Vocabulary: &dyn Vocabulary,

	Declared: &str,
) -> DigestRow {
	let Path = Vocabulary.Clean(Declared);

	let Has_Glob = Path.contains('*') || Path.contains('?');

	if Path.is_empty()
		|| (!Vocabulary.Pathish(&Path) && !Has_Glob)
		|| (Path.contains(' ') && !Path.contains('/'))
	{
		return Symbolic(&Path);
	}

	if crate::Store_Path::Has_Selector(&Path) {
		if let Some(Ok((SHA, Bytes))) = Source.Section(Root, &Path) {
			return DigestRow {
				Path: Path,

				Kind: String::from("File"),

				SHA256: SHA,

				Bytes,

				Policy: String::new(),
			};
		}
	}

	let Full = Root.join(&Path);

	if Full.is_file() {
		if let Some((SHA, Bytes)) = Source.File(&Full) {
			return DigestRow {
				Path: Path,

				Kind: String::from("File"),

				SHA256: SHA,

				Bytes,

				Policy: String::new(),
			};
		}
	}

	if Full.is_dir() {
		if let Some((SHA, Bytes)) = Source.Directory(&Full) {
			return DigestRow {
				Path: Path,

				Kind: String::from("Directory"),

				SHA256: SHA,

				Bytes,

				Policy: String::new(),
			};
		}
	}

	if Has_Glob {
		if let Some((SHA, Bytes)) = Source.Glob(Root, &Path) {
			return DigestRow {
				Path: Path,

				Kind: String::from("Glob"),

				SHA256: SHA,

				Bytes,

				Policy: String::new(),
			};
		}
	}

	match Vocabulary.Pathish(&Path) {
		true => Missing(&Path),

		false => Symbolic(&Path),
	}
}

/// Classify and digest every declared input in declaration order.
pub fn Inputs(
	Root: &Path,

	Source: &dyn Source,

	Vocabulary: &dyn Vocabulary,

	Declared: &[&str],
) -> Vec<DigestRow> {
	Declared
		.iter()
		.map(|Each| Input(Root, Source, Vocabulary, Each))
		.collect()
}

/// Classify and digest one declared output row.
pub fn Output(
	Root: &Path,

	Source: &dyn Source,

	Vocabulary: &dyn Vocabulary,

	Declared: &str,
) -> DigestRow {
	let (Path, Section) = match Declared.split_once('#') {
		Some((Path, _)) => (Path, true),

		None => (Declared, false),
	};

	let Policy = match Vocabulary.Is_Build_Only(Path) {
		true => "BuildOnly",

		false => "CheckedIn",
	};

	let Full = Root.join(Path);

	let (Kind, SHA, Bytes) = if Section && Path == crate::Store_Path::Const {
		match Source.Section(Root, Declared) {
			Some(Ok((SHA, Bytes))) => ("Section", SHA, Bytes),

			_ => ("Missing", String::new(), 0),
		}
	} else if Full.is_file() {
		match Source.File(&Full) {
			Some((SHA, Bytes)) => {
				(
					match Section {
						true => "Section",

						false => "File",
					},
					SHA,
					Bytes,
				)
			},

			None => ("Missing", String::new(), 0),
		}
	} else if Full.is_dir() {
		match Source.Directory(&Full) {
			Some((SHA, Bytes)) => ("Directory", SHA, Bytes),

			None => ("Missing", String::new(), 0),
		}
	} else {
		("Missing", String::new(), 0)
	};

	DigestRow {
		Path: Declared.to_string(),

		Kind: Kind.to_string(),

		SHA256: SHA,

		Bytes,

		Policy: Policy.to_string(),
	}
}

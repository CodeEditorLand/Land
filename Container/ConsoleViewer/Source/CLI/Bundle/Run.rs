//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<(), String>`: dispatch each parsed verb
//!   to the helper that owns it; `None` is refused because `Write` needs
//!   `--Binary` and `--Assets`.
//! - `MUST` cover every `CLI::Verb::Enum` variant with a named arm (mechanism:
//!   exhaustive `match`).
//! - `MUST` place the bundler cache beside the bundle, not in the platform
//!   cache directory (mechanism: `BundlerConfig::cache_dir`).
//! - Refuses a missing binary or a failed bundle (mechanism: `Result<(),
//!   String>`).
//!
//! ## Limits
//!
//! - The bundle is keyed by content hashes baked into that exact binary; a
//!   bundle made from any other build cannot serve it.
//!
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.
//!
//! Implementation detail: `Write` is a private helper used by the `Write` arm
//! alone.

use std::path::Path;

use crate::CLI::Verb::Enum;

/// Scan the binary and write the asset bundle beside it.
fn Write(Binary:&Path, Out:&Path) -> Result<(), String> {

	let Bytes = std::fs::read(Binary)
		.map_err(|Cause| format!("{}: {Cause}", Binary.display()))?;

	let Config =
		topcoat_asset::BundlerConfig::new().cache_dir(Out.join(".cache"));

	let Bundler = topcoat_asset::Bundler::new(&Config);

	Bundler
		.bundle(&Bytes, Out)
		.map_err(|Cause| format!("bundle refused: {Cause}"))?;

	println!("Bundle: {} -> {}", Binary.display(), Out.display());

	Ok(())
}

/// Dispatch one parsed verb to the helper that owns it.
///
/// # Errors
///
/// Returns a message when the verb is absent or the bundle fails.
pub fn Fn(Verb:Option<Enum>) -> Result<(), String> {

	match Verb {
		Some(Enum::Write { Binary, Assets }) => Write(&Binary, &Assets),

		None => {
			Err(String::from(
				"Bundle needs a verb: Write --Binary <path> --Assets <dir>",
			))
		},
	}
}

//! # Hosted::CLI_Version: the shared CLI version constant
//!
//! ## Contract
//!
//! - `CLI_Version!()`: expands the CLI module's `Identity` constant (the
//!   string `--version` prints) through `Hosted::Build_Version!`, so the CLI
//!   version line reads `LAND_BUILD_IDENTITY` when the build script emitted
//!   it and falls back to `CARGO_PKG_VERSION` otherwise.
//! - `MUST` expand in the caller's crate and module so each binary reads its
//!   own build identity at compile time (mechanism: `env!`/`option_env!` in
//!   the caller's crate).
//! - `MUST` stay a compile-time constant with no runtime read.
//!
//! ## Limits
//!
//! - Does not format the value; `clap` prints it after the program name.
//! - A binary that requires a build identity at compile time (for example
//!   Maintain with its `Identity::Const`/`Record::Const` leaves) keeps its
//!   own required `env!` constants instead of the fallback form.
//!
//! Because: every CLI carried the same `Version.rs` scaffold; one macro keeps
//! the version rule beside `Build_Version!` and `CLI_Main!`.

/// Expands the CLI `Identity` version constant in the calling module.
#[macro_export]
macro_rules! CLI_Version {
	() => {
		$crate::Build_Version!();
	};
}

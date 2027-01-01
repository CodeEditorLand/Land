//! # Hosted::BuildVersion: the compile-time version constant
//!
//! ## Contract
//!
//! - `Build_Version!()`: expands `Identity` (the string `--version` prints)
//!   from `LAND_BUILD_IDENTITY` when the build script emitted it, otherwise
//!   from `CARGO_PKG_VERSION`.
//! - `MUST` expand `env!`/`option_env!` in the caller's crate so each binary
//!   reads its own build script's `cargo:rustc-env` values (mechanism: macro
//!   expansion).
//! - `MUST` be a compile-time constant with no runtime read (mechanism:
//!   `env!`/`option_env!`).
//!
//! ## Limits
//!
//! - Does not format the value; `clap` prints it after the program name.
//! - Does not define `Record`; only crates that capture a full build identity
//!   expose the JSON record.
//!
//! Because: every binary carried the same `CLI/Version.rs` constant; one macro
//! keeps the fallback rule and the env names in one place.

/// Expands the `Identity` version constant in the calling module.
#[macro_export]
macro_rules! Build_Version {

	() => {
		/// The version string `--version` prints after the program name.
		pub const Identity: &str = match option_env!("LAND_BUILD_IDENTITY") {
			Some(Value) => Value,

			None => env!("CARGO_PKG_VERSION"),
		};
	};
}

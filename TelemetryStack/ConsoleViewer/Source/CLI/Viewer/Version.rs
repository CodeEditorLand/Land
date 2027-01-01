//! # CLI::Version: the identity this binary was built with
//!
//! ## Contract
//!
//! - `Identity`: the version string `--version` prints, from
//!   `CARGO_PKG_VERSION`.
//! - `MUST` be a compile-time constant with no runtime read (mechanism:
//!   `env!`).
//!
//! ## Limits
//!
//! - Does not format the value; `clap` prints it after the program name.
//!
//! Because: the CLI layer owns the version line, so `CLI::Root::ViewerRoot`
//! names one constant instead of repeating `env!` in its attribute.

/// The version string `--version` prints after the program name.
pub const Identity: &str = env!("CARGO_PKG_VERSION");

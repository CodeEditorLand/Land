//! # Hosted::Environment::Home: the one user-home root resolver
//!
//! ## Contract
//!
//! - `Platform() -> Option<PathBuf>`: the platform home directory
//!   (`dirs::home_dir` on native targets; `None` on wasm).
//! - `Fn() -> Option<PathBuf>`: `Platform()` then `HOME` then `USERPROFILE`.
//! - `Env_String() -> Option<String>`: `HOME` then `USERPROFILE` as Unicode.
//! - `Env_OS() -> Option<OsString>`: `HOME` then `USERPROFILE` as OS strings.
//! - `Path_OS() -> Option<OsString>`: `Platform()` then `Env_OS()`.
//! - `MUST` read environment names through `Environment::Read`; no raw
//!   `std::env` read lives here.
//!
//! ## Limits
//!
//! - Resolution only; callers own joining product leaves
//!   (`Common::Profile::Layout::Home::DataDirectory`) and directory creation.
//! - `USERPROFILE` is not a Registry row and `HOME` is `Typed::HOME`; callers
//!   that intentionally read only one spelling (for example Windows install
//!   paths) keep that explicit.

/// The platform home directory, or `None` when the platform has none.
pub fn Platform() -> Option<PathBuf> {
	#[cfg(not(target_family = "wasm"))]
	{
		dirs::home_dir()
	}

	#[cfg(target_family = "wasm")]
	{
		None
	}
}

/// The home root from the process environment: `HOME`, then `USERPROFILE`.
pub fn Env_String() -> Option<String> {
	super::Read::String(super::Typed::HOME)
		.or_else(|| super::Read::String("USERPROFILE"))
}

/// The OS-string home root from the process environment: `HOME`, then
/// `USERPROFILE`.
pub fn Env_OS() -> Option<OsString> {
	super::Read::OS(super::Typed::HOME).or_else(|| super::Read::OS("USERPROFILE"))
}

/// The full home resolution order: `Platform()`, `HOME`, `USERPROFILE`.
pub fn Fn() -> Option<PathBuf> {
	Platform().or_else(|| Env_String().map(PathBuf::from))
}

/// The OS-string full order: `Platform()`, `HOME`, `USERPROFILE`.
pub fn Path_OS() -> Option<OsString> {
	Platform().map(OsString::from).or_else(Env_OS)
}

use std::ffi::OsString;
use std::path::PathBuf;

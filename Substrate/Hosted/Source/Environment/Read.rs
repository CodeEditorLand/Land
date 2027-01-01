//! # Hosted::Environment::Read: the only raw process-environment read owner
//!
//! ## Contract
//!
//! - `String(<Name>) -> Option<String>`, `OS(<Name>) -> Option<OsString>`,
//!   `Vars() -> Vec<(String, String)>` and `Variables_OS() -> Vec<(OsString,
//!   OsString)>` are the only raw `std::env::var`/`std::env::var_os`/
//!   `std::env::vars`/`std::env::vars_os` calls in first-party Rust; every
//!   typed accessor in `Environment::Typed` delegates here.
//! - `Boolean(<Name>, <Default>) -> bool`: trims and folds ASCII case;
//!   `1`/`true`/`on`/`yes`/`enabled` are true,
//!   `0`/`false`/`off`/`no`/`disabled` are false, anything else is `Default`.
//! - `Integer(<Name>) -> Option<u64>`: trimmed base-10 parse; unparsable is
//!   `None`.
//! - `Enum(<Name>, <Allowed>, <Default>) -> &'static str`: trimmed exact match
//!   against `Allowed`; anything else is `Default`.
//! - `MUST NOT` cache values; each call reads the current process environment.
//!
//! ## Limits
//!
//! - `String` uses `std::env::var`, so a non-Unicode value reads as `None`; use
//!   `OS` for path values that may be non-Unicode.
//! - `Enum` matches case-sensitively; callers that accept variants fold case
//!   before calling or keep their own parsing.

/// The raw value of one environment variable, or `None` when unset or not
/// Unicode.
pub fn String(Name: &str) -> Option<String> { std::env::var(Name).ok() }

/// The raw OS value of one environment variable, or `None` when unset.
pub fn OS(Name: &str) -> Option<std::ffi::OsString> { std::env::var_os(Name) }

/// Every process environment entry as name/value pairs.
pub fn Vars() -> Vec<(String, String)> { std::env::vars().collect() }

/// Every process environment entry as raw OS name/value pairs, preserving
/// non-Unicode values for callers that lossy-convert themselves.
pub fn Variables_OS() -> Vec<(std::ffi::OsString, std::ffi::OsString)> {
	std::env::vars_os().collect()
}

/// A boolean switch: recognised true/false spellings, else `Default`.
pub fn Boolean(Name: &str, Default: bool) -> bool {
	match String(Name) {
		Some(Value) => {
			match Value.trim().to_ascii_lowercase().as_str() {
				"1" | "true" | "on" | "yes" | "enabled" => true,

				"0" | "false" | "off" | "no" | "disabled" => false,

				_ => Default,
			}
		},

		None => Default,
	}
}

/// An unsigned integer value, or `None` when unset or unparsable.
pub fn Integer(Name: &str) -> Option<u64> {
	String(Name).and_then(|Value| Value.trim().parse::<u64>().ok())
}

/// One of the allowed string values, else `Default`.
pub fn Enum(
	Name: &str,

	Allowed: &[&'static str],

	Default: &'static str,
) -> &'static str {
	String(Name)
		.and_then(|Value| {
			let Trimmed = Value.trim();

			Allowed.iter().copied().find(|Each| *Each == Trimmed)
		})
		.unwrap_or(Default)
}

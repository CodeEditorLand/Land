//! # Hosted::Environment::Toolchain::Requirement: one required tool version
//!
//! ## Contract
//!
//! - `Requirement::{Any, Exact, Minimum, Channel}`: no constraint, an exact
//!   version, a minimum version or a channel word such as `nightly`.
//! - `Satisfies(Observed)`: pure comparison over the observed probe text;
//!   `Channel` matches case-insensitively inside the observed text, `Exact` and
//!   `Minimum` parse versions, and `Any` always matches.
//! - `Text`: stable requirement text for diagnostics and Build Plan rows.
//!
//! ## Limits
//!
//! - No semver range grammar; callers with package engine ranges keep their own
//!   range checker and ask this resolver only for the host version text.

/// One required tool version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Requirement {

	/// No version constraint.
	Any,

	/// Exactly this version.
	Exact(&'static str),

	/// At least this version.
	Minimum(&'static str),

	/// This toolchain channel word (`nightly`, `stable`, ...).
	Channel(&'static str),
}

impl Requirement {

	/// Stable requirement text for diagnostics and Build Plan rows.
	pub fn Text(self) -> &'static str {
		match self {
			Requirement::Any => "any",

			Requirement::Exact(Value) => Value,

			Requirement::Minimum(Value) => Value,

			Requirement::Channel(Value) => Value,
		}
	}

	/// Whether the observed version text satisfies this requirement.
	pub fn Satisfies(self, Observed:&str) -> bool {
		match self {
			Requirement::Any => true,

			Requirement::Channel(Channel) => {
				Observed
					.to_ascii_lowercase()
					.contains(&Channel.to_ascii_lowercase())
			},

			Requirement::Exact(Text) => {
				match (Version::Parse(Text), Version::Parse(Observed)) {
					(Some(Required), Some(Observed)) => Required == Observed,

					_ => {
						Normalize(Observed)
							.eq_ignore_ascii_case(&Normalize(Text))
					},
				}
			},

			Requirement::Minimum(Text) => {
				match (Version::Parse(Text), Version::Parse(Observed)) {
					(Some(Required), Some(Observed)) => Observed >= Required,

					_ => false,
				}
			},
		}
	}
}

/// Trim and strip one leading `v` from version text.
fn Normalize(Text:&str) -> String {

	Text.trim().trim_start_matches('v').to_string()
}

use super::Version::Version;

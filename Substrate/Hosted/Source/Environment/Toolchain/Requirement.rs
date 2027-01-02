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
//! - `Node_Minimum_Text` and `Node_Minimum`: the one runtime Node warning floor
//!   (`"20"`, `Minimum("20")`); `Node_Minimum_Override` names the `Require`
//!   environment override. `Node_Major_Required`, `Node_Major` and
//!   `Node_Minimum_Warning` are the pure major-only policy: a parseable
//!   override wins, the default row major is 20, and an unparseable observed
//!   version never warns.
//!
//! ## Limits
//!
//! - No semver range grammar; callers with package engine ranges keep their own
//!   range checker and ask this resolver only for the host version text.
//! - The Node minimum is the runtime extension-host warning floor, not a build
//!   requirement; `Maintain::Dependency::Toolchain::Required(Tool::Node)` keeps
//!   the exact build pin.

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
	pub fn Satisfies(self, Observed: &str) -> bool {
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

/// Stable text of the runtime Node minimum (`20`).
pub const Node_Minimum_Text: &str = "20";

/// The minimum Node.js requirement the bundled extension host warns below.
pub const Node_Minimum: Requirement = Requirement::Minimum(Node_Minimum_Text);

/// Environment variable overriding the runtime Node minimum major.
pub const Node_Minimum_Override: &str = "Require";

/// The required Node major: a parseable `Override` wins, otherwise the
/// `Node_Minimum` row major.
pub fn Node_Major_Required(Override: Option<&str>) -> u32 {
	match Override.and_then(|Raw| Raw.parse::<u32>().ok()) {
		Some(Major) => Major,

		None => Node_Minimum_Text
			.split('.')
			.next()
			.and_then(|Each| Each.parse::<u32>().ok())
			.unwrap_or(0),
	}
}

/// The parsed major of one observed Node version text; `None` when no numeric
/// major is present.
pub fn Node_Major(Observed: &str) -> Option<u32> {
	Observed
		.trim_start_matches('v')
		.split('.')
		.next()
		.and_then(|Each| Each.parse::<u32>().ok())
}

/// The `Required` major to warn about when observed Node text parses below the
/// runtime minimum; `None` when it satisfies the minimum or cannot be parsed.
pub fn Node_Minimum_Warning(Observed: &str, Override: Option<&str>) -> Option<u32> {
	let Required = Node_Major_Required(Override);

	match Node_Major(Observed) {
		Some(Major) if Major < Required => Some(Required),

		_ => None,
	}
}

/// Trim and strip one leading `v` from version text.
fn Normalize(Text: &str) -> String {
	Text.trim().trim_start_matches('v').to_string()
}

#[cfg(test)]
mod Test {
	use super::{
		Node_Major, Node_Major_Required, Node_Minimum, Node_Minimum_Override,
		Node_Minimum_Text, Node_Minimum_Warning, Requirement,
	};

	#[test]
	fn Node_Minimum_Row_And_Override_Text() {
		assert_eq!(Node_Minimum, Requirement::Minimum("20"));

		assert_eq!(Node_Minimum_Text, "20");

		assert_eq!(Node_Minimum.Text(), "20");

		assert_eq!(Node_Minimum_Override, "Require");
	}

	#[test]
	fn Node_Minimum_Warning_Preserves_Major_Only_Bounds() {
		assert_eq!(Node_Major_Required(None), 20);

		assert_eq!(Node_Major_Required(Some("24")), 24);

		assert_eq!(Node_Major_Required(Some("not-a-major")), 20);

		assert_eq!(Node_Major("v20.15.0"), Some(20));

		assert_eq!(Node_Major("24.22.3"), Some(24));

		assert_eq!(Node_Major("unknown"), None);

		assert_eq!(Node_Minimum_Warning("20.15.0", None), None);

		assert_eq!(Node_Minimum_Warning("19.9.9", None), Some(20));

		assert_eq!(Node_Minimum_Warning("v19.0.0", Some("24")), Some(24));

		assert_eq!(Node_Minimum_Warning("24.0.0", Some("24")), None);

		assert_eq!(Node_Minimum_Warning("unknown", None), None);

		assert_eq!(Node_Minimum_Warning("19.0.0", Some("bogus")), Some(20));
	}
}

use super::Version::Version;

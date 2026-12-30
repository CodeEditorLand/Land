//! # Reactor::Coverage::RuleKind: how a rule matches a method name
//!
//! ## Contract
//!
//! - `Exact(value)` matches a method equal to `value`.
//! - `Namespace(value)` matches when the leading segment before the first `:`
//!   or `.` equals `value` (or the whole method when it has neither).
//! - `Prefix(value)` matches a method starting with `value`.
//! - `Suffix(value)` matches a method ending with `value`.
//! - `Predicate(function)` matches when the predicate accepts the method and
//!   flags.
//! - `matches` MUST return the match specificity (matched text length, `0` for
//!   predicates, saturating at `u16::MAX`) or `None`.
//! - `tier` MUST rank `Exact` (4) above `Namespace` and `Prefix` (3), above
//!   `Suffix` (2), above `Predicate` (1).
//!
//! ## Limits
//!
//! - Predicates receive only the method name and flags, never arguments.
//! - Matching is case-sensitive.

/// How a rule matches a method name.
#[derive(Clone, Copy, Debug)]
pub enum RuleKind {

	/// Match one exact method name.
	Exact(&'static str),

	/// Match one leading namespace segment.
	Namespace(&'static str),

	/// Match a leading prefix.
	Prefix(&'static str),

	/// Match a trailing suffix.
	Suffix(&'static str),

	/// Match when a predicate accepts the method and flags.
	Predicate(fn(&str, Flags) -> bool),
}

impl RuleKind {

	/// The match specificity when this kind matches, or `None`.
	pub fn matches(&self, method:&str, flags:Flags) -> Option<u16> {
		match self {
			Self::Exact(value) => {
				match method == *value {
					true => Some(Specificity(value.len())),

					false => None,
				}
			},

			Self::Namespace(value) => {
				match namespace_of(method) == *value {
					true => Some(Specificity(value.len())),

					false => None,
				}
			},

			Self::Prefix(value) => {
				match method.starts_with(*value) {
					true => Some(Specificity(value.len())),

					false => None,
				}
			},

			Self::Suffix(value) => {
				match method.ends_with(*value) {
					true => Some(Specificity(value.len())),

					false => None,
				}
			},

			Self::Predicate(predicate) => {
				match predicate(method, flags) {
					true => Some(0),

					false => None,
				}
			},
		}
	}

	/// The priority tier of this kind; higher wins before specificity.
	pub fn tier(&self) -> u8 {
		match self {
			Self::Exact(_) => 4,

			Self::Namespace(_) | Self::Prefix(_) => 3,

			Self::Suffix(_) => 2,

			Self::Predicate(_) => 1,
		}
	}

	/// A stable label for the kind of match.
	pub fn as_str(&self) -> &'static str {
		match self {
			Self::Exact(_) => "Exact",

			Self::Namespace(_) => "Namespace",

			Self::Prefix(_) => "Prefix",

			Self::Suffix(_) => "Suffix",

			Self::Predicate(_) => "Predicate",
		}
	}
}

/// Clamp a matched-text length into the `u16` specificity range.
fn Specificity(Length:usize) -> u16 {

	u16::try_from(Length).unwrap_or(u16::MAX)
}

/// The leading namespace segment of a method name.
pub fn namespace_of(method:&str) -> &str {

	match method.find(|character| character == ':' || character == '.') {
		Some(index) => &method[..index],

		None => method,
	}
}

use super::Flags;

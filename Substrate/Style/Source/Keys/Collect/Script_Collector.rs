//! # Style::Keys::Collect::Script_Collector: the script AST walk
//!
//! ## Contract
//!
//! - `CollectScript_Collector` collects object literals whose properties are
//!   all static keys.
//! - `ImplVisit` implements the OXC AST visit.
//!
//! ## Limits
//!
//! - A container with fewer than two entries or a spread/computed key is
//!   skipped.

pub mod ImplVisit;

/// The script AST walk: object literals whose properties are all static.
pub(super) struct CollectScript_Collector<'a> {
	pub(super) Source: &'a str,

	pub(super) Containers: Vec<Object_Literal::KeysObject_Literal>,
}

use super::super::Object_Literal;

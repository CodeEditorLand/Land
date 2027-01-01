//! # Eliminate::Transform::Apply::PreservePass::Locator: find the one const read

/// The visitor that finds the one statement read of the const.
pub(super) struct PreservePassLocator<'a> {
	/// The const's name.
	pub(super) Name: &'a str,

	/// The const's expression.
	pub(super) Init: &'a syn::Expr,

	/// The located read, once found.
	pub(super) Found: Option<Find::LocateFind>,
}

mod Visit;

use crate::Transform::Locate::Find;

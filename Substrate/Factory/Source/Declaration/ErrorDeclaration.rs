//! # Factory::Declaration::ErrorDeclaration: one authored error declaration
//!
//! ## Contract
//!
//! - `DeclarationErrorDeclaration`: the stable code, message key and extras of
//!   one error declaration.
//!
//! ## Limits
//!
//! - A plain data shape; uniqueness is enforced by `Errors::Fn`.

/// One authored error declaration: the stable code, message key and extras.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationErrorDeclaration {
	/// The error enum variant name.
	pub Name: String,

	/// The stable `Land.Owner.Domain.Condition` code.
	pub Code: String,

	/// The kebab-case message id.
	pub Message: String,

	/// Every field as authored, including `Code` and `Message`.
	pub Field: Vec<super::Binding::DeclarationBinding>,
}

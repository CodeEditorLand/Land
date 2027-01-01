//! # Factory::Declaration::Binding: one declaration field
//!
//! ## Contract
//!
//! - `DeclarationBinding`: one field of a declaration, a name and its
//!   literal/token text.
//!
//! ## Limits
//!
//! - A plain data shape; values stay unquoted as authored.

/// One field of a declaration: a name and its literal/token text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationBinding {
	pub Name: String,

	pub Value: String,
}

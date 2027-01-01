//! # Eliminate::Transform::Locate::Find::Struct_Finder: the visitor that locates one identifier

/// The visitor that locates one identifier occurrence.
pub(super) struct FindStruct_Finder<'a> {
	/// The identifier name to locate.
	pub(super) Target: &'a str,

	/// The initialiser that will replace the read, used for the wrap rule.
	pub(super) Initializer: &'a Expr,

	/// The located read, once the visitor has found one.
	pub(super) Found: Option<Located>,

	/// True while the visitor is inside an operand position.
	pub(super) InOperand: bool,

	/// True while the visitor is inside a borrowing position.
	pub(super) InBorrow: bool,

	/// True while the visitor is descending into the base of an index
	/// expression, where a block replacement must be parenthesised.
	pub(super) InIndexBase: bool,

	/// The last path segment of the macro whose tokens are being searched.
	pub(super) MacroName: Option<String>,
}

mod Borrowed;

mod MacroName;

mod Search_Tokens;

mod Visit;

use syn::Expr;

use super::LocateFind as Located;

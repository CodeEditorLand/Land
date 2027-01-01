//! # Eliminate::Transform::Locate::Find: where the one read sits in a statement
//!
//! ## Contract
//!
//! - `LocateFind`: the `Span` of the identifier token, and the flags `Wrap`
//!   (parenthesise the replacement), `Shorthand` (write `X: <init>`), `Literal`
//!   (a `{X}` format capture: the span covers the literal), `Borrow` (the read
//!   borrows, so an impure initialiser must not be spliced there) and `Macro`
//!   (the read sits inside a macro token stream, where only a literal or a bare
//!   path may be spliced).
//! - `Fn::Fn(Stmt:&Stmt, Target:&str, Initializer:&Expr) -> Option<Struct>`:
//!   locate the first read of `Target` in `Stmt`, or return `None`.
//! - `Is_Quote::Fn(Mac:&Macro) -> bool`: whether the macro is `quote!` or
//!   `quote_spanned!`, whose token stream is interpolation and never a splice
//!   site.
//! - `MUST` stop at the first match (mechanism: `Found` guard).
//! - `MUST` infer `Borrow` inside a macro token stream from the neighbouring
//!   tokens (`&`, `&mut`, `*`, `.`, `[`) because the AST visitor never walks
//!   those tokens (mechanism: `Struct_Finder::Borrowed::Fn`).
//! - `MUST` splice only a bare single-segment path into a `{X}` format capture:
//!   the capture grammar accepts an identifier, never a literal or a
//!   multi-segment path (mechanism: `Path.path.get_ident()`).
//! - `MUST` skip an inner block or closure that re-declares `Target`
//!   (mechanism: `Count::Block_Shadows::Fn`, `Count::Closure_Shadows::Fn`).
//!
//! ## Limits
//!
//! - Locates one read only; a second read is not reported.
//! - Does not decide eligibility or rewrite the statement.
//! - Does not descend into a `quote!` token stream.

/// Where the one read sits, and whether its replacement must be wrapped.
#[derive(Debug, Clone)]
pub struct LocateFind {
	/// The span of the identifier token that is the read.
	pub Span: Span,

	/// True when the read sits in an operand position (a binary or unary
	/// operand, a receiver, a field base, an index base, a callee, a `?`
	/// base, an await base, a cast base or a reference base) and the
	/// initialiser must be parenthesised.
	pub Wrap: bool,

	/// True when the read is a shorthand struct field (`Type { X }`), whose
	/// replacement must be written `X: <init>` instead of a bare expression.
	pub Shorthand: bool,

	/// True when the read is a `{X}` format capture inside a string literal:
	/// the span covers the whole literal and the replacement is the literal
	/// text with the capture renamed.
	pub Literal: bool,

	/// True when the read sits in a borrowing position (a method receiver, a
	/// field or index base, a reference base or a deref): an impure
	/// initialiser must not be spliced there, or its temporary dies before
	/// the borrow does.
	pub Borrow: bool,

	/// True when the read sits inside a macro token stream: the macro's own
	/// expansion decides how it borrows or captures the value, so only a
	/// literal or a bare path may be spliced there.
	pub Macro: bool,

	/// The last path segment of the macro whose token stream holds the read,
	/// when `Macro` is true.
	pub MacroPath: Option<String>,

	/// True when the macro token stream has an identifier or named format
	/// capture before the read: an impure initialiser moved to this read
	/// would then be evaluated after that earlier token.
	pub MacroPrefix: bool,

	/// True when the read sits in an operand position where a block
	/// replacement needs parentheses to stay one expression.
	pub Operand: bool,
}

pub mod Fn;

pub mod Is_Quote;

pub mod Struct_Finder;

use proc_macro2::Span;

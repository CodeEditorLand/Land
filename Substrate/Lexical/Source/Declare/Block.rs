//! # Lexical::Declare::Block: one `L!` declaration block
//!
//! ## Contract
//!
//! - The grammar MUST parse optional `local`/macro name, `atom Name(Params) =
//!   quote { ... };` and `shape Name(Params) = quote { ... } | pipe;` from
//!   `proc_macro2` pieces.
//! - A kind neither `atom` nor `shape`, a body neither `quote { ... }` nor
//!   pipe, or a missing `=`/`;`/malformed parameter list MUST be refused.
//!
//! ## Limits
//!
//! - One grammar for shared and local lexicons.
//! - Independent of any Rust AST crate.

use crate::Declare::Block::Declaration::Struct as Declaration;

pub mod Argument;

pub mod Body;

pub mod Declaration;

pub mod Declaration_Fn;

pub mod Fn;

pub mod Parameters;

pub mod Pipe;

pub mod Step;

/// A whole `L!` block.
#[derive(Debug, Clone)]
pub struct Struct {
	/// True for `L! { local ... }`.
	pub Local:bool,

	/// The local macro name (`local V`), when one is stated.
	pub Name:Option<String>,

	/// Every declaration in source order.
	pub Entry:Vec<Declaration>,
}

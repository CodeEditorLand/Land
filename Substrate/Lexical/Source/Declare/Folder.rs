//! # Lexical::Declare::Folder: fold a shape into its template
//!
//! ## Contract
//!
//! - A shape body MUST fold into one template: `quote { ... }` as written, or a
//!   pipe of atoms/shapes composed left to right with `#Input`/`#Param` holes
//!   substituted at every step.
//! - A pipe not starting with a parameter, an unknown atom/shape, or a step
//!   with wrong arity MUST be refused; cycles and deep chains MUST be refused
//!   with a named path.
//!
//! ## Limits
//!
//! - One template per shape; substitution helpers live here because the folder
//!   is their only caller.
//! - Folding happens at compile time.
//! - A shape that folds into itself, or deeper than 64.

pub mod Argument;

pub mod Compose;

pub mod Composition;

pub mod Fold;

pub mod Hole;

pub mod Max_Depth;

pub mod New;

pub mod Resolve;

pub mod Strip_Paren;

pub mod Substitute;

/// Resolve a block's shapes against its atoms.
pub struct DeclareFolder<'a> {
	/// The atom declarations.
	pub Atom: &'a [Declaration],

	/// The shape declarations, in `ID` order.
	pub Shape: &'a [&'a Declaration],

	/// Name-to-declaration lookup built once for this block.
	pub Lookup: Index<'a>,
}

use crate::Declare::{
	Block::Declaration::BlockDeclaration as Declaration,
	Index::DeclareIndex as Index,
};

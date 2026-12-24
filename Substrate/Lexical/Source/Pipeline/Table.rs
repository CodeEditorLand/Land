//! # Lexical::Pipeline::Table: the compiled lexicon
//!
//! ## Contract
//!
//! - One compiled block MUST hold each atom's template and each shape's `ID`,
//!   parameters, folded template and composition text.
//! - `Struct::Expand` MUST turn one call/pipe into pieces; `Struct::Reference` MUST render the
//!   how-to; a fold error MUST return shape name and cycle path;
//!   duplicate/unknown names MUST be reported by name.
//!
//! ## Limits
//!
//! - Folded once, read many times; expansion is a pure function of lexicon and
//!   call.
//! - No I/O in the table.

use crate::Pipeline::Table::Atom::Struct as Atom;
use crate::Pipeline::Table::Shape::Struct as Shape;

pub mod Atom;

pub mod Check_Declaration;

pub mod Check_Panic;

pub mod Expand;

pub mod From_Block;

pub mod Merge;

pub mod Neutral;

pub mod Reference;

pub mod Shape;

/// A compiled lexicon block.
#[derive(Debug, Clone)]
pub struct Struct {
	/// True for `L! { local ... }`.
	pub Local:bool,

	/// The local macro name, when stated.
	pub Name:Option<String>,

	/// The atom rows.
	pub Atom:Vec<Atom>,

	/// The shape rows in declaration order.
	pub Shape:Vec<Shape>,
}

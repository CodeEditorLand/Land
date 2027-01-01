//! # Lexical::Pipeline::Table: the compiled lexicon Container row
//!
//! ## Contract
//!
//! - One compiled block is the canonical `Carrier::Container<TableKind>` row;
//!   its typed fields `Local`, `Name`, `Atom` and `Shape` live in `Body`, its
//!   identity derives from the local flag and macro name, and its provenance
//!   lives in the canonical `Origin` slot.
//! - `Expand::Fn` MUST turn one call/pipe into pieces; `Reference::Fn` MUST
//!   render the how-to; a fold error MUST return shape name and cycle path;
//!   duplicate/unknown names MUST be reported by name.
//! - A compiled lexicon MUST carry at least one atom or shape
//!   (`Validate_Table`).
//!
//! ## Limits
//!
//! - Folded once, read many times; expansion is a pure function of lexicon and
//!   call.
//! - No I/O in the table.

pub mod Atom;

pub mod Check_Declaration;

pub mod Check_Panic;

pub mod Expand;

pub mod From_Block;

pub mod Merge;

pub mod Neutral;

pub mod New;

pub mod Reference;

pub mod Shape;

/// Typed body of one compiled lexicon table Container row.
#[derive(Debug, Clone)]
pub struct Body {

	/// True for `L! { local ... }`.
	pub Local:bool,

	/// The local macro name, when stated.
	pub Name:Option<String>,

	/// The atom rows.
	pub Atom:Vec<Atom::TableAtom>,

	/// The shape rows in declaration order.
	pub Shape:Vec<Shape::TableShapeRow>,
}

/// Validates one compiled lexicon table row body.
pub fn Validate_Table(Body:&Body) -> Result<(), String> {

	if Body.Atom.is_empty() && Body.Shape.is_empty() {
		return Err(String::from(
			"table: a compiled lexicon needs at least one atom or shape"
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	TableKind,

	"Table",

	Body,

	Validate_Table
);

/// Canonical compiled lexicon table Container row alias.
pub type PipelineTable = ::Carrier::Container<TableKind>;

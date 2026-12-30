//! # Pulse::Record::Entry: one captured record
//!
//! ## Contract
//!
//! - `Struct` records one captured word and its cleaned fields.
//!
//! ## Limits
//!
//! - A plain value; `New`, `Text` and `Check` live in child modules.

pub mod Check;

pub mod New;

pub mod Text;

/// One captured record: a word and its cleaned fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The record word.
	pub Word:Evidential::Record::Word::Enum::Enum,

	/// The fields, in order.
	pub Field:Vec<String>,
}

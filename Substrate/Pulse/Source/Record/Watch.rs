//! # Pulse::Record::Watch: a watch pattern over a record word or a field
//!
//! ## Contract
//!
//! - `Struct` holds the watched word and/or a field substring.
//!
//! ## Limits
//!
//! - A pure descriptor; `Matches` lives in a child module.

pub mod Matches;

/// A watch pattern over a record word or a field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	/// The watched word, when narrowed to one record word.
	pub Word:Option<Evidential::Record::Word::Enum::Enum>,

	/// A substring that must appear in at least one field.
	pub Contains:Option<String>,
}

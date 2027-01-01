//! # Factory::Report::Record: one expansion record on the canonical Evidential row
//!
//! ## Contract
//!
//! - `Struct` is the canonical `Evidential::Record::Row`: the closed record
//!   word plus the seven ordered expansion fields `Shape`, `ID`, `Here`,
//!   `There`, `Origin`, `Input`, `Output`.
//! - `New::Fn`, `Check::Fn`, `Parse::Fn`, `Text::Fn`: the record operations;
//!   `Shape`/`ID`/`Here`/`There`/`Origin`/`Input`/`Output` are typed field
//!   projections over the canonical row body.
//!
//! ## Limits
//!
//! - Type alias and field projections only; the word vocabulary, joiner and
//!   renderer are owned by `Evidential::Record`.

pub mod Check;

pub mod New;

pub mod Parse;

pub mod Text;

/// One expansion record: the canonical printed-record Container row.
pub type Struct = Evidential::Record::Row::Row;

/// Number of expansion fields carried by one record row.
pub const FIELD_COUNT: usize = 7;

/// Projects one expansion field by its canonical position.
pub fn Field(Record: &Struct, Index: usize) -> &str {
	Record.Body.Fields.get(Index).map(String::as_str).unwrap_or("")
}

/// The shape or atom name.
pub fn Shape(Record: &Struct) -> &str { Field(Record, 0) }

/// The stable declaration-order shape identity (0 for an atom).
pub fn ID(Record: &Struct) -> u16 {
	Field(Record, 1).parse::<u16>().unwrap_or(0)
}

/// The authored call-site path and position.
pub fn Here(Record: &Struct) -> &str { Field(Record, 2) }

/// The emitted location, when one exists.
pub fn There(Record: &Struct) -> &str { Field(Record, 3) }

/// The provider/origin that supplied a bound value, when one exists.
pub fn Origin(Record: &Struct) -> &str { Field(Record, 4) }

/// Digest of the expansion input.
pub fn Input(Record: &Struct) -> &str { Field(Record, 5) }

/// Digest of the expansion output.
pub fn Output(Record: &Struct) -> &str { Field(Record, 6) }

//! # Pulse::Record::Watch: a watch pattern over a record word or a field
//!
//! ## Contract
//!
//! - `RecordWatch` is the canonical `Carrier::Container<WatchKind>` row: its
//!   typed fields `Word` and `Contains` live in `Body`; `New` builds one row
//!   and `Matches::Fn` answers whether an entry matches.
//! - An empty watch matches every entry.
//!
//! ## Limits
//!
//! - A pure descriptor; `Matches` lives in a child module.

pub mod Matches;

/// Typed body of one watch pattern Container row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Body {
	/// The watched word, when narrowed to one record word.
	pub Word: Option<Evidential::Record::Word::Enum::RecordWord>,

	/// A substring that must appear in at least one field.
	pub Contains: Option<String>,
}

/// Validates one watch pattern row body.
pub fn Validate_Watch(_Body: &Body) -> Result<(), String> { Ok(()) }

::Carrier::Define_Container_Kind!(WatchKind, "Watch", Body, Validate_Watch);

/// Canonical watch pattern Container row alias.
pub type RecordWatch = ::Carrier::Container<WatchKind>;

/// Builds one watch pattern row.
pub fn New(
	Word: Option<Evidential::Record::Word::Enum::RecordWord>,

	Contains: Option<String>,
) -> RecordWatch {
	let ID = format!(
		"watch/{}/{}",
		Word.map(|Each| Each.Name()).unwrap_or("any"),
		Contains.clone().unwrap_or_else(|| String::from("*"))
	);

	let mut Row = WatchKind::Row_Of(ID, Body { Word, Contains });

	Row.Origin = ::Carrier::OriginFields {
		Generator: String::from("Pulse::Record"),
		..Default::default()
	};

	Row
}

use ::Carrier::ContainerRow;

//! # Evidential::Record::Row: one canonical Container row for a printed record
//!
//! ## Contract
//!
//! - `Row = Carrier::Container<RecordKind>` is the one canonical row for a
//!   printed record: `Word` (closed vocabulary), `Fields` (typed field
//!   payloads) and `Provenance`.
//! - `New(Word, Field)` builds one row with a stable identity
//!   `<Word>/<Field...>`; `Line(&Row)` projects the tab-joined one-line wire
//!   form through `Record::Join`.
//! - A record is countable as one Container (1 C).
//!
//! ## Limits
//!
//! - Value row only; producers decide when to emit a record and the wire
//!   renderer stays in `Record::Join`.

/// Typed body of one record Container row.
pub mod RecordFields {
	/// One record row body: closed word, field payloads and provenance.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct RowRecordFields {
		/// Closed record word.
		pub Word: super::Word,

		/// Field payloads in printed order.
		pub Fields: Vec<String>,

		/// Producing verb, binary or plane.
		pub Provenance: String,
	}
}

/// Validates one record row body: every field is single-line.
pub fn Validate_Record(
	Body: &RecordFields::RowRecordFields,
) -> Result<(), String> {
	for Each in &Body.Fields {
		if !crate::Field::Single_Line::Fn(Each) {
			return Err(String::from(
				"record: every field must be single-line",
			));
		}
	}

	Ok(())
}

Carrier::Define_Container_Kind!(
	RecordKind,
	"Record",
	RecordFields::RowRecordFields,
	Validate_Record
);

/// Canonical record Container row alias.
pub type Row = Carrier::Container<RecordKind>;

/// Builds one canonical record row for the closed word and field payloads.
pub fn New(Word: Word, Field: &[&str]) -> Row {
	let Fields: Vec<String> =
		Field.iter().map(|Each| Each.to_string()).collect();

	let mut ID = String::from(Word.Name());

	for Each in &Fields {
		ID.push('/');

		ID.push_str(&crate::Field::Clean::Fn(Each));
	}

	RecordKind::Row_Of(
		ID,
		RecordFields::RowRecordFields {
			Word,
			Fields,
			Provenance: String::from("Evidential"),
		},
	)
}

/// Projects one record row to its tab-joined one-line wire form.
pub fn Line(Record: &Row) -> String {
	let Fields: Vec<&str> =
		Record.Body.Fields.iter().map(|Each| Each.as_str()).collect();

	crate::Record::Join::Fn(Record.Body.Word.Name(), &Fields)
}

/// A record row is countable as one Container unit (1 C).
pub fn Container_Count(_Record: &Row) -> Carrier::ContainerCount {
	Carrier::ContainerCount::One()
}

use Carrier::ContainerRow;

use super::Word::Enum::RecordWord as Word;

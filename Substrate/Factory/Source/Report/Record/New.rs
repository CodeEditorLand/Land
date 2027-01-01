//! # Factory::Report::Record::New: build one expansion record
//!
//! ## Contract
//!
//! - `Fn(<Word>, <Shape>, <ID>, <Here>, <There>, <Origin>, <Input>, <Output>)
//!   -> Struct`: builds one canonical `Evidential::Record::Row` whose fields
//!   are the seven expansion columns in printed order.
//!
//! ## Limits
//!
//! - Copies the string fields as given; `Evidential::Record::Join` cleans them
//!   when the row renders.

/// Build one expansion record row.
pub fn Fn(
	Word: Evidential::Record::Word::Enum::RecordWord,

	Shape: &str,

	ID: u16,

	Here: &str,

	There: &str,

	Origin: &str,

	Input: &str,

	Output: &str,
) -> super::Struct {
	let ID_Text = ID.to_string();

	Evidential::Record::Row::New(
		Word,
		&[Shape, &ID_Text, Here, There, Origin, Input, Output],
	)
}

//! # Evidential::Record::Text: render one record as the line `Line` prints

/// Render one record as the line `Line` prints through its canonical Container
/// row.
pub fn Fn(Record: RecordWord, Field: &[&str]) -> String {
	super::Row::Line(&super::Row::New(Record, Field))
}

use super::Word::Enum::RecordWord;

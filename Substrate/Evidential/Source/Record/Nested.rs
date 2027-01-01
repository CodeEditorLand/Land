//! # Evidential::Record::Nested: render one indented record

/// Render one indented record as the line `Detail` prints through its canonical
/// Container row.
pub fn Fn(Record: RecordWord, Field: &[&str]) -> String {
	format!("	{}", super::Row::Line(&super::Row::New(Record, Field)))
}

use super::Word::Enum::RecordWord;

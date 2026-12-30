//! # Evidential::Record::Text: render one record as the line `Line` prints

/// Render one record as the line `Line` prints.
pub fn Fn(Record:Enum, Field:&[&str]) -> String {

	super::Join::Fn(Record.Name(), Field)
}

use super::Word::Enum::Enum;

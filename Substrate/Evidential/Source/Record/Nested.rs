//! # Evidential::Record::Nested: render one indented record

/// Render one indented record as the line `Detail` prints.
pub fn Fn(Record:Enum, Field:&[&str]) -> String {

	format!("	{}", super::Join::Fn(Record.Name(), Field))
}

use super::Word::Enum::Enum;

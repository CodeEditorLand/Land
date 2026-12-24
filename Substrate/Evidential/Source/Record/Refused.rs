//! # Evidential::Record::Refused: render a non-fatal failure as a warning line

use crate::Field::Clean;

use super::Word::Enum::Enum;

/// Render a non-fatal failure as the line `Warn` prints.
pub fn Fn(Subject:&str, Record:Enum, Detail:&str) -> String {
	format!(
		"{}\t{}\t{}\t{}",
		Enum::Warn.Name(),
		Clean::Fn(Subject),
		Record.Name(),
		Clean::Fn(Detail)
	)
}

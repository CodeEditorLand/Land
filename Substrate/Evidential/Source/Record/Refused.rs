//! # Evidential::Record::Refused: render a non-fatal failure as a warning line

/// Render a non-fatal failure as the line `Warn` prints through its canonical
/// Container row.
pub fn Fn(Subject: &str, Record: RecordWord, Detail: &str) -> String {
	super::Row::Line(&super::Row::New(
		RecordWord::Warn,
		&[Subject, Record.Name(), Detail],
	))
}

use super::Word::Enum::RecordWord;

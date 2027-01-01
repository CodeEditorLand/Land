//! # Evidential::Record::Error_Line: render the structured boundary record

/// Render the structured boundary record:
/// `error	<code>	<message-id>	<subject>	<detail>` through its canonical
/// Container row.
pub fn Fn(Code: &str, Message: &str, Subject: &str, Detail: &str) -> String {
	super::Row::Line(&super::Row::New(
		RecordWord::Error,
		&[Code, Message, Subject, Detail],
	))
}

use super::Word::Enum::RecordWord;

//! # Evidential::Record::Error_Line: render the structured boundary record

use super::Join;

use super::Word::Enum::Enum;

/// Render the structured boundary record:
/// `error	<code>	<message-id>	<subject>	<detail>`.
pub fn Fn(
	Code:&str,

	Message:&str,

	Subject:&str,

	Detail:&str,
) -> String {
	Join::Fn(Enum::Error.Name(), &[Code, Message, Subject, Detail])
}

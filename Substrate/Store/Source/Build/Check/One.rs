//! # LibraryStore::Build::Check::One

pub(super) fn Fn(
	Check:&str,

	Subject:&str,

	Severity:&str,

	Message:&str,
) -> Diagnostic::Struct {

	Diagnostic::Struct {
		Check:Check.to_string(),

		Digest:Operational::Seal::Digest::Fn(&[
			Check, Subject, Severity, Message,
		]),

		Message:Message.to_string(),

		Severity:Severity.to_string(),

		Subject:Subject.to_string(),
	}
}

use super::*;

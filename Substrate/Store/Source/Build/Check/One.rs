//! # LibraryStore::Build::Check::One: build one check diagnostic with a seal digest over its check, subject, severity and message

pub(super) fn Fn(
	Check: &str,

	Subject: &str,

	Severity: &str,

	Message: &str,
) -> Diagnostic::CheckDiagnostic {
	Diagnostic::CheckDiagnostic {
		Check: Check.to_string(),

		Digest: Operational::Seal::Digest::Fn(&[
			Check, Subject, Severity, Message,
		]),

		Message: Message.to_string(),

		Severity: Severity.to_string(),

		Subject: Subject.to_string(),
	}
}

use super::*;

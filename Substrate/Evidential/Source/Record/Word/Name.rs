//! # Evidential::Record::Word::Name: the lowercase spelling of one record

impl RecordWord {

	/// The record's own spelling: one lowercase word.
	pub fn Name(&self) -> &'static str {
		match self {
			RecordWord::Kind => "kind",

			RecordWord::Write => "write",

			RecordWord::Changed => "changed",

			RecordWord::Skipped => "skipped",

			RecordWord::Repository => "repo",

			RecordWord::Branch => "branch",

			RecordWord::Upstream => "upstream",

			RecordWord::Ahead => "ahead",

			RecordWord::Behind => "behind",

			RecordWord::Changes => "changes",

			RecordWord::Submodule => "submodule",

			RecordWord::Pass => "pass",

			RecordWord::Fail => "fail",

			RecordWord::Skip => "skip",

			RecordWord::Missing => "missing",

			RecordWord::Plan => "plan",

			RecordWord::Moved => "moved",

			RecordWord::Note => "note",

			RecordWord::Warn => "warn",

			RecordWord::Done => "done",

			RecordWord::Summary => "summary",

			RecordWord::Total => "total",

			RecordWord::Transfer => "transfer",

			RecordWord::Telemetry => "telemetry",

			RecordWord::Environment => "environment",

			RecordWord::Forks => "forks",

			RecordWord::Save => "save",

			RecordWord::Commit => "commit",

			RecordWord::Section => "section",

			RecordWord::Error => "error",

			RecordWord::Cause => "cause",

			RecordWord::Context => "context",

			RecordWord::Code => "code",

			RecordWord::At => "at",

			RecordWord::Origin => "origin",

			RecordWord::Input => "input",

			RecordWord::Output => "output",

			RecordWord::Shape => "shape",

			RecordWord::Expanded => "expanded",

			RecordWord::Probe => "probe",

			RecordWord::Span => "span",

			RecordWord::Live => "live",

			RecordWord::Watch => "watch",
		}
	}
}

use super::Enum::RecordWord;

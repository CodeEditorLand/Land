//! # Evidential::Record::Word::Name: the lowercase spelling of one record

impl Enum {

	/// The record's own spelling: one lowercase word.
	pub fn Name(&self) -> &'static str {
		match self {
			Enum::Kind => "kind",

			Enum::Write => "write",

			Enum::Changed => "changed",

			Enum::Skipped => "skipped",

			Enum::Repository => "repo",

			Enum::Branch => "branch",

			Enum::Upstream => "upstream",

			Enum::Ahead => "ahead",

			Enum::Behind => "behind",

			Enum::Changes => "changes",

			Enum::Submodule => "submodule",

			Enum::Pass => "pass",

			Enum::Fail => "fail",

			Enum::Skip => "skip",

			Enum::Missing => "missing",

			Enum::Plan => "plan",

			Enum::Moved => "moved",

			Enum::Note => "note",

			Enum::Warn => "warn",

			Enum::Done => "done",

			Enum::Summary => "summary",

			Enum::Total => "total",

			Enum::Transfer => "transfer",

			Enum::Telemetry => "telemetry",

			Enum::Environment => "environment",

			Enum::Forks => "forks",

			Enum::Save => "save",

			Enum::Commit => "commit",

			Enum::Section => "section",

			Enum::Error => "error",

			Enum::Cause => "cause",

			Enum::Context => "context",

			Enum::Code => "code",

			Enum::At => "at",

			Enum::Origin => "origin",

			Enum::Input => "input",

			Enum::Output => "output",

			Enum::Shape => "shape",

			Enum::Expanded => "expanded",

			Enum::Probe => "probe",

			Enum::Span => "span",

			Enum::Live => "live",

			Enum::Watch => "watch",
		}
	}
}

use super::Enum::Enum;

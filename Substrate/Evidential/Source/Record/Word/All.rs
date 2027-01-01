//! # Evidential::Record::Word::All: every record word, in vocabulary order

impl RecordWord {

	/// Every record word.
	pub fn All() -> [Self; 43] {
		[
			RecordWord::Kind,

			RecordWord::Write,

			RecordWord::Changed,

			RecordWord::Skipped,

			RecordWord::Repository,

			RecordWord::Branch,

			RecordWord::Upstream,

			RecordWord::Ahead,

			RecordWord::Behind,

			RecordWord::Changes,

			RecordWord::Submodule,

			RecordWord::Pass,

			RecordWord::Fail,

			RecordWord::Skip,

			RecordWord::Missing,

			RecordWord::Plan,

			RecordWord::Moved,

			RecordWord::Note,

			RecordWord::Warn,

			RecordWord::Done,

			RecordWord::Summary,

			RecordWord::Total,

			RecordWord::Transfer,

			RecordWord::Telemetry,

			RecordWord::Environment,

			RecordWord::Forks,

			RecordWord::Save,

			RecordWord::Commit,

			RecordWord::Section,

			RecordWord::Error,

			RecordWord::Cause,

			RecordWord::Context,

			RecordWord::Code,

			RecordWord::At,

			RecordWord::Origin,

			RecordWord::Input,

			RecordWord::Output,

			RecordWord::Shape,

			RecordWord::Expanded,

			RecordWord::Probe,

			RecordWord::Span,

			RecordWord::Live,

			RecordWord::Watch,
		]
	}
}

use super::Enum::RecordWord;

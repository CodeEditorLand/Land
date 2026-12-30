//! # Evidential::Record::Word::All: every record word, in vocabulary order

impl Enum {

	/// Every record word.
	pub fn All() -> [Self; 43] {
		[
			Enum::Kind,

			Enum::Write,

			Enum::Changed,

			Enum::Skipped,

			Enum::Repository,

			Enum::Branch,

			Enum::Upstream,

			Enum::Ahead,

			Enum::Behind,

			Enum::Changes,

			Enum::Submodule,

			Enum::Pass,

			Enum::Fail,

			Enum::Skip,

			Enum::Missing,

			Enum::Plan,

			Enum::Moved,

			Enum::Note,

			Enum::Warn,

			Enum::Done,

			Enum::Summary,

			Enum::Total,

			Enum::Transfer,

			Enum::Telemetry,

			Enum::Environment,

			Enum::Forks,

			Enum::Save,

			Enum::Commit,

			Enum::Section,

			Enum::Error,

			Enum::Cause,

			Enum::Context,

			Enum::Code,

			Enum::At,

			Enum::Origin,

			Enum::Input,

			Enum::Output,

			Enum::Shape,

			Enum::Expanded,

			Enum::Probe,

			Enum::Span,

			Enum::Live,

			Enum::Watch,
		]
	}
}

use super::Enum::Enum;

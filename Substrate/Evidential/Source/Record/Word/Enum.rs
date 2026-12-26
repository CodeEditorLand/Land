//! # Evidential::Record::Word::Enum: every record word

/// Every record a verb, build step or telemetry plane may print.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {

	Kind,

	Write,

	Changed,

	Skipped,

	Repository,

	Branch,

	Upstream,

	Ahead,

	Behind,

	Changes,

	Submodule,

	Pass,

	Fail,

	Skip,

	Missing,

	Plan,

	Moved,

	Note,

	Warn,

	Done,

	Summary,

	Total,

	Transfer,

	Telemetry,

	Environment,

	Forks,

	Save,

	Commit,

	Section,

	// Connective, build and error vocabulary.
	Error,

	Cause,

	Context,

	Code,

	At,

	Origin,

	Input,

	Output,

	Shape,

	Expanded,

	// Development telemetry vocabulary.
	Probe,

	Span,

	Live,

	Watch,
}

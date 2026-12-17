//! # Report: one record vocabulary and the tab join
//!
//! ## What this is
//!
//! The neutral record vocabulary shared by Maintain, the Backplane, Factory
//! expansion reports and development telemetry. One enum names every record a
//! verb or build step may emit, and `Join` / `Clean` / `Text` / `Nested` /
//! `Refused` render one line without a format string at the call site.
//!
//! ## Why it exists
//!
//! A grammar with a name table in every module is a grammar that drifts. The
//! vocabulary lives below the Elements and the fabric so every producer -
//! Maintain's runtime, Factory's build manifest, the dev telemetry ring -
//! speaks the same tab-separated record grammar.
//!
//! ## What it refuses
//!
//! - A format string: a caller passes fields, and the join is here.
//! - A second spelling: the record word is the enum's own `Name`.
//! - A tab or a newline in a field: `Clean` folds both to a space before the
//!   join, so one record is always one line.
//! - A prose line outside `note`: a sentence is a `note` record, not a
//!   `println!` of its own.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals
)]

/// Every record a verb, build step or telemetry plane may print.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Word {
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

	// Backplane, build and error vocabulary.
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

impl Word {
	/// The record's own spelling: one lowercase word.
	pub fn Name(&self) -> &'static str {
		match self {
			Word::Kind => "kind",

			Word::Write => "write",

			Word::Changed => "changed",

			Word::Skipped => "skipped",

			Word::Repository => "repo",

			Word::Branch => "branch",

			Word::Upstream => "upstream",

			Word::Ahead => "ahead",

			Word::Behind => "behind",

			Word::Changes => "changes",

			Word::Submodule => "submodule",

			Word::Pass => "pass",

			Word::Fail => "fail",

			Word::Skip => "skip",

			Word::Missing => "missing",

			Word::Plan => "plan",

			Word::Moved => "moved",

			Word::Note => "note",

			Word::Warn => "warn",

			Word::Done => "done",

			Word::Summary => "summary",

			Word::Total => "total",

			Word::Transfer => "transfer",

			Word::Telemetry => "telemetry",

			Word::Environment => "environment",

			Word::Forks => "forks",

			Word::Save => "save",

			Word::Commit => "commit",

			Word::Section => "section",

			Word::Error => "error",

			Word::Cause => "cause",

			Word::Context => "context",

			Word::Code => "code",

			Word::At => "at",

			Word::Origin => "origin",

			Word::Input => "input",

			Word::Output => "output",

			Word::Shape => "shape",

			Word::Expanded => "expanded",

			Word::Probe => "probe",

			Word::Span => "span",

			Word::Live => "live",

			Word::Watch => "watch",
		}
	}

	/// Every record word.
	pub fn All() -> [Self; 43] {
		[
			Word::Kind,
			Word::Write,
			Word::Changed,
			Word::Skipped,
			Word::Repository,
			Word::Branch,
			Word::Upstream,
			Word::Ahead,
			Word::Behind,
			Word::Changes,
			Word::Submodule,
			Word::Pass,
			Word::Fail,
			Word::Skip,
			Word::Missing,
			Word::Plan,
			Word::Moved,
			Word::Note,
			Word::Warn,
			Word::Done,
			Word::Summary,
			Word::Total,
			Word::Transfer,
			Word::Telemetry,
			Word::Environment,
			Word::Forks,
			Word::Save,
			Word::Commit,
			Word::Section,
			Word::Error,
			Word::Cause,
			Word::Context,
			Word::Code,
			Word::At,
			Word::Origin,
			Word::Input,
			Word::Output,
			Word::Shape,
			Word::Expanded,
			Word::Probe,
			Word::Span,
			Word::Live,
			Word::Watch,
		]
	}

	/// Parse a record word from its own lowercase spelling.
	pub fn Parse(Name:&str) -> Option<Self> {
		Self::All().into_iter().find(|Each| Each.Name() == Name)
	}
}

/// Render one record as the line `Line` prints.
pub fn Text(Record:Word, Fields:&[&str]) -> String {
	Join(Record.Name(), Fields)
}

/// Render one indented record as the line `Detail` prints.
pub fn Nested(Record:Word, Fields:&[&str]) -> String {
	format!("\t{}", Join(Record.Name(), Fields))
}

/// Render a non-fatal failure as the line `Warn` prints.
pub fn Refused(Subject:&str, Record:Word, Detail:&str) -> String {
	format!(
		"{}\t{}\t{}\t{}",
		Word::Warn.Name(),
		Clean(Subject),
		Record.Name(),
		Clean(Detail)
	)
}

/// Join a record and its fields with tabs.
pub fn Join(Record:&str, Fields:&[&str]) -> String {
	let mut Out = String::from(Record);

	for Field in Fields {
		Out.push('\t');

		Out.push_str(&Clean(Field));
	}

	Out
}

/// Render the structured boundary record:
/// `error	<code>	<message-id>	<subject>	<detail>`.
pub fn Error_Line(
	Code:&str,

	Message:&str,

	Subject:&str,

	Detail:&str,
) -> String {
	Join(Word::Error.Name(), &[Code, Message, Subject, Detail])
}

/// Fold the characters that would break the one-line record.
pub fn Clean(Value:&str) -> String { Value.replace(['\t', '\n', '\r'], " ") }

/// Whether `Value` contains no tab, newline or carriage return.
pub fn Single_Line(Value:&str) -> bool {
	!Value.chars().any(|Each| matches!(Each, '\t' | '\n' | '\r'))
}

/// Validation for the error message standard.
pub mod Message {

	/// Check a message fragment: non-empty, one line, no trailing period, no
	/// `FATAL:` or `Cannot X.` drift.
	pub fn Check(Text:&str) -> Result<(), String> {
		if Text.is_empty() {
			return Err(String::from("message is empty"));
		}

		if !crate::Single_Line(Text) {
			return Err(String::from(
				"message contains a tab, newline or carriage return",
			));
		}

		if Text.ends_with('.') {
			return Err(String::from("message ends with a period"));
		}

		if Text.starts_with("FATAL:") {
			return Err(String::from("message uses the FATAL: prefix"));
		}

		if Text.starts_with("Cannot ") {
			return Err(String::from("message uses the `Cannot X.` form"));
		}

		Ok(())
	}

	/// Check a stable `Land.Owner.Domain.Condition` error code.
	pub fn Code(Code:&str) -> Result<(), String> {
		let Segments:Vec<&str> = Code.split('.').collect();

		if Segments.len() < 3 {
			return Err(format!(
				"code `{Code}` needs at least `Land.Owner.Condition`"
			));
		}

		if Segments[0] != "Land" {
			return Err(format!("code `{Code}` must start with `Land.`"));
		}

		for Segment in Segments {
			if Segment.is_empty() {
				return Err(format!("code `{Code}` has an empty segment"));
			}
		}

		Ok(())
	}

	/// Check a kebab-case message id.
	pub fn ID(Id:&str) -> Result<(), String> {
		if Id.is_empty() {
			return Err(String::from("message id is empty"));
		}

		if Id.starts_with('-') || Id.ends_with('-') || Id.contains("--") {
			return Err(format!("message id `{Id}` has an empty word"));
		}

		if !Id.chars().all(|Each| {
			Each.is_ascii_lowercase() || Each.is_ascii_digit() || Each == '-'
		}) {
			return Err(format!(
				"message id `{Id}` must be lowercase kebab-case"
			));
		}

		Ok(())
	}
}

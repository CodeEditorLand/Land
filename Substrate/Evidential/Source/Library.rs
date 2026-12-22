//! # Evidential: one record vocabulary and the tab join
//!
//! ## Contract
//!
//! - `Word::All()` enumerates every record word; `Word::Parse(<Name>)` returns
//!   the matching word or `None`.
//! - `Join(<Record>, <Field>)` MUST join fields with tabs and MUST fold
//!   tabs/newlines/CR in each field to spaces.
//! - `Text(<Word>, <Field>)` / `Nested(<Word>, <Field>)` MUST render one line;
//!   `Nested` prefixes one tab.
//! - `Refused(<Subject>, <Word>, <Detail>)` MUST render
//!   `warn\t<subject>\t<word>\t<detail>` with cleaned fields.
//! - `Message::Check/Code/ID` MUST refuse empty, multi-line or malformed
//!   message ids.
//!
//! ## Limits
//!
//! - No I/O, redb, Tauri, syn/OXC or product names; one record is one line.
//! - The vocabulary names records; it does not decide when a producer emits
//!   one.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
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
pub fn Text(Record:Word, Field:&[&str]) -> String { Join(Record.Name(), Field) }

/// Render one indented record as the line `Detail` prints.
pub fn Nested(Record:Word, Field:&[&str]) -> String {

	format!("	{}", Join(Record.Name(), Field))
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
pub fn Join(Record:&str, Field:&[&str]) -> String {

	let mut Out = String::from(Record);

	for Each in Field {
		Out.push('\t');

		Out.push_str(&Clean(Each));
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
	pub fn ID(ID:&str) -> Result<(), String> {
		if ID.is_empty() {
			return Err(String::from("message id is empty"));
		}

		if ID.starts_with('-') || ID.ends_with('-') || ID.contains("--") {
			return Err(format!("message id `{ID}` has an empty word"));
		}

		if !ID.chars().all(|Each| {
			Each.is_ascii_lowercase() || Each.is_ascii_digit() || Each == '-'
		}) {
			return Err(format!(
				"message id `{ID}` must be lowercase kebab-case"
			));
		}

		Ok(())
	}
}

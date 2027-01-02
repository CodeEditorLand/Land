//! # Hosted::File::Port::Watch: attach a filtered watch scope to the port
//!
//! ## Contract
//!
//! - `Struct::New(Root, Recursive, Pattern, Options)` opens one
//!   `Hosted::Watch::Session::Session` scoped to `Root`, with optional recursive
//!   containment and an optional `/`-separated glob pattern matched through
//!   `Hosted::Glob::Match_Segments`.
//! - `Notify(Path, Kind)` drops paths outside the root, paths deeper than one
//!   segment for a non-recursive scope, and paths outside the pattern, then
//!   submits the remaining `Hosted::Watch::Event::Event` to the shared session.
//! - `Drain(Generation)`, `Flush()` and `Dispose()` expose the shared session's
//!   generation-checked delivery, ordered drain and permanent close.
//! - `Arm_After()` exposes the session's earliest remaining delay and
//!   generation for the caller's timer.
//! - `MUST` reuse `Hosted::Watch::Session::Session` rather than a second debounce or
//!   coalescer implementation.
//!
//! ## Limits
//!
//! - No OS watcher backend: the caller feeds raw events; deadlines use the
//!   session's injected clock uptime.
//! - A filtered-out event does not increment `Session::Filtered`; `Filtered`
//!   counts only events the shared default skip predicate dropped.

/// One watch scope attached to a file-operation root.
pub struct PortWatch {
	Root: PathBuf,

	Recursive: bool,

	Pattern: Option<Vec<String>>,

	Session: Session,
}

impl PortWatch {
	/// Opens one filtered watch scope.
	pub fn New(
		Root: impl Into<PathBuf>,

		Recursive: bool,

		Pattern: Option<String>,

		Options: Options,
	) -> Self {
		let Pattern = Pattern.and_then(|Text| {
			let Segments: Vec<String> = Text
				.split('/')
				.filter(|Each| !Each.is_empty())
				.map(str::to_string)
				.collect();

			if Segments.is_empty() { None } else { Some(Segments) }
		});

		Self {
			Root: Root.into(),

			Recursive,

			Pattern,

			Session: Session::New(Options),
		}
	}

	/// The watched root.
	pub fn Root(&self) -> &Path { &self.Root }

	/// Whether `Path` is inside this scope and matches its pattern.
	pub fn Accepts(&self, Path: &Path) -> bool {
		let Ok(Relative) = Path.strip_prefix(&self.Root) else {
			return false;
		};

		if !self.Recursive && Relative.components().count() > 1 {
			return false;
		}

		match &self.Pattern {
			None => true,

			Some(Segments) => {
				let Text = Relative.to_string_lossy().replace('\\', "/");

				let Entry: Vec<&str> =
					Text.split('/').filter(|Each| !Each.is_empty()).collect();

				let Pattern: Vec<&str> =
					Segments.iter().map(String::as_str).collect();

				crate::Glob::Match_Segments::Fn(&Pattern, &Entry)
			},
		}
	}

	/// Submits one raw change through the scope filter.
	pub fn Notify(&mut self, Path: &Path, Kind: Kind) -> Submit_Outcome {
		if !self.Accepts(Path) {
			return Submit_Outcome::Ignored;
		}

		self.Session.Submit(Event { Path: Path.to_path_buf(), Kind })
	}

	/// Advances the generation and returns aged events.
	pub fn Drain(&mut self, Generation: u64) -> Tick_Outcome {
		self.Session.Tick(Generation)
	}

	/// The earliest remaining delay and its generation, or `None`.
	pub fn Arm_After(&self) -> Option<Arm> { self.Session.Arm_After() }

	/// Drains every pending event in ascending path order.
	pub fn Flush(&mut self) -> Vec<Event> { self.Session.Flush() }

	/// Permanently closes the session.
	pub fn Dispose(&mut self) -> Dispose_Outcome { self.Session.Dispose() }

	/// Number of pending paths.
	pub fn Pending(&self) -> usize { self.Session.Pending() }

	/// The current timer generation.
	pub fn Generation(&self) -> u64 { self.Session.Generation() }

	/// Events dropped by the shared default skip predicate.
	pub fn Filtered(&self) -> u64 { self.Session.Filtered() }
}

use std::path::{Path, PathBuf};

use crate::{
	Debounce::{Arm::Arm, Dispose_Outcome::Dispose_Outcome, Options::Options},
	Watch::{Event::Event, Kind::Kind, Session::Session, Submit_Outcome::Submit_Outcome, Tick_Outcome::Tick_Outcome},
};

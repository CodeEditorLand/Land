//! # Pulse: the development telemetry ring and its pure capture face
//!
//! ## Contract
//!
//! - `Ring::New(<Capacity>)` MUST bound the ring to `<Capacity>` entries and
//!   drop the oldest on overflow.
//! - `Capture(<Word>, <Field>)` MUST push one cleaned entry into the
//!   process-wide ring.
//! - `Drained()` MUST take every captured entry, oldest first, and leave the
//!   ring empty.
//! - `Span::New(<Name>, <Start>, <End>)` and `Watch` are pure descriptors; no
//!   clock, socket or filesystem.
//!
//! ## Limits
//!
//! - The ring is in-process and lossy by capacity; it is not durable storage.
//! - Entries carry `Evidential::Word` and fields; the ring does not invent
//!   records.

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

use std::{
	collections::VecDeque,
	sync::{Mutex, OnceLock},
};

use Evidential::Word;

static PLANE:OnceLock<Mutex<Ring>> = OnceLock::new();

fn Plane() -> &'static Mutex<Ring> {
	PLANE.get_or_init(|| Mutex::new(Ring::New(256)))
}

/// Capture one record into the process-wide development ring.
pub fn Capture(Word:Word, Field:&[&str]) {
	if let Ok(mut Each) = Plane().lock() {
		Each.Push(Word, Field);
	}
}

/// Take every record captured in this process, oldest first.
pub fn Drained() -> Vec<Entry> {
	match Plane().lock() {
		Ok(mut Each) => Each.Drain(),

		Err(_) => Vec::new(),
	}
}

/// One captured record: a word and its cleaned fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
	/// The record word.
	pub Word:Word,

	/// The fields, in order.
	pub Field:Vec<String>,
}

impl Entry {
	/// Build one entry from a word and borrowed fields.
	pub fn New(Word:Word, Field:&[&str]) -> Self {
		Self { Field:Field.iter().map(|Each| Each.to_string()).collect(), Word }
	}

	/// Render the entry on the shared tab grammar.
	pub fn Text(&self) -> String {
		let Field:Vec<&str> = self.Field.iter().map(String::as_str).collect();

		Evidential::Text(self.Word, &Field)
	}

	/// Check that no field contains a tab, newline or carriage return.
	pub fn Check(&self) -> Result<(), String> {
		for Each in &self.Field {
			if !Evidential::Single_Line(Each) {
				return Err(format!(
					"development entry field `{Each}` contains a tab, newline \
					 or carriage return"
				));
			}
		}

		Ok(())
	}
}

/// A sink for development records.
pub trait Capture {
	/// Capture one record.
	fn Record(&mut self, Word:Word, Field:&[&str]);
}

/// A capture sink that drops every record.
pub struct Null;

impl Capture for Null {
	fn Record(&mut self, _Word:Word, _Fields:&[&str]) {}
}

/// A bounded ring of captured records.
#[derive(Debug, Clone)]
pub struct Ring {
	/// Maximum entries retained.
	pub Capacity:usize,

	/// Retained entries, oldest first.
	pub Entries:VecDeque<Entry>,

	/// Entries dropped because the ring was full.
	pub Dropped:usize,
}

impl Ring {
	/// Build a ring with a fixed capacity (at least one).
	pub fn New(Capacity:usize) -> Self {
		let Capacity = Capacity.max(1);

		Self { Capacity, Dropped:0, Entries:VecDeque::with_capacity(Capacity) }
	}

	/// Push one record, dropping the oldest when full.
	/// Fields are cleaned of tabs and newlines before the entry is built; an
	/// entry that still fails its check is dropped.
	pub fn Push(&mut self, Word:Word, Field:&[&str]) {
		let Cleaned:Vec<String> =
			Field.iter().map(|Each| Evidential::Clean(Each)).collect();

		let Borrowed:Vec<&str> = Cleaned.iter().map(String::as_str).collect();

		let Entry = Entry::New(Word, &Borrowed);

		if Entry.Check().is_err() {
			return;
		}

		if self.Entries.len() >= self.Capacity {
			self.Entries.pop_front();

			self.Dropped += 1;
		}

		self.Entries.push_back(Entry);
	}

	/// Drain every retained entry, oldest first.
	pub fn Drain(&mut self) -> Vec<Entry> {
		{
			let Eliminated:Vec<Entry> = self.Entries.drain(..).collect();
			Eliminated
		}
	}

	/// Number of retained entries.
	pub fn Len(&self) -> usize { self.Entries.len() }

	/// The ring's fixed capacity.
	pub fn Capacity(&self) -> usize { self.Capacity }

	/// Number of entries dropped because the ring was full.
	pub fn Dropped_Count(&self) -> usize { self.Dropped }

	/// The most recent retained entry, when any.
	pub fn Last(&self) -> Option<&Entry> { self.Entries.back() }

	/// Whether the ring holds no entries.
	pub fn Is_Empty(&self) -> bool { self.Entries.is_empty() }

	/// Retained entries matching a watch, oldest first.
	pub fn Matching(&self, Watch:&Watch) -> Vec<&Entry> {
		self.Entries.iter().filter(|Each| Watch.Matches(Each)).collect()
	}
}

impl Capture for Ring {
	fn Record(&mut self, Word:Word, Field:&[&str]) { self.Push(Word, Field); }
}

/// A pure span descriptor: caller-supplied ticks, no clock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
	/// The span name.
	pub Name:String,

	/// Caller-supplied start tick.
	pub Start:u64,

	/// Caller-supplied end tick.
	pub End:u64,

	/// Optional fields attached to the span.
	pub Field:Vec<(String, String)>,
}

impl Span {
	/// Build a span from caller-supplied ticks.
	pub fn New(Name:&str, Start:u64, End:u64) -> Self {
		Self { End, Field:Vec::new(), Name:Name.to_string(), Start }
	}

	/// Duration in caller ticks, or zero when the span is not closed.
	pub fn Ticks(&self) -> u64 { self.End.saturating_sub(self.Start) }

	/// Whether the span has a non-zero duration.
	pub fn Live(&self) -> bool { self.End > self.Start }

	/// Whether two spans overlap in time.
	pub fn Overlaps(&self, Other:&Span) -> bool {
		self.Start < Other.End && Other.Start < self.End
	}
}

/// A watch pattern over a record word or a field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Watch {
	/// The watched word, when narrowed to one record word.
	pub Word:Option<Word>,

	/// A substring that must appear in at least one field.
	pub Contains:Option<String>,
}

impl Watch {
	/// Whether an entry matches the watch.
	pub fn Matches(&self, Entry:&Entry) -> bool {
		if let Some(Word) = self.Word {
			if Entry.Word != Word {
				return false;
			}
		}

		if let Some(Needle) = &self.Contains {
			return Entry.Field.iter().any(|Each| Each.contains(Needle));
		}

		true
	}
}

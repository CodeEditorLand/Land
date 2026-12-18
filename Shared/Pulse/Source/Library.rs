//! # Pulse: the development telemetry ring and its pure capture face
//!
//! ## What this is
//!
//! The development telemetry plane: a bounded `Ring` of `Report::Word`
//! entries, a `Capture` trait with a `Null` sink, `Span` and `Watch`
//! descriptors, and one process-wide ring (`Capture`/`Drained`) that every
//! runtime surface pushes into. No server, no socket, no clock, no filesystem.
//!
//! ## Why it exists
//!
//! A dev telemetry plane that is always on becomes a second logging system;
//! one that is always off cannot answer "what did the build just emit?". The
//! ring is small, bounded and drained by the debug Console: capture is a pure
//! push, and the live surface only reads it.
//!
//! ## What it refuses
//!
//! - An unbounded queue: `Ring` drops the oldest entry and counts drops.
//! - A second record vocabulary: entries carry `Report::Word` and fields.
//! - A clock read: a span carries caller-supplied tick values.
//! - A network or file write: this crate is data and pure methods only.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::{
	collections::VecDeque,
	sync::{Mutex, OnceLock},
};

use ::Evidential::Word;

static PLANE:OnceLock<Mutex<Ring>> = OnceLock::new();

fn Plane() -> &'static Mutex<Ring> {
	PLANE.get_or_init(|| Mutex::new(Ring::New(256)))
}

/// Capture one record into the process-wide development ring.
pub fn Capture(Word:Word, Fields:&[&str]) {
	if let Ok(mut Each) = Plane().lock() {
		Each.Push(Word, Fields);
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
	pub Fields:Vec<String>,
}

impl Entry {
	/// Build one entry from a word and borrowed fields.
	pub fn New(Word:Word, Fields:&[&str]) -> Self {
		Self {
			Word,

			Fields:Fields.iter().map(|Each| Each.to_string()).collect(),
		}
	}

	/// Render the entry on the shared tab grammar.
	pub fn Text(&self) -> String {
		let Fields:Vec<&str> = self.Fields.iter().map(String::as_str).collect();

		::Evidential::Text(self.Word, &Fields)
	}

	/// Check that no field contains a tab, newline or carriage return.
	pub fn Check(&self) -> Result<(), String> {
		for Field in &self.Fields {
			if !::Evidential::Single_Line(Field) {
				return Err(format!(
					"development entry field `{Field}` contains a tab, \
					 newline or carriage return"
				));
			}
		}

		Ok(())
	}
}

/// A sink for development records.
pub trait Capture {
	/// Capture one record.
	fn Record(&mut self, Word:Word, Fields:&[&str]);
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

		Self { Capacity, Entries:VecDeque::with_capacity(Capacity), Dropped:0 }
	}

	/// Push one record, dropping the oldest when full.
	/// Fields are cleaned of tabs and newlines before the entry is built; an
	/// entry that still fails its check is dropped.
	pub fn Push(&mut self, Word:Word, Fields:&[&str]) {
		let Cleaned:Vec<String> =
			Fields.iter().map(|Each| ::Evidential::Clean(Each)).collect();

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
		let Entries:Vec<Entry> = self.Entries.drain(..).collect();

		Entries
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
	fn Record(&mut self, Word:Word, Fields:&[&str]) { self.Push(Word, Fields); }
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
	pub Fields:Vec<(String, String)>,
}

impl Span {
	/// Build a span from caller-supplied ticks.
	pub fn New(Name:&str, Start:u64, End:u64) -> Self {
		Self { Name:Name.to_string(), Start, End, Fields:Vec::new() }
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
			return Entry.Fields.iter().any(|Each| Each.contains(Needle));
		}

		true
	}
}

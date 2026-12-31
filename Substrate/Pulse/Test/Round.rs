//! # Pulse::Test::Round: ring bounds, watches, capture and spans
//!
//! ## Contract
//!
//! - `Capture::Ring::New::Fn(<Capacity>)` MUST hold at most `<Capacity>`
//!   entries, drop the oldest when full, increment `Dropped_Count::Fn` and keep
//!   every entry valid via `Evidential::Record::Row::Validate_Record`.
//! - `Capture::Ring::Push::Fn(<Word>, <Fields>)` MUST clean field
//!   whitespace before storing.
//! - `Capture::Ring::Matching::Fn(&<Watch>)` MUST select entries by `Word`
//!   and/or `Contains` substring.
//! - `Capture::Trait::Record` MUST write through to a ring;
//!   `Capture::Null::Struct::Record` MUST drop the record;
//!   `Capture::Ring::Drain::Fn` MUST empty the ring and return its
//!   entries.
//! - `Capture::Fn::Fn` MUST add a cleaned entry that `Capture::Drain::Fn()`
//!   returns once and clears (mechanism: drain semantics).
//! - `Span::New::Fn(<Name>, <Start>, <End>)` MUST build the canonical span row
//!   whose `Ticks::Fn` is `End - Start`, `Live::Fn` is true for a forward span
//!   and `Overlaps::Fn` is true for intersecting spans.
//! - `Record::Entry::Struct` is the canonical `Evidential::Record::Row`;
//!   `Evidential::Record::Row::Line(&Row::New(<Word>, <Fields>))` MUST render
//!   a tab-separated line.
//!
//! ## Limits
//!
//! - `Capture::Drain::Fn` reads a process-wide capture; tests run against that
//!   shared state and assume an empty start.
//! - Only fixed capacities and spans are covered; no clock or async timing is
//!   tested.
//!
//! Because: the ring is a bounded diagnostic window, so capacity and drop
//! accounting are the contract.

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

#[path = "Round/Capture_Trait_Writes_Through.rs"]
mod Capture_Trait_Writes_Through;

#[path = "Round/Process_Plane_Captures_And_Drains.rs"]
mod Process_Plane_Captures_And_Drains;

#[path = "Round/Ring_Bounds_And_Cleans_Records.rs"]
mod Ring_Bounds_And_Cleans_Records;

#[path = "Round/Spans_Are_Pure_Ticks.rs"]
mod Spans_Are_Pure_Ticks;

#[path = "Round/Watch_And_Matching_Select_Records.rs"]
mod Watch_And_Matching_Select_Records;

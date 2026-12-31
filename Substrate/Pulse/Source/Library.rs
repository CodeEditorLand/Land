//! # Pulse: the development telemetry ring and its pure capture face
//!
//! ## Contract
//!
//! - `Capture::Ring::New::Fn(<Capacity>)` MUST bound the ring to
//!   `<Capacity>` entries and drop the oldest on overflow.
//! - `Capture::Fn::Fn(<Word>, <Field>)` MUST push one cleaned entry into the
//!   process-wide ring.
//! - `Capture::Drain::Fn()` MUST take every captured entry, oldest first, and
//!   leave the ring empty.
//! - `Span::New::Fn(<Name>, <Start>, <End>)` and `Record::Watch::New` build
//!   canonical Container rows; no clock, socket or filesystem.
//!
//! ## Limits
//!
//! - The ring is in-process and lossy by capacity; it is not durable storage.
//! - Entries carry `Evidential::Record::Word::Enum::Enum` and fields; the ring
//!   does not invent records.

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

pub mod Carrier;

pub mod Capture;

pub mod Record;

pub mod Span;

mod Plane;

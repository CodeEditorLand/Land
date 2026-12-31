//! # Tabular::Test::Codec: canonical typed binary family rows
//!
//! ## Contract
//! - `Record::Codec::Encode`/`Decode` MUST round-trip typed slots (Text, Flag,
//!   Unsigned, Signed, TextList, Struct, Null) and refuse bad magic, unknown
//!   tags, truncation and trailing bytes.
//! - `From_Value`/`To_Value` MUST convert external JSON rows at the boundary;
//!   `Storage::Row::Digest::Typed` MUST hash typed binary rows in sorted key
//!   order.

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

#[path = "Codec/round_trips_typed_slots_and_refuses_corruption.rs"]
pub mod round_trips_typed_slots_and_refuses_corruption;

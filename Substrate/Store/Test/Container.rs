//! # LibraryStore::Test::Container: Container/Carrier knowledge rows behave as typed Container rows
//!
//! ## Contract
//!
//! - `Container::Write`/`Read` MUST round-trip a typed Container row with its
//!   canonical slots and facet rows; a facet naming another subject MUST be
//!   refused.
//! - `ContainerChannel::Write` MUST refuse a Channel whose ChannelID differs
//!   from the row ID; `ContainerPlaceholder::Write` MUST refuse a resolved hole
//!   without a resolution identity; `ContainerMeasurement::Write` MUST refuse a
//!   positive numerator without a denominator and a score outside 0..=100.
//!
//! ## Limits
//!
//! - Scratch store only; the closed-enum sets are typed by Carrier and not
//!   re-enumerated here.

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

mod Support;

#[path = "Container/rows_round_trip_and_refuse_invalid.rs"]
pub mod rows_round_trip_and_refuse_invalid;

#[path = "Container/project_derived_rows_into_carrier_rows.rs"]
pub mod project_derived_rows_into_carrier_rows;

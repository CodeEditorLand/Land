//! # LibraryStore::Test::Consumer: test fixtures pinning the consumer graph family
//!
//! The consumer graph family: service referrers recorded as rows.
//!
//! ## Contract
//!
//! - `Consumer` rows `{ Service, Symbol, Module, Context }` MUST key by
//!   `Service/Module`; the test writes, reads back, pins the key, and checks
//!   refusal without service or module.
//! - A row without a service or module MUST be refused at write.
//!
//! ## Limits
//!
//! - Test fixture only; no production logic.
//! - Pins the consumer family contract.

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

#[path = "Consumer/consumers_round_trip_and_refuse_a_missing_service_or_module.rs"]
pub mod consumers_round_trip_and_refuse_a_missing_service_or_module;

#[path = "Consumer/derive_records_every_referrer_with_its_context.rs"]
pub mod derive_records_every_referrer_with_its_context;

#[path = "Consumer/the_consumer_checks_name_an_unknown_service_and_context.rs"]
pub mod the_consumer_checks_name_an_unknown_service_and_context;

#[path = "Consumer/the_dependents_count_matches_the_consumer_rows.rs"]
pub mod the_dependents_count_matches_the_consumer_rows;

#[path = "Consumer/write_with_records_the_metadata_and_returns_the_count.rs"]
pub mod write_with_records_the_metadata_and_returns_the_count;

#[path = "Consumer/keys_collect_includes_consumer_rows.rs"]
pub mod keys_collect_includes_consumer_rows;

#[path = "Consumer/context_of_maps_each_process_segment.rs"]
pub mod context_of_maps_each_process_segment;

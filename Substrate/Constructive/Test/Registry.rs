//! # Constructive::Test::Registry: the registry fold and settlement factories
//!
//! ## Contract
//!
//! - `Registry::Fixpoint::Fold::Fold_Registry::Fn(<Text>)` MUST fold a
//!   generated registry with `COUNT`, `DIGEST` and `ALL` into rows, and MUST
//!   refuse a COUNT mismatch, a DIGEST mismatch, a missing `ALL` or unparsable
//!   text (mechanism: `Result`).
//! - `Registry::Fixpoint::Settlement::Settlement_Registry::Fn(<Files>)` MUST
//!   produce a registry whose `Fold_Registry` returns the same file, count and
//!   digest rows.
//! - `Registry::Fixpoint::Settlement::Settlement_Template::Fn(<Files>)` MUST
//!   name the `Settlement` table and include every file with its count and
//!   digest.
//!
//! ## Limits
//!
//! - Exercises the pure fold and factories only; the `Settle` fixed point is
//!   exercised by the build-script gate (`cargo test -p Constructive`).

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

//! Schema index: declares the test leaves under `Registry/`; each leaf owns one
//! test.

#[path = "Registry/fold_returns_the_rows_on_matching_count_and_digest.rs"]
pub mod fold_returns_the_rows_on_matching_count_and_digest;

#[path = "Registry/fold_refuses_count_digest_and_shape_faults.rs"]
pub mod fold_refuses_count_digest_and_shape_faults;

#[path = "Registry/settlement_registry_round_trips_through_fold.rs"]
pub mod settlement_registry_round_trips_through_fold;

#[path = "Registry/settlement_template_names_the_table_and_every_file.rs"]
pub mod settlement_template_names_the_table_and_every_file;

#[path = "Registry/settle_refuses_a_render_error_with_its_file_name.rs"]
pub mod settle_refuses_a_render_error_with_its_file_name;

#[path = "Registry/settle_refuses_a_registry_that_does_not_fold.rs"]
pub mod settle_refuses_a_registry_that_does_not_fold;

#[path = "Registry/settle_refuses_an_oscillating_registry_set.rs"]
pub mod settle_refuses_an_oscillating_registry_set;

#[path = "Registry/Support.rs"]
pub mod Support;

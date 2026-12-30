//! # LibraryStore::Test::Junction: a need meets the artefact that answers it
//!
//! ## Contract
//!
//! - `Junction::Fn(<Store>, <Need>)` MUST resolve a published matching artefact
//!   to `Closed` (with relative `At` and digest), an absent one to `Waiting`,
//!   and changed bytes or a mismatched variant to `Stale` with a named reason.
//! - A non-empty `Variant` constraint MUST NOT be silently loosened; an empty
//!   variant MUST accept any published variant.
//! - `Junction::All` and `LibraryStore::Runtime::Poll::Fn` MUST agree on need
//!   satisfaction, with `Ready` false when any need waits.
//! - `Junction::Close::Fn(<Store>, <Need>, <Producer>)` MUST call the producer
//!   only for a waiting junction and MUST refuse a producer that leaves it
//!   waiting (mechanism: `Result`).
//! - `Publish::Digest` streams a large multi-chunk file and folds its tree
//!   digest identically to `Hosted::Digest::Bytes` over the same bytes.
//!
//! ## Limits
//!
//! - Producers are test doubles; atomicity between polling and publishing under
//!   concurrent writers is not tested.
//! - Only `Rest/Tree` needs and the `tree/` fixture are covered.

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

#[path = "Junction/a_published_artefact_closes_its_junction.rs"]
pub mod a_published_artefact_closes_its_junction;

#[path = "Junction/an_unpublished_need_waits_and_is_named.rs"]
pub mod an_unpublished_need_waits_and_is_named;

#[path = "Junction/changed_bytes_make_the_junction_stale.rs"]
pub mod changed_bytes_make_the_junction_stale;

#[path = "Junction/a_variant_constraint_is_named_not_silently_loosened.rs"]
pub mod a_variant_constraint_is_named_not_silently_loosened;

#[path = "Junction/a_producer_closes_a_waiting_junction_once.rs"]
pub mod a_producer_closes_a_waiting_junction_once;

#[path = "Junction/a_closed_junction_does_not_call_the_producer.rs"]
pub mod a_closed_junction_does_not_call_the_producer;

#[path = "Junction/a_producer_that_does_not_close_the_junction_is_refused_by_name.rs"]
pub mod a_producer_that_does_not_close_the_junction_is_refused_by_name;

#[path = "Junction/poll_reads_the_same_board.rs"]
pub mod poll_reads_the_same_board;

#[path = "Junction/streamed_publish_digest_matches_bytes_for_large_files.rs"]
pub mod streamed_publish_digest_matches_bytes_for_large_files;

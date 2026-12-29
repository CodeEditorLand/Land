//! # LibraryStore::Test::Round: publish an artefact, then poll for it
//!
//! ## Contract
//!
//! - `Publish::Fn(<At>, <Element>, <Kind>, <Address>, <Variant>)` MUST record a
//!   repo-relative `At` and a 64-hex content digest, and `Poll::Fn(<At>,
//!   <Needs>)` MUST report `Ready` only when every need is satisfied by current
//!   bytes and variant.
//! - Publishing MUST refuse an absent address and an address outside the Land
//!   root, naming the fault (mechanism: `Result`).
//! - `Publish::Digest(<Address>)` MUST be independent of the address location.
//! - A record from an older schema MUST be refused naming the schema found; a
//!   wrong variant or changed/removed bytes MUST NOT satisfy a need.
//! - `Runtime::Ask::One::Fn` MUST equal the `Runtime::Ask::Fn` row for a
//!   present `Element/Kind`, answer `None` for an absent pair, and refuse a
//!   malformed record with the same fault as the full read.
//! - Service metadata MUST be keyed by projection and preserve another
//!   projection's metadata under the shared key.
//! - `Snapshot::Load` MUST load artefacts in one open.
//! - The `Advance` child covers the `Round::Advance::Fn` settle contract.
//!
//! ## Limits
//!
//! - Scratch fixtures only; concurrent writers and schema majors beyond `/1`
//!   are not covered.
//! - Variant matching and digest checks are exercised for `Rest/Tree` only.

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

#[path = "Round/Advance.rs"]
pub mod Advance;

#[path = "Round/a_published_artefact_satisfies_a_need.rs"]
pub mod a_published_artefact_satisfies_a_need;

#[path = "Round/an_unpublished_need_is_named_as_waiting.rs"]
pub mod an_unpublished_need_is_named_as_waiting;

#[path = "Round/publishing_an_absent_address_is_refused.rs"]
pub mod publishing_an_absent_address_is_refused;

#[path = "Round/the_same_bytes_hash_the_same_wherever_they_sit.rs"]
pub mod the_same_bytes_hash_the_same_wherever_they_sit;

#[path = "Round/a_record_from_an_older_schema_is_refused.rs"]
pub mod a_record_from_an_older_schema_is_refused;

#[path = "Round/a_wrong_variant_does_not_satisfy_a_need.rs"]
pub mod a_wrong_variant_does_not_satisfy_a_need;

#[path = "Round/a_record_carries_a_repo_relative_address.rs"]
pub mod a_record_carries_a_repo_relative_address;

#[path = "Round/a_keyed_artefact_lookup_matches_the_full_read.rs"]
pub mod a_keyed_artefact_lookup_matches_the_full_read;

#[path = "Round/publishing_an_address_outside_the_land_root_is_refused.rs"]
pub mod publishing_an_address_outside_the_land_root_is_refused;

#[path = "Round/a_tree_changed_after_publish_does_not_satisfy_a_need.rs"]
pub mod a_tree_changed_after_publish_does_not_satisfy_a_need;

#[path = "Round/a_tree_removed_after_publish_does_not_satisfy_a_need.rs"]
pub mod a_tree_removed_after_publish_does_not_satisfy_a_need;

#[path = "Round/service_metadata_is_keyed_by_projection.rs"]
pub mod service_metadata_is_keyed_by_projection;

#[path = "Round/snapshot_loads_every_table_in_one_open.rs"]
pub mod snapshot_loads_every_table_in_one_open;

//! # LibraryStore::Test::Derived: typed derived-knowledge rows round-trip through redb
//!
//! ## Contract
//!
//! - `Publish::Fn` MUST replace each kind present and write its schema
//!   metadata; `Read::Fn`/`Read::All::Fn`/`View::Fn` MUST return the same typed
//!   rows, sorted by key, and `View::Index` MUST index scalars and text-list
//!   items.
//! - `Replace::Fn` MUST remove stale keys of a kind and accept an empty set;
//!   duplicate keys, cross-kind rows and invalid rows MUST be refused.
//! - `Codec::Decode` MUST refuse bad magic, unknown tags, truncation, trailing
//!   bytes and invalid UTF-8; a metadata schema mismatch or missing metadata
//!   with rows MUST be refused.
//! - `View::From_Rows` MUST build the same BBTreeMap view without redb.
//! - `Schema::All::Fn` MUST declare every kind with version 2, a closed column
//!   set and a canonical slot set; `Publish`/`Replace` MUST refuse undeclared
//!   columns and wrong shapes without changing the store.
//! - `Read` MUST verify the metadata digest, digest algorithm and row count;
//!   legacy metadata without those fields stays readable.
//! - `Read::Snapshot::Fn` MUST read several kinds in one verified read
//!   transaction with the same rows and errors as repeated `Read::Fn`.
//! - `Migration` MUST chain steps, refuse downgrades and gaps, transform rows
//!   in memory and leave a current store untouched.
//! - `Repair` MUST rebuild missing metadata from rows and remove orphan
//!   metadata; `Collect` MUST remove orphan metadata and retired tables;
//!   `Compact` MUST preserve rows and `Compact::Schedule` MUST skip
//!   below-threshold or no-op databases, preserve rows and record its
//!   why-compacted metrics; `Audit` MUST report drift and corruption without
//!   writing.
//!
//! ## Limits
//!
//! - Scratch stores only; no concurrent writer or cross-process lock coverage.
//! - Every leaf removes its scratch store before returning.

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

#[path = "Derived/roundtrip.rs"]
pub mod roundtrip;

#[path = "Derived/replaces_and_refuses.rs"]
pub mod replaces_and_refuses;

#[path = "Derived/refuses_invalid_rows.rs"]
pub mod refuses_invalid_rows;

#[path = "Derived/view_builds_in_memory.rs"]
pub mod view_builds_in_memory;

#[path = "Derived/schema_registry_covers_every_kind.rs"]
pub mod schema_registry_covers_every_kind;

#[path = "Derived/publish_validates_declared_schema.rs"]
pub mod publish_validates_declared_schema;

#[path = "Derived/publish_parallel_determinism.rs"]
pub mod publish_parallel_determinism;

#[path = "Derived/migration_steps_chain.rs"]
pub mod migration_steps_chain;

#[path = "Derived/digest_compatibility.rs"]
pub mod digest_compatibility;

#[path = "Derived/repair_reseals_metadata.rs"]
pub mod repair_reseals_metadata;

#[path = "Derived/collect_removes_orphans.rs"]
pub mod collect_removes_orphans;

#[path = "Derived/compact_preserves_rows.rs"]
pub mod compact_preserves_rows;

#[path = "Derived/compact_scheduler.rs"]
pub mod compact_scheduler;

#[path = "Derived/audit_reports_schema_drift.rs"]
pub mod audit_reports_schema_drift;

#[path = "Derived/atomic_replace_keeps_prior_state.rs"]
pub mod atomic_replace_keeps_prior_state;

#[path = "Derived/snapshot_matches_repeated_reads.rs"]
pub mod snapshot_matches_repeated_reads;

#[path = "Derived/container_projection_round_trips.rs"]
pub mod container_projection_round_trips;

#[path = "Derived/canonical_slot_columns.rs"]
pub mod canonical_slot_columns;

#[path = "Derived/alembic_register_round_trip.rs"]
pub mod alembic_register_round_trip;

#[path = "Derived/type_descriptor_round_trip.rs"]
pub mod type_descriptor_round_trip;

#[path = "Derived/functionality_registry_round_trip.rs"]
pub mod functionality_registry_round_trip;

#[path = "Derived/derived_kind_table_covers_every_kind.rs"]
pub mod derived_kind_table_covers_every_kind;

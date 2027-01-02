//! # StageCache: focused checks for `Hosted::Stage::Cache`
//!
//! ## Contract
//!
//! - `Collect`: covers lease-respecting orphan object, directory child and
//!   section retention and `Collect_With_Dead` passes with leases, `Keep`,
//!   virtual report objects, metadata and usage, corrupt removals and expiry.
//! - `Harness`: holds the shared identity, marker, output, manager, limit,
//!   scratch and environment restore fixtures.
//! - `Identity`: covers the identity key over generator, input and
//!   configuration digests, the canonical order-sensitive `Digest_Outputs` and
//!   the recorded marker rows, the `Hosted::Cache::Family`/`Address` key byte
//!   equality with `Key::Of` and the `Hosted::Digest` material golden encodings.
//! - `Output`: covers the generic `Files_Current` and `Outputs_Current_At`
//!   checker and concurrent verification matching the sequential state.
//! - `Probe`: covers cold miss, recorded hit, output reasons, stale identity
//!   explanation from the previous marker, corrupt and poisoned markers,
//!   missing or corrupt outputs and partial regeneration, interrupted writes
//!   and temp siblings, eviction, uncacheable identities and the disabled
//!   cache.
//! - `Record`: covers refusing a foreign-identity marker, content-addressed
//!   objects, directory manifests, section bytes and `file#Selector` outputs,
//!   streaming large file outputs, worktree repair through `Probe_Restore` and
//!   healing corrupt objects.
//! - `Shared`: covers shared worktree cache root resolution and the
//!   process-local shared cache metrics recorded by probe, record, restore and
//!   the disabled cache.
//! - `Sweep`: covers old unreferenced object and tree manifest sweeps plus
//!   stale atomic-write temp files.
//!
//! ## Limits
//!
//! - `MUST` use temporary directories only; tests serialize environment
//!   mutation through one guard and restore every value.
//!
//! Schema index: declares the category modules `Collect`, `Harness`,
//! `Identity`, `Output`, `Probe`, `Record`, `Shared` and `Sweep`; each leaf
//! owns one test or one shared fixture.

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

#[path = "StageCache/Collect.rs"]
pub mod Collect;

#[path = "StageCache/Harness.rs"]
pub mod Harness;

#[path = "StageCache/Identity.rs"]
pub mod Identity;

#[path = "StageCache/Output.rs"]
pub mod Output;

#[path = "StageCache/Probe.rs"]
pub mod Probe;

#[path = "StageCache/Record.rs"]
pub mod Record;

#[path = "StageCache/Shared.rs"]
pub mod Shared;

#[path = "StageCache/Sweep.rs"]
pub mod Sweep;

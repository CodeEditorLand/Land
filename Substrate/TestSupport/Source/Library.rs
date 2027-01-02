//! # TestSupport: shared fixtures for Rust test targets
//!
//! ## Contract
//!
//! - `Scratch::{Dir, File, Clean, Temp, Write, Write_Bytes}` own temporary paths:
//!   a fresh directory, a fresh file path, best-effort removal, a drop guard and
//!   one text or binary fixture file write.
//! - `Workspace::Root::Fn(<Manifest_Directory>)` resolves the Land repository root
//!   above the caller manifest directory; `SourceTree::{Leaves, Walk, Read,
//!   Trimmed}` own the one recursive `.rs` router-plus-leaves source reader and
//!   its directory walker, where `Leaves::Fn` returns `Leaf` rows
//!   (root-relative path and text) so the derived `SourceInventory` can feed the
//!   same seam when that owner lands; `Copy`/`Copy_Directory` own the one file
//!   and recursive tree copy helpers.
//! - `Environment::{Set, Cache}` own process-environment guards: one variable
//!   and the isolated shared-cache/reactor-build pair, both restored on drop.
//! - `Serial::Fn` owns the one per-binary serialization mutex for
//!   environment-mutating tests.
//! - `RoundTrip::{JSON, Text, Legacy}` own serde round-trip guards: canonical
//!   wire JSON, stable wire text and legacy-spelling acceptance.
//! - `Wire::{Key, Absent}` own wire-key assertions: a required canonical key
//!   and an absent legacy key.
//! - With the optional `Hosted` feature, `Stage::{Marker_For, Marker_Count,
//!   Bumped_Generator, Bumped_Configuration, Bumped_Input, Probe_Why}` own the
//!   shared Hosted-shape stage-cache marker fixtures, and `Stage::Capture` owns
//!   the Hosted stage-record sink guard, clear and last-record readers, and
//!   projects captured records into canonical Container rows through
//!   `Stage::Capture::Rows::Fn`.
//! - Every fixture MUST be usable from any crate's `Test/` target through a
//!   `[dev-dependencies]` entry only.
//!
//! ## Limits
//!
//! - Tests only; no production crate may depend on this crate outside
//!   `[dev-dependencies]`.
//! - No I/O beyond the OS temp directory and the caller's scratch roots; no
//!   network, clock or process mutation; environment changes go only through
//!   `Environment` guards.
//! - Default build depends only on serde/serde_json: no Hosted, Factory or
//!   Element crate. The optional `Hosted` feature exposes `Stage` marker
//!   helpers over `Hosted::Stage::Cache` shapes; it reads and probes only the
//!   stage-cache manager rooted at the caller's scratch root and never records,
//!   evicts or mutates the cache.
//!
//! Because: ten Substrate crates each carried a private scratch-root helper
//! and every DTO acronym fix hand-rolled the same serialize/alias assertions.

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

pub mod Environment;

pub mod RoundTrip;

pub mod Scratch;

pub mod Serial;

pub mod SourceTree;

#[cfg(feature = "Hosted")]
pub mod Stage;

pub mod Wire;

pub mod Workspace;

//! # TestSupport: shared fixtures for Rust test targets
//!
//! ## Contract
//!
//! - `Scratch::{Dir, File, Clean}` own temporary paths: a fresh directory, a
//!   fresh file path and best-effort removal.
//! - `RoundTrip::{JSON, Text, Legacy}` own serde round-trip guards: canonical
//!   wire JSON, stable wire text and legacy-spelling acceptance.
//! - `Wire::{Key, Absent}` own wire-key assertions: a required canonical key
//!   and an absent legacy key.
//! - Every fixture MUST be usable from any crate's `Test/` target through a
//!   `[dev-dependencies]` entry only.
//!
//! ## Limits
//!
//! - Tests only; no production crate may depend on this crate outside
//!   `[dev-dependencies]`.
//! - No I/O beyond the OS temp directory; no network, clock, process or
//!   environment mutation.
//! - Does not own Factory, Hosted or Element shapes: those stay in each owner's
//!   `Test/Support`.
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

pub mod RoundTrip;

pub mod Scratch;

pub mod Wire;

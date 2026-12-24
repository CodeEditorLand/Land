//! # Connective::Test::Build: Cargo directive rendering, merging and validation
//!
//! ## Contract
//!
//! - `Build::Watch`/`Watch_Env` MUST deduplicate, while `Watch_Exact`/
//!   `Watch_Env_Exact` MUST append without deduplicating; `Len()` MUST count
//!   every recorded entry.
//! - `Set(<Key>, <Value>)` MUST replace an existing environment value;
//!   `Flag`/`Value`/`Check`/`Warn` MUST deduplicate or replace as tested.
//! - `Lines()` MUST render directives in the fixed category order: rerun
//!   changed, rerun env changed, rustc-env, rustc-cfg (flags before values),
//!   check-cfg, warning; `Text()` MUST join them with newlines.
//! - `Build::Parse(<Text>)` MUST skip blank lines and trim surrounding space,
//!   MUST round-trip `Text()` and `Digest()`, and MUST refuse unknown or
//!   malformed directives with an error (mechanism: `Result`).
//! - `From_Cfg(<Cfg>)` MUST add every flag and value as cfg lines and every
//!   name as a check-cfg line.
//! - `Merge(<Other>)` MUST keep this record's order, deduplicate rerun and
//!   env-watch lists, and let `<Other>` replace overlapping values.
//! - `Validate()` MUST refuse a line break, tab or carriage return in any
//!   field, naming the field in the error (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Tests cover fixed directive sets; they do not fuzz arbitrary field strings
//!   beyond the listed control characters.
//! - No process environment or Cargo invocation is exercised.
//!
//! Because: build scripts emit these lines to Cargo, so the rendered order and
//! the refusal of injected line breaks are the boundary.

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

//! Schema index: declares the test leaves under `Build/`; each leaf owns one
//! test.

#[path = "Build/Parse.rs"]
pub mod Parse;

#[path = "Build/Emit.rs"]
pub mod Emit;

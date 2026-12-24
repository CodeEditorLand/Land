//! # Connective::Test::Regime: regime axis tokens and validation
//!
//! ## Contract
//!
//! - Every token returned by `Regime::Axes()` MUST be accepted by
//!   `Regime::Known(<Axis>, <Value>)`.
//! - `TierIPC::Node` MUST equal `"Node"`; `TierIPC::Contains` MUST accept
//!   `"NodeDeferred"` and reject `"Tauri"`.
//! - `Regime::Check(<Pairs>)` MUST accept declared `Axis=Value` pairs and MUST
//!   refuse a pair without `=`, an unknown value and an unknown axis
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Checks only the declared axes and a few sample values; it does not
//!   enumerate every value in `Axes()` through `Check`.
//! - No store, file or build integration is exercised.
//!
//! Because: regime tokens are parsed from configuration strings, so the
//! declared set and the refusal of unknown pairs are the boundary.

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

//! Schema index: declares the test leaves under `Regime/`; each leaf owns one
//! test.
#[path = "Regime/Every_Declared_Token_Is_Known.rs"]
pub mod Every_Declared_Token_Is_Known;

#[path = "Regime/Check_Accepts_Declared_And_Refuses_Unknown.rs"]
pub mod Check_Accepts_Declared_And_Refuses_Unknown;

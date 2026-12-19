//! # Connective: the facade over the composition graph
//!
//! ## Contract
//!
//! - `Connective` MUST re-export the graph
//!   (`Node`/`Edge`/`Connection`/`Connective`/`Port`) from
//!   `Compositional::Graph`, the regime/build modules and exported macros from
//!   `Compositional`, and `Activation` from `Operational`.
//! - Callers MAY keep using `Connective::*`; the owners are `Compositional` and
//!   `Operational`.
//!
//! ## Limits
//!
//! - No independent implementation here; no store, Element or runtime service.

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

pub use Compositional::{
	Build,
	Cfg,
	Element_Assembly,
	Element_Assembly_Test,
	Environment,
	Fatal,
	Graph::*,
	Internal,
	Keyed,
	Ladder,
	Logged,
	Lookup,
	Names,
	Panicked,
	Recover,
	Refused,
	Regime,
	Routes,
	Trigger,
};
pub use Operational::Activation;

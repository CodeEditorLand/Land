//! # LibraryStore::Test::Connection: reducer-to-reducer edges are rows
//!
//! ## Contract
//!
//! - `Connection::Edges(<Store>, <From>)` MUST return outgoing edges ordered by
//!   `Order`.
//! - `Connection::Write` MUST refuse a self-edge and an unknown `Kind`
//!   (mechanism: `Result`).
//! - `Connection::Follow(<Store>, <From>)` MUST run `Compose` targets and
//!   return the edge ids; `Of_Kind` MUST filter by kind.
//! - `Connection::Derive(<Store>)` MUST fold the default reducer graph into
//!   edges, including `Tree::Derive -> Capability::Derive` of kind `Order`.
//! - `Reducer::Run(<Store>, "Freeze::Run")` MUST compose the pipeline, seal a
//!   variant lock and pass `Lock::Verify` (mechanism: `Result`).
//! - `LibraryStore::Build::Check::Run::Fn` MUST report
//!   `Every_Connection_Names_A_Reducer` for a connection to an unknown reducer
//!   and `Connection_Acyclic` for a cycle.
//!
//! ## Limits
//!
//! - Covers only the seeded reducers and a few edge shapes; it does not test
//!   ordering beyond two edges or multiple cycles.
//! - Scratch files are removed at the end of each test.
//!
//! Because: connections are the graph that drives cascade order and the
//! checks that guard it.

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

#[path = "Connection/edges_returns_outgoing_edges_in_order.rs"]
pub mod edges_returns_outgoing_edges_in_order;

#[path = "Connection/a_self_edge_is_refused.rs"]
pub mod a_self_edge_is_refused;

#[path = "Connection/a_bad_kind_is_refused.rs"]
pub mod a_bad_kind_is_refused;

#[path = "Connection/follow_runs_compose_and_after_edges_in_order.rs"]
pub mod follow_runs_compose_and_after_edges_in_order;

#[path = "Connection/derive_folds_the_reducer_graph_into_edges.rs"]
pub mod derive_folds_the_reducer_graph_into_edges;

#[path = "Connection/freeze_run_composes_the_pipeline_in_one_transaction.rs"]
pub mod freeze_run_composes_the_pipeline_in_one_transaction;

#[path = "Connection/a_connection_naming_an_unknown_reducer_is_a_diagnostic.rs"]
pub mod a_connection_naming_an_unknown_reducer_is_a_diagnostic;

#[path = "Connection/a_connection_cycle_is_a_diagnostic.rs"]
pub mod a_connection_cycle_is_a_diagnostic;

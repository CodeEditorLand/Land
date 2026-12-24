//! # Connective::Test::Round: graph, cell, port, attribute and build round-trips
//!
//! ## Contract
//!
//! - `Compositional::Graph::Connective::Fold(<Nodes>, <Connections>) -> Result`
//!   MUST refuse a dangling connection and a cycle (mechanism: `Result`), and
//!   MUST deduplicate nodes and connections.
//! - `Compositional::Graph::Connective::Text()`/`Parse` MUST round-trip and
//!   keep the digest; `Check_Digest()` and `Validate()` MUST accept a folded
//!   graph and MUST refuse a dangling connection (mechanism: `Result`).
//! - `Cell::Check()` MUST refuse an unnamed port; `Cell::Normalise()` MUST sort
//!   ports and attributes and keep the digest stable; `Has_Port`, `Ports_Of`,
//!   `Has_Attribute` and `Attribute` MUST report the expected members.
//! - `Port::Text()`/`Parse` and `Attribute::Text()`/`Parse` MUST round-trip
//!   tab-separated records and MUST return `None` for missing, empty, extra or
//!   unknown fields (mechanism: `Option`).
//! - `Activation`/`Receipt` MUST round-trip through `Text()`/`Parse`, pass
//!   `Check()` and report `Passed()` for `Completed`.
//! - `Closure(<Root>)` MUST follow dependency edges; `Roots()` and `Leaves()`
//!   MUST report the graph ends; `Subgraph` MUST keep only the named nodes and
//!   their connections; `Merge` MUST combine graphs and keep a valid digest.
//! - `Assembly_Graph` MUST build the material, provider and requirement nodes
//!   with three connections and a valid digest.
//! - `Node::Parse`/`Connection::Parse` MUST invert `Key()` and MUST return
//!   `None` for unknown or empty keys (mechanism: `Option`).
//! - `Edge`, `Port_Direction` and `Port_Kind` MUST round-trip `Name()`/`Parse`.
//! - `Build::Parse` MUST round-trip `Text()`/`Digest()`; `Watch_Exact` MUST
//!   keep duplicates.
//!
//! ## Limits
//!
//! - Only the fixed graphs and vocabulary values in the tests are exercised;
//!   arbitrary graph shapes are not enumerated.
//! - No store, filesystem or network access is performed.
//!
//! Because: the backplane graph and its tab-separated records are the wire
//! format other Elements parse, so round-trip and refusal are the boundary.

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

//! Schema index: declares the test leaves under `Round/`; each leaf owns one
//! test.

#[path = "Round/Graph.rs"]
pub mod Graph;

#[path = "Round/Cell.rs"]
pub mod Cell;

#[path = "Round/Records.rs"]
pub mod Records;

#[path = "Round/Assembly.rs"]
pub mod Assembly;

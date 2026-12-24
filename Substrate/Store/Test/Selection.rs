//! # LibraryStore::Test::Selection: the solver picks the composition that provides every required capability
//!
//! ## Contract
//!
//! - `Selection::Derive(<Constraint>, <Compositions>, <Capabilities>)` MUST
//!   pick the composition that provides all required capabilities and none
//!   forbidden, and MUST resolve a capability through a root-closure tree.
//! - It MUST refuse an ambiguous capability provided by two compositions, an
//!   unsatisfiable required-and-forbidden pair, an unknown required capability
//!   and an empty host, naming the relevant capability or compositions
//!   (mechanism: `Result`).
//! - A forbidden capability MUST exclude the composition that provides it.
//!
//! ## Limits
//!
//! - Fixture rows only; no store is opened, and only two compositions and three
//!   capabilities are exercised.
//! - The tests do not cover multiple active constraints or capability
//!   feature/token requirements.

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

#[path = "Selection/a_required_capability_selects_the_composition_that_provides_it.rs"]
pub mod a_required_capability_selects_the_composition_that_provides_it;

#[path = "Selection/a_capability_provided_twice_is_refused_as_ambiguous.rs"]
pub mod a_capability_provided_twice_is_refused_as_ambiguous;

#[path = "Selection/a_required_and_forbidden_capability_is_refused_as_unsatisfiable.rs"]
pub mod a_required_and_forbidden_capability_is_refused_as_unsatisfiable;

#[path = "Selection/an_unknown_required_capability_is_refused_by_name.rs"]
pub mod an_unknown_required_capability_is_refused_by_name;

#[path = "Selection/an_empty_host_is_refused.rs"]
pub mod an_empty_host_is_refused;

#[path = "Selection/a_forbidden_capability_excludes_the_composition_that_provides_it.rs"]
pub mod a_forbidden_capability_excludes_the_composition_that_provides_it;

//! # LibraryStore::Test::Boundary: boundary projection keyed by service row
//!
//! ## Contract
//!
//! - `Boundary::Derive(<Store>) -> Result` MUST produce one boundary per
//!   `Service` row, keyed `<ServiceID>@<Module>`, so two rows sharing an id in
//!   different modules MUST remain distinct.
//! - `Boundary::Write(<Store>, <Rows>)` MUST persist the derived rows, and
//!   `LibraryStore::Build::Check::Run::Fn` MUST report no
//!   `Boundary_Matches_Derive` or `Every_Boundary_Names_A_Service` diagnostics
//!   (mechanism: `Result` and check list).
//! - A service symbol `I<Class>` MUST attach the `<Module>#<Class>` schema to
//!   its boundary.
//! - A service whose decorator type argument names an interface MUST attach
//!   that interface's schema instead.
//!
//! ## Limits
//!
//! - Uses scratch stores and a fixed set of capabilities, compositions, routes
//!   and selections; it does not cover other schema kinds.
//! - Removes the scratch file at the end of each test; a panic leaves it
//!   behind.
//!
//! Because: the bare service id collides across modules, so the row key must
//! include the module.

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

#[path = "Boundary/two_service_rows_sharing_an_id_derive_two_boundaries.rs"]
pub mod two_service_rows_sharing_an_id_derive_two_boundaries;

#[path = "Boundary/boundary_attaches_the_class_schema_of_a_decorator_typed_service.rs"]
pub mod boundary_attaches_the_class_schema_of_a_decorator_typed_service;

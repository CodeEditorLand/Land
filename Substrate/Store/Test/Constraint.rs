//! # LibraryStore::Test::Constraint: constraint rows, refusals and selection derivation
//!
//! ## Contract
//!
//! - `Constraint::Defaults()` MUST round-trip through `Write`/`Read`.
//! - `Constraint::Write` MUST refuse an empty host naming `host` and an id in
//!   both `Required` and `Forbidden` naming that id (mechanism: `Result`).
//! - `Selection::Derive(<Constraint>, <Compositions>, <Capabilities>)` MUST
//!   equal `Selection::Defaults()` for the `Active` row (`Desktop+Sky` on
//!   `Desktop`).
//! - `Reducer::Run(<Store>, "Selection::Derive")` MUST write the active
//!   selection and a `Selection::Derive` reduction row with `Seq` 1.
//! - `Constraint::From("Mountain", <Features>)` MUST require `CommandRelay`,
//!   `Window` and `DocumentService` with no forbidden ids.
//! - `Constraint::From("Browser", ...)` MUST yield `Desktop` when `tauri_ipc`
//!   is true and `Server` with `DocumentService` required and `Window`
//!   forbidden when both host features are false.
//! - `Constraint::From` MUST refuse an empty feature list naming `bundler`,
//!   `Electron` naming its destination, and an unknown workbench by name
//!   (mechanism: `Result`).
//! - `From` MUST round-trip through `Selection::Derive`: `Mountain` derives
//!   `Desktop+Sky`/`Desktop` and web `Browser` derives `Headless`/`Server`.
//!
//! ## Limits
//!
//! - Only the `Mountain`, `Browser`, `Electron` and one unknown workbench are
//!   covered; other workbench names are not enumerated.
//! - Scratch stores are created per test by the support fixture.
//!
//! Because: the selection solver is the contract between constraints,
//! capabilities and compositions.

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

#[path = "Constraint/desired_round_trips_through_a_scratch_store.rs"]
pub mod desired_round_trips_through_a_scratch_store;

#[path = "Constraint/desired_refuses_an_empty_host_or_conflicting_lists.rs"]
pub mod desired_refuses_an_empty_host_or_conflicting_lists;

#[path = "Constraint/selection_defaults_equal_the_solver_on_default_rows.rs"]
pub mod selection_defaults_equal_the_solver_on_default_rows;

#[path = "Constraint/selection_derive_reducer_writes_the_active_selection_and_a_reduction.rs"]
pub mod selection_derive_reducer_writes_the_active_selection_and_a_reduction;

#[path = "Constraint/from_mountain_yields_desktop_and_three_required.rs"]
pub mod from_mountain_yields_desktop_and_three_required;

#[path = "Constraint/from_browser_with_tauri_ipc_yields_desktop.rs"]
pub mod from_browser_with_tauri_ipc_yields_desktop;

#[path = "Constraint/from_browser_without_host_features_yields_server.rs"]
pub mod from_browser_without_host_features_yields_server;

#[path = "Constraint/from_empty_features_is_refused_as_bundler.rs"]
pub mod from_empty_features_is_refused_as_bundler;

#[path = "Constraint/from_electron_is_refused_by_name.rs"]
pub mod from_electron_is_refused_by_name;

#[path = "Constraint/from_unknown_workbench_is_refused_by_name.rs"]
pub mod from_unknown_workbench_is_refused_by_name;

#[path = "Constraint/from_round_trips_through_selection_derive.rs"]
pub mod from_round_trips_through_selection_derive;

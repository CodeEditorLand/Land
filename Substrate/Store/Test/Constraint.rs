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

use Support::Fixture;

#[test]
fn desired_round_trips_through_a_scratch_store() {
	let Fixture = Fixture::New("roundtrip");

	let Store = Fixture.Store();

	let Rows = LibraryStore::Constraint::Defaults();

	LibraryStore::Constraint::Write(&Store, &Rows).expect("writes constraints");

	let Read =
		LibraryStore::Constraint::Read(&Store).expect("reads constraints");

	assert_eq!(Read, Rows);
}

#[test]
fn desired_refuses_an_empty_host_or_conflicting_lists() {
	let Fixture = Fixture::New("refusals");

	let Store = Fixture.Store();

	let Base = LibraryStore::Constraint::Defaults()
		.into_iter()
		.next()
		.expect("default constraint row");

	let No_Host =
		LibraryStore::Constraint::Type { Host:String::new(), ..Base.clone() };

	let Error = LibraryStore::Constraint::Write(&Store, &[No_Host])
		.expect_err("an empty host is refused at write");

	assert!(Error.contains("host"), "error names the host: {Error}");

	let Both = LibraryStore::Constraint::Type {
		Forbidden:vec![String::from("Window")],
		..Base.clone()
	};

	let Error = LibraryStore::Constraint::Write(&Store, &[Both])
		.expect_err("an id in both lists is refused at write");

	assert!(
		Error.contains("Window"),
		"error names the conflicting id: {Error}"
	);
}

#[test]
fn selection_defaults_equal_the_solver_on_default_rows() {
	let Wanted = LibraryStore::Constraint::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Active")
		.expect("the active constraint row");

	let Compositions = LibraryStore::Composition::Defaults();

	let Capabilities = LibraryStore::Capability::Defaults();

	let Derived =
		LibraryStore::Selection::Derive(&Wanted, &Compositions, &Capabilities)
			.expect("derives the default selection");

	let Defaults = LibraryStore::Selection::Defaults();

	assert_eq!(Defaults, vec![Derived]);

	assert_eq!(Defaults.len(), 1);

	assert_eq!(Defaults[0].ID, "Active");

	assert_eq!(Defaults[0].Composition, "Desktop+Sky");

	assert_eq!(Defaults[0].Host, "Desktop");
}

#[test]
fn selection_derive_reducer_writes_the_active_selection_and_a_reduction() {
	let Fixture = Fixture::New("reducer");

	let Store = Fixture.Store();

	LibraryStore::Constraint::Write(
		&Store,
		&LibraryStore::Constraint::Defaults(),
	)
	.expect("writes constraints");

	LibraryStore::Capability::Write(
		&Store,
		&LibraryStore::Capability::Defaults(),
	)
	.expect("writes capabilities");

	LibraryStore::Composition::Write(
		&Store,
		&LibraryStore::Composition::Defaults(),
	)
	.expect("writes compositions");

	let Summary = LibraryStore::Reducer::Run(&Store, "Selection::Derive")
		.expect("runs Selection::Derive");

	assert!(
		Summary.contains("Selection::Derive"),
		"the summary names the reducer: {Summary}"
	);

	let Active =
		LibraryStore::Selection::Active(&Store).expect("active selection");

	assert_eq!(Active.ID, "Active");

	assert_eq!(Active.Composition, "Desktop+Sky");

	assert_eq!(Active.Host, "Desktop");

	let Reductions =
		LibraryStore::Reduction::Read(&Store).expect("reads reductions");

	assert!(
		Reductions
			.iter()
			.any(|Each| Each.Reducer == "Selection::Derive" && Each.Seq == 1),
		"a reduction row was appended: {Reductions:?}"
	);
}

#[test]
fn from_mountain_yields_desktop_and_three_required() {
	let Features = vec![(String::from("tauri_ipc"), true)];

	let Row = LibraryStore::Constraint::From("Mountain", &Features)
		.expect("Mountain maps to a constraint row");

	assert_eq!(Row.ID, "Active");

	assert_eq!(Row.Host, "Desktop");

	assert_eq!(
		Row.Required,
		vec![
			String::from("CommandRelay"),
			String::from("Window"),
			String::from("DocumentService"),
		]
	);

	assert!(Row.Forbidden.is_empty());
}

#[test]
fn from_browser_with_tauri_ipc_yields_desktop() {
	let Features = vec![
		(String::from("tauri_ipc"), true),
		(String::from("mountain_providers"), false),
	];

	let Row = LibraryStore::Constraint::From("Browser", &Features)
		.expect("Browser with tauri_ipc maps to a constraint row");

	assert_eq!(Row.ID, "Active");

	assert_eq!(Row.Host, "Desktop");

	assert_eq!(
		Row.Required,
		vec![
			String::from("CommandRelay"),
			String::from("Window"),
			String::from("DocumentService"),
		]
	);

	assert!(Row.Forbidden.is_empty());
}

#[test]
fn from_browser_without_host_features_yields_server() {
	let Features = vec![
		(String::from("tauri_ipc"), false),
		(String::from("mountain_providers"), false),
	];

	let Row = LibraryStore::Constraint::From("Browser", &Features)
		.expect("Browser without host features maps to a constraint row");

	assert_eq!(Row.ID, "Active");

	assert_eq!(Row.Host, "Server");

	assert_eq!(Row.Required, vec![String::from("DocumentService")]);

	assert_eq!(Row.Forbidden, vec![String::from("Window")]);
}

#[test]
fn from_empty_features_is_refused_as_bundler() {
	let Error = LibraryStore::Constraint::From("Browser", &[])
		.expect_err("a profile with no features has no host");

	assert!(
		Error.contains("no features") && Error.contains("bundler"),
		"error names the bundler profile: {Error}"
	);
}

#[test]
fn from_electron_is_refused_by_name() {
	let Features = vec![(String::from("tauri_ipc"), true)];

	let Error = LibraryStore::Constraint::From("Electron", &Features)
		.expect_err("Electron has no destination yet");

	assert!(
		Error.contains("Electron") && Error.contains("destination"),
		"error names the Electron host: {Error}"
	);
}

#[test]
fn from_unknown_workbench_is_refused_by_name() {
	let Features = vec![(String::from("tauri_ipc"), true)];

	let Error = LibraryStore::Constraint::From("Widget", &Features)
		.expect_err("an unknown workbench is refused");

	assert!(
		Error.contains("Widget"),
		"error names the unknown workbench: {Error}"
	);
}

#[test]
fn from_round_trips_through_selection_derive() {
	let Compositions = LibraryStore::Composition::Defaults();

	let Capabilities = LibraryStore::Capability::Defaults();

	let Mountain = LibraryStore::Constraint::From(
		"Mountain",
		&[(String::from("tauri_ipc"), true)],
	)
	.expect("Mountain maps to a constraint row");

	let Derived = LibraryStore::Selection::Derive(
		&Mountain,
		&Compositions,
		&Capabilities,
	)
	.expect("Mountain row derives a selection");

	assert_eq!(Derived.Composition, "Desktop+Sky");

	assert_eq!(Derived.Host, "Desktop");

	let Web_Browser = LibraryStore::Constraint::From(
		"Browser",
		&[
			(String::from("tauri_ipc"), false),
			(String::from("mountain_providers"), false),
		],
	)
	.expect("web-browser maps to a constraint row");

	let Derived = LibraryStore::Selection::Derive(
		&Web_Browser,
		&Compositions,
		&Capabilities,
	)
	.expect("web-browser row derives a selection");

	assert_eq!(Derived.Composition, "Headless");

	assert_eq!(Derived.Host, "Server");
}

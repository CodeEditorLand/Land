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

/// One composition fixture row.
fn Composition(
	ID:&str,

	Capabilities:&[&str],

	Roots:&[&str],
) -> LibraryStore::Composition::Type {
	LibraryStore::Composition::Type {
		Capabilities:Capabilities
			.iter()
			.map(|Each| String::from(*Each))
			.collect(),

		ID:String::from(ID),

		Roots:Roots.iter().map(|Each| String::from(*Each)).collect(),
	}
}

/// One capability fixture row.
fn Capability(ID:&str, Tree:&str) -> LibraryStore::Capability::Type {
	LibraryStore::Capability::Type {
		Compiled:false,

		Feature:String::new(),

		ID:String::from(ID),

		Provided_By:String::from("Fixture"),

		Tokens:Vec::new(),

		Tree:String::from(Tree),
	}
}

/// One constraint fixture row: the active constraint set the solver consumes.
fn Wanted(
	Host:&str,

	Required:&[&str],

	Forbidden:&[&str],
) -> LibraryStore::Constraint::Type {
	LibraryStore::Constraint::Type {
		Forbidden:Forbidden.iter().map(|Each| String::from(*Each)).collect(),

		Host:String::from(Host),

		ID:String::from("Active"),

		Required:Required.iter().map(|Each| String::from(*Each)).collect(),
	}
}

/// The two compositions and the capability rows of the fixture.
fn Row() -> (Vec<LibraryStore::Composition::Type>, Vec<LibraryStore::Capability::Type>) {
	(
		vec![
			Composition(
				"Desktop+Sky",
				&["CommandRelay", "Window", "DocumentService"],
				&[],
			),
			Composition("Headless", &[], &["files"]),
		],

		vec![
			Capability("CommandRelay", ""),

			Capability("Window", ""),

			Capability("DocumentService", "files"),
		],
	)
}

#[test]
fn a_required_capability_selects_the_composition_that_provides_it() {

	let (Compositions, Capabilities) = Row();

	let Selection = LibraryStore::Selection::Derive(
		&Wanted("Desktop", &["Window"], &[]),

		&Compositions,

		&Capabilities,
	)
	.expect("Desktop+Sky provides Window");

	assert_eq!(Selection.ID, "Active");

	assert_eq!(Selection.Composition, "Desktop+Sky");

	assert_eq!(Selection.Host, "Desktop");
}

#[test]
fn a_capability_provided_twice_is_refused_as_ambiguous() {

	let (Compositions, Capabilities) = Row();

	let Error = LibraryStore::Selection::Derive(
		&Wanted("Server", &["DocumentService"], &[]),

		&Compositions,

		&Capabilities,
	)
	.expect_err("both compositions provide DocumentService");

	assert!(Error.contains("ambiguous"), "error names the ambiguity: {Error}");

	assert!(Error.contains("Desktop+Sky"), "error names Desktop+Sky: {Error}");

	assert!(Error.contains("Headless"), "error names Headless: {Error}");
}

#[test]
fn a_required_and_forbidden_capability_is_refused_as_unsatisfiable() {

	let (Compositions, Capabilities) = Row();

	let Error = LibraryStore::Selection::Derive(
		&Wanted("Desktop", &["Window"], &["Window"]),

		&Compositions,

		&Capabilities,
	)
	.expect_err("no composition both provides and forbids Window");

	assert!(
		Error.contains("Window"),

		"error names the unsatisfiable requirement: {Error}"
	);

	assert!(
		Error.contains("Desktop+Sky") && Error.contains("Headless"),

		"error lists the compositions tried: {Error}"
	);
}

#[test]
fn an_unknown_required_capability_is_refused_by_name() {

	let (Compositions, Capabilities) = Row();

	let Error = LibraryStore::Selection::Derive(
		&Wanted("Desktop", &["MissingCapability"], &[]),

		&Compositions,

		&Capabilities,
	)
	.expect_err("no composition provides MissingCapability");

	assert!(
		Error.contains("MissingCapability"),

		"error names the missing capability: {Error}"
	);

	assert!(
		Error.contains("Desktop+Sky") && Error.contains("Headless"),

		"error lists the compositions tried: {Error}"
	);
}

#[test]
fn an_empty_host_is_refused() {

	let (Compositions, Capabilities) = Row();

	let Error = LibraryStore::Selection::Derive(
		&Wanted("", &["Window"], &[]),

		&Compositions,

		&Capabilities,
	)
	.expect_err("an empty host is refused");

	assert!(Error.contains("host"), "error names the missing host: {Error}");
}

#[test]
fn a_forbidden_capability_excludes_the_composition_that_provides_it() {

	let (Compositions, Capabilities) = Row();

	let Selection = LibraryStore::Selection::Derive(
		&Wanted("Server", &["DocumentService"], &["Window"]),

		&Compositions,

		&Capabilities,
	)
	.expect("Headless provides DocumentService by root closure");

	assert_eq!(Selection.ID, "Active");

	assert_eq!(Selection.Composition, "Headless");

	assert_eq!(Selection.Host, "Server");
}

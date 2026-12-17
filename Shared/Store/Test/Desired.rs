//! The desired constraints family and the selection reducer: a scratch store
//! round-trips the family, refuses contradictory constraints, and derives the
//! active selection through `Selection::Derive`.

use std::path::PathBuf;

/// A scratch store, removed when the test ends.
struct Fixture {
	Root:PathBuf,
}

impl Fixture {
	fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("store-desired-{Name}-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch directory");

		Self { Root }
	}

	fn Store(&self) -> PathBuf { self.Root.join("Knowledge.redb") }
}

impl Drop for Fixture {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

#[test]
fn desired_round_trips_through_a_scratch_store() {
	let Fixture = Fixture::New("roundtrip");

	let Store = Fixture.Store();

	let Rows = Store::Desired::Defaults();

	Store::Desired::Write(&Store, &Rows).expect("writes desired");

	let Read = Store::Desired::Read(&Store).expect("reads desired");

	assert_eq!(Read, Rows);
}

#[test]
fn desired_refuses_an_empty_host_or_conflicting_lists() {
	let Fixture = Fixture::New("refusals");

	let Store = Fixture.Store();

	let Base = Store::Desired::Defaults()
		.into_iter()
		.next()
		.expect("default desired row");

	let No_Host = Store::Desired::Type {
		Host:String::new(),
		..Base.clone()
	};

	let Error = Store::Desired::Write(&Store, &[No_Host])
		.expect_err("an empty host is refused at write");

	assert!(Error.contains("host"), "error names the host: {Error}");

	let Both = Store::Desired::Type {
		Forbidden:vec![String::from("Window")],
		..Base.clone()
	};

	let Error = Store::Desired::Write(&Store, &[Both])
		.expect_err("an id in both lists is refused at write");

	assert!(Error.contains("Window"), "error names the conflicting id: {Error}");
}

#[test]
fn selection_defaults_equal_the_solver_on_default_rows() {
	let Desired = Store::Desired::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Active")
		.expect("the active desired row");

	let Compositions = Store::Composition::Defaults();

	let Capabilities = Store::Capability::Defaults();

	let Required:Vec<&str> =
		Desired.Required.iter().map(|Each| Each.as_str()).collect();

	let Forbidden:Vec<&str> =
		Desired.Forbidden.iter().map(|Each| Each.as_str()).collect();

	let Derived = Store::Selection::Derive(
		&Desired.Host,
		&Required,
		&Forbidden,
		&Compositions,
		&Capabilities,
	)
	.expect("derives the default selection");

	let Defaults = Store::Selection::Defaults();

	assert_eq!(Defaults, vec![Derived]);

	assert_eq!(Defaults.len(), 1);

	assert_eq!(Defaults[0].Id, "Active");

	assert_eq!(Defaults[0].Composition, "Desktop+Sky");

	assert_eq!(Defaults[0].Destination, "Desktop");
}

#[test]
fn selection_derive_reducer_writes_the_active_selection_and_a_reduction() {
	let Fixture = Fixture::New("reducer");

	let Store = Fixture.Store();

	Store::Desired::Write(&Store, &Store::Desired::Defaults())
		.expect("writes desired");

	Store::Capability::Write(&Store, &Store::Capability::Defaults())
		.expect("writes capabilities");

	Store::Composition::Write(&Store, &Store::Composition::Defaults())
		.expect("writes compositions");

	let Summary = Store::Reducer::Run(&Store, "Selection::Derive")
		.expect("runs Selection::Derive");

	assert!(
		Summary.contains("Selection::Derive"),
		"the summary names the reducer: {Summary}"
	);

	let Active = Store::Selection::Active(&Store).expect("active selection");

	assert_eq!(Active.Id, "Active");

	assert_eq!(Active.Composition, "Desktop+Sky");

	assert_eq!(Active.Destination, "Desktop");

	let Reductions =
		Store::Reduction::Read(&Store).expect("reads reductions");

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

	let Row = Store::Desired::From("Mountain", &Features)
		.expect("Mountain maps to a desired row");

	assert_eq!(Row.Id, "Active");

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

	let Row = Store::Desired::From("Browser", &Features)
		.expect("Browser with tauri_ipc maps to a desired row");

	assert_eq!(Row.Id, "Active");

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

	let Row = Store::Desired::From("Browser", &Features)
		.expect("Browser without host features maps to a desired row");

	assert_eq!(Row.Id, "Active");

	assert_eq!(Row.Host, "Server");

	assert_eq!(Row.Required, vec![String::from("DocumentService")]);

	assert_eq!(Row.Forbidden, vec![String::from("Window")]);
}

#[test]
fn from_empty_features_is_refused_as_bundler() {
	let Error = Store::Desired::From("Browser", &[])
		.expect_err("a profile with no features has no host");

	assert!(
		Error.contains("no features") && Error.contains("bundler"),
		"error names the bundler profile: {Error}"
	);
}

#[test]
fn from_electron_is_refused_by_name() {
	let Features = vec![(String::from("tauri_ipc"), true)];

	let Error = Store::Desired::From("Electron", &Features)
		.expect_err("Electron has no destination yet");

	assert!(
		Error.contains("Electron") && Error.contains("destination"),
		"error names the Electron host: {Error}"
	);
}

#[test]
fn from_unknown_workbench_is_refused_by_name() {
	let Features = vec![(String::from("tauri_ipc"), true)];

	let Error = Store::Desired::From("Widget", &Features)
		.expect_err("an unknown workbench is refused");

	assert!(
		Error.contains("Widget"),
		"error names the unknown workbench: {Error}"
	);
}

#[test]
fn from_round_trips_through_selection_derive() {
	let Compositions = Store::Composition::Defaults();

	let Capabilities = Store::Capability::Defaults();

	let Mountain = Store::Desired::From(
		"Mountain",
		&[(String::from("tauri_ipc"), true)],
	)
	.expect("Mountain maps to a desired row");

	let Required:Vec<&str> =
		Mountain.Required.iter().map(|Each| Each.as_str()).collect();

	let Forbidden:Vec<&str> =
		Mountain.Forbidden.iter().map(|Each| Each.as_str()).collect();

	let Derived = Store::Selection::Derive(
		&Mountain.Host,
		&Required,
		&Forbidden,
		&Compositions,
		&Capabilities,
	)
	.expect("Mountain row derives a selection");

	assert_eq!(Derived.Composition, "Desktop+Sky");

	assert_eq!(Derived.Destination, "Desktop");

	let Web_Browser = Store::Desired::From(
		"Browser",
		&[
			(String::from("tauri_ipc"), false),
			(String::from("mountain_providers"), false),
		],
	)
	.expect("web-browser maps to a desired row");

	let Required:Vec<&str> =
		Web_Browser.Required.iter().map(|Each| Each.as_str()).collect();

	let Forbidden:Vec<&str> =
		Web_Browser.Forbidden.iter().map(|Each| Each.as_str()).collect();

	let Derived = Store::Selection::Derive(
		&Web_Browser.Host,
		&Required,
		&Forbidden,
		&Compositions,
		&Capabilities,
	)
	.expect("web-browser row derives a selection");

	assert_eq!(Derived.Composition, "Headless");

	assert_eq!(Derived.Destination, "Server");
}

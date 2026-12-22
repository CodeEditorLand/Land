//! # LibraryStore::Test::Host: host adapters and their artefact placements
//!
//! ## Contract
//!
//! - `Host::Defaults()` MUST declare five adapters, including disk `Tauri`
//!   (`FrontendDist = "Target/frontend"`: the localhost plugin serves the
//!   embedded asset map), `Tauri-Embed` (`FrontendDist = "Target/frontend"`)
//!   and `Tauri-Server` (a URL `FrontendDist`: the window loads the node
//!   server, so no frontend is embedded).
//! - `HostEntry::Defaults()` MUST give every host at least one entry using mode
//!   `Disk` or `Embed`, and its disk/embedded maps MUST place the pinned
//!   resource keys.
//! - `Host::Write` MUST refuse an empty `Root`, and `HostEntry::Write` MUST
//!   refuse an empty `From` or an unknown `Mode`, naming the field (mechanism:
//!   `Result`).
//! - `Check::Run::Fn` MUST report an empty host and a host entry pointing at an
//!   absent artefact.
//!
//! ## Limits
//!
//! - Counts and placement maps are pinned to the current defaults, so adding an
//!   adapter or placement requires updating this test.
//! - The test inspects declared rows and checks; it does not run Tauri
//!   packaging or copy resources.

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

#[path = "../Support.rs"]
mod Support;

use Support::Fixture;

/// One host row.
fn Host(ID:&str, Root:&str, FrontendDist:&str) -> LibraryStore::Host::Type {
	LibraryStore::Host::Type {
		FrontendDist:String::from(FrontendDist),

		ID:String::from(ID),

		Root:String::from(Root),
	}
}

/// One host entry row.
fn Entry(
	Host:&str,
	From:&str,
	To:&str,
	Mode:&str,
) -> LibraryStore::Host::Entry::Type {
	LibraryStore::Host::Entry::Type {
		From:String::from(From),

		Host:String::from(Host),

		Mode:String::from(Mode),

		To:String::from(To),
	}
}

#[test]
fn hosts_and_entries_round_trip_on_a_scratch_store() {
	let Fixture = Fixture::New("round");

	let Store = Fixture.Store();

	LibraryStore::Host::Write(&Store, &LibraryStore::Host::Defaults())
		.expect("writes hosts");

	LibraryStore::Host::Entry::Write(
		&Store,
		&LibraryStore::Host::Entry::Defaults(),
	)
	.expect("writes host entries");

	let Hosts = LibraryStore::Host::Read(&Store).expect("reads hosts");

	assert_eq!(Hosts.len(), 5, "five host adapters");

	assert!(
		Hosts.iter().any(|Each| {
			Each.ID == "Tauri" && Each.FrontendDist == "Target/frontend"
		}),
		"the disk Tauri host embeds the frontend for the localhost plugin"
	);

	assert!(
		Hosts.iter().any(|Each| {
			Each.ID == "Tauri-Embed" && Each.FrontendDist == "Target/frontend"
		}),
		"the embedded Tauri host names its frontend directory"
	);

	assert!(
		Hosts.iter().any(|Each| {
			Each.ID == "Tauri-Server"
				&& Each.FrontendDist.starts_with("http://")
		}),
		"the server Tauri host loads a URL and embeds no frontend"
	);

	let Entries =
		LibraryStore::Host::Entry::Read(&Store).expect("reads host entries");

	assert!(Entries.len() > 10, "entries for every host");

	for One in &Hosts {
		assert!(
			Entries.iter().any(|Each| Each.Host == One.ID),
			"host `{}` has an entry",
			One.ID
		);
	}

	for One in &Entries {
		assert!(
			matches!(One.Mode.as_str(), "Disk" | "Embed"),
			"entry `{}` has a known mode",
			One.From
		);
	}
}

#[test]
fn a_host_without_a_root_and_a_bad_entry_are_refused() {
	let Fixture = Fixture::New("refuse");

	let Store = Fixture.Store();

	let Fault = LibraryStore::Host::Write(&Store, &[Host("Tauri", "", "")])
		.unwrap_err();

	assert!(Fault.contains("root"), "error names the root: {Fault}");

	let Fault = LibraryStore::Host::Entry::Write(
		&Store,
		&[Entry("Tauri", "", "x", "Disk")],
	)
	.unwrap_err();

	assert!(
		Fault.contains("source address"),
		"error names the source address: {Fault}"
	);

	let Fault = LibraryStore::Host::Entry::Write(
		&Store,
		&[Entry("Tauri", "a", "b", "Magic")],
	)
	.unwrap_err();

	assert!(Fault.contains("Magic"), "error names the mode: {Fault}");
}

#[test]
fn the_host_checks_name_an_empty_host_and_a_missing_source() {
	let Fixture = Fixture::New("checks");

	let Store = Fixture.Store();

	// `Check::Run::Fn` reads the active selection, so the scratch store carries
	// the default composition chain.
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

	LibraryStore::Route::Write(&Store, &LibraryStore::Route::Defaults())
		.expect("writes routes");

	LibraryStore::Selection::Write(
		&Store,
		&LibraryStore::Selection::Defaults(),
	)
	.expect("writes selections");

	std::fs::create_dir_all(Fixture.Root.join("tree")).expect("tree");

	std::fs::write(Fixture.Root.join("tree/one.js"), "alpha").expect("file");

	LibraryStore::Host::Write(
		&Store,
		&[Host("Tauri", "Contents/Resources", ""), Host("Empty", "Out", "")],
	)
	.expect("writes hosts");

	LibraryStore::Host::Entry::Write(
		&Store,
		&[
			Entry("Tauri", "tree/one.js", "one.js", "Disk"),
			Entry("Tauri", "tree/missing.js", "missing.js", "Disk"),
		],
	)
	.expect("writes entries");

	let Diagnostics =
		LibraryStore::Check::Run::Fn(&Store).expect("runs checks");

	let Bad:Vec<&LibraryStore::Check::Diagnostic> = Diagnostics
		.iter()
		.filter(|Each| {
			Each.Check == "Every_Host_Has_An_Entry"
				|| Each.Check == "Every_Host_Entry_Points_At_An_Artefact"
		})
		.collect();

	assert_eq!(Bad.len(), 2, "one empty host and one missing source: {Bad:?}");

	assert!(Bad.iter().any(|Each| {
		Each.Check == "Every_Host_Has_An_Entry" && Each.Subject == "Empty"
	}));

	assert!(Bad.iter().any(|Each| {
		Each.Check == "Every_Host_Entry_Points_At_An_Artefact"
			&& Each.Subject.contains("tree/missing.js")
	}));

	std::fs::write(Fixture.Root.join("tree/missing.js"), "beta").expect("file");

	let Diagnostics =
		LibraryStore::Check::Run::Fn(&Store).expect("runs checks");

	let Bad:Vec<&LibraryStore::Check::Diagnostic> = Diagnostics
		.iter()
		.filter(|Each| Each.Check == "Every_Host_Entry_Points_At_An_Artefact")
		.collect();

	assert!(Bad.is_empty(), "the source exists now: {Bad:?}");
}

/// The tauri resource key of a repo-relative source address (relative to
/// `Element/Mountain`, where `tauri.conf.json` lives).
fn Resource_Key(From:&str) -> String {
	match From.strip_prefix("Element/Mountain/") {
		Some(Rest) => Rest.to_string(),

		None => {
			match From.strip_prefix("Element/") {
				Some(Rest) => format!("../{Rest}"),

				None => From.to_string(),
			}
		},
	}
}

#[test]
fn the_host_entries_place_the_tauri_resource_maps_the_build_used_to_hand_copy()
{
	let Entries = LibraryStore::Host::Entry::Defaults();

	let Map = |Host:&str| -> bbtree::unsync::BBTreeMap<String, String> {
		Entries
			.iter()
			.filter(|Each| Each.Host == Host && Each.Mode == "Disk")
			.map(|Each| (Resource_Key(&Each.From), Each.To.clone()))
			.collect()
	};

	let Disk = Map("Tauri");

	assert_eq!(Disk.len(), 16, "the disk Tauri map has sixteen placements");

	for (Key, To) in [
		(
			"../Cocoon/Target/Bootstrap/Implementation/Cocoon",
			"Cocoon/Target/Bootstrap/Implementation/Cocoon",
		),
		(
			"../Rest/Target/Microsoft/VSCode/extensions.manifest.json",
			"extensions.manifest.json",
		),
		("../Sky/Target/product.json", "product.json"),
		("Proto/Vine.proto", "MountainRoute/Proto/Vine.proto"),
		("../Sky/Target/Favicon", "Favicon"),
		("../Sky/Target/Isolation", "Isolation"),
		("../Sky/Target/Manifest.json", "Manifest.json"),
		("../Sky/Target/_astro", "_astro"),
		("../Sky/Target/index.html", "index.html"),
		("../Rest/Target/Microsoft/VSCode/out/vs", "Static/Application/vs"),
		(
			"../Rest/Target/Microsoft/VSCode/node_modules",
			"Static/Application/node_modules",
		),
		("../Rest/Target/Microsoft/VSCode/extensions", "Static/extensions"),
		("../Worker/Target/Worker.js", "Worker.js"),
		("../Worker/Target/Worker", "Worker"),
		("../Worker/Target/Telemetry", "Telemetry"),
		(
			"../Rest/Target/Microsoft/VSCode/node_modules.asar",
			"Static/Application/node_modules.asar",
		),
	] {
		assert_eq!(
			Disk.get(Key).map(String::as_str),
			Some(To),
			"disk placement `{Key}`"
		);
	}

	let Embed = Map("Tauri-Embed");

	assert_eq!(
		Embed.len(),
		8,
		"the embedded Tauri map places eight resources on disk"
	);

	assert!(
		Embed.contains_key("../Cocoon/Target/Bootstrap/Implementation/Cocoon"),
		"the sidecar is placed on disk in the embedded tier"
	);

	assert!(
		!Embed.contains_key("../Rest/Target/Microsoft/VSCode/out/vs"),
		"the workbench tree is embedded, not placed"
	);

	let Server = Map("Tauri-Server");

	assert_eq!(
		Server.len(),
		8,
		"the server Tauri map places the server tree on disk"
	);

	for (Key, To) in [
		(
			"../Rest/Target/Microsoft/VSCode/serve.js",
			"Server/Target/Microsoft/VSCode/serve.js",
		),
		(
			"../Rest/Target/Microsoft/VSCode/out",
			"Server/Target/Microsoft/VSCode/out",
		),
		(
			"../Rest/Target/Microsoft/VSCode/extensions",
			"Server/Target/Microsoft/VSCode/extensions",
		),
		(
			"../Rest/Target/Microsoft/VSCode/node_modules",
			"Server/Target/Microsoft/VSCode/node_modules",
		),
		(
			"../Rest/Target/Microsoft/VSCode/product.json",
			"Server/Target/Microsoft/VSCode/product.json",
		),
	] {
		assert_eq!(
			Server.get(Key).map(String::as_str),
			Some(To),
			"server placement `{Key}`"
		);
	}

	assert!(
		!Server.contains_key("../Rest/Target/Microsoft/VSCode/out/vs"),
		"the server host places the whole out tree, not the static copy"
	);
}

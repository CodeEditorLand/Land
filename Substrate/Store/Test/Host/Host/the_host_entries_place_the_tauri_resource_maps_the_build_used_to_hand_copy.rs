//! # LibraryStore::Test::Host::the_host_entries_place_the_tauri_resource_maps_the_build_used_to_hand_copy: the host entries place the tauri resource maps the build used to hand copy
//!
//! ## Contract
//!
//! - `Fn` pins the `the_host_entries_place_the_tauri_resource_maps_the_build_used_to_hand_copy` case as authored.

#[test]
fn Fn()
{
	let Entries = LibraryStore::Interface::Host::Declaration::Entry::Defaults();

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

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Host::Host::Fn as Host;
use crate::Support::Interface::Host::Entry::Fn as Entry;
use crate::Support::Interface::Host::Resource_Key::Fn as Resource_Key;

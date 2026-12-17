//! # Store::Host_Entry: one artefact placed by a host adapter
//!
//! ## What this is
//!
//! `Host_Entry` rows: `{ Host, From, To, Mode }` - one artefact a host places:
//! `From` is the repo-relative source address, `To` the product-relative
//! destination, `Mode` `Disk` or `Embed`. Keyed by `Host/From`.
//!
//! ## Why it exists
//!
//! Each entry used to be a literal in a host's own resource map; the same
//! relation was spelled once per host and drifted. As rows, every placement is
//! a fact the assembler reads and the checks gate.
//!
//! ## What it refuses
//!
//! - An entry without a host, a source address or a destination: refused at
//!   write.
//! - A mode outside `Disk` or `Embed`: refused at write, naming it.
//!
//! Schema index: `Host_Entry` declares the placements of each host adapter.

Family! {

	Host_Entry,

	Schema: "Land.Knowledge.HostEntry/dev",

	Table: Host_Entry,

	Title: "HostEntries",

	Projection: "host_entries",

	Fields {
		Host: String,

		From: String,

		To: String,

		Mode: String,
	},

	Key: |Each: &Type| format!("{}/{}", Each.Host, Each.From),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Host.is_empty() || Each.From.is_empty() || Each.To.is_empty() {
			return Err(String::from(
				"a host entry needs a host, a source address and a destination",
			));
		}

		if !matches!(Each.Mode.as_str(), "Disk" | "Embed") {
			return Err(format!(
				"host entry `{}` has unknown mode `{}`",

				Each.From, Each.Mode
			));
		}

		Ok(())
	},

	Message: "every host entry names its host, source address, destination and mode (Disk or Embed)",
}

/// The placements each host adapter declares, from the hand maps it replaces.
fn Defaults_Decl() -> Vec<Type> {
	let Row = |Host:&str, From:&str, To:&str, Mode:&str| {
		Type {
			Host:String::from(Host),

			From:String::from(From),

			To:String::from(To),

			Mode:String::from(Mode),
		}
	};

	let Cocoon = "Element/Cocoon/Target/Bootstrap/Implementation/Cocoon";

	let Manifest =
		"Element/Rest/Target/Microsoft/VSCode/extensions.manifest.json";

	let Product = "Element/Sky/Target/product.json";

	let Vine = "Element/Mountain/Proto/Vine.proto";

	let Fork = "Element/Mountain/scripts/cocoon/bootstrap-fork.js";

	let Vs = "Element/Rest/Target/Microsoft/VSCode/out/vs";

	let Extensions = "Element/Rest/Target/Microsoft/VSCode/extensions";

	let Asar = "Element/Rest/Target/Microsoft/VSCode/node_modules.asar";

	let Worker = "Element/Worker/Target/Worker.js";

	vec![
		// Tauri (FileSystem): the resource map of the disk dispersion.
		Row(
			"Tauri",
			Cocoon,
			"Cocoon/Target/Bootstrap/Implementation/Cocoon",
			"Disk",
		),
		Row("Tauri", Manifest, "extensions.manifest.json", "Disk"),
		Row("Tauri", Product, "product.json", "Disk"),
		Row("Tauri", Vine, "MountainRoute/Proto/Vine.proto", "Disk"),
		Row("Tauri", Fork, "scripts/cocoon/bootstrap-fork.js", "Disk"),
		Row("Tauri", "Element/Sky/Target/Favicon", "Favicon", "Disk"),
		Row("Tauri", "Element/Sky/Target/Isolation", "Isolation", "Disk"),
		Row(
			"Tauri",
			"Element/Sky/Target/Manifest.json",
			"Manifest.json",
			"Disk",
		),
		Row("Tauri", "Element/Sky/Target/_astro", "_astro", "Disk"),
		Row("Tauri", "Element/Sky/Target/index.html", "index.html", "Disk"),
		Row("Tauri", Vs, "Static/Application/vs", "Disk"),
		Row("Tauri", Extensions, "Static/Application/extensions", "Disk"),
		Row("Tauri", Worker, "Worker.js", "Disk"),
		Row("Tauri", Asar, "Static/Application/node_modules.asar", "Disk"),
		// Tauri-Embed: the embedded dispersion. The eight files are placed as
		// resources; the workbench tree and the frontend are declared as
		// embedded (`Mode: Embed`), not placed on disk.
		Row(
			"Tauri-Embed",
			Cocoon,
			"Cocoon/Target/Bootstrap/Implementation/Cocoon",
			"Disk",
		),
		Row("Tauri-Embed", Manifest, "extensions.manifest.json", "Disk"),
		Row("Tauri-Embed", Product, "product.json", "Disk"),
		Row("Tauri-Embed", Vine, "MountainRoute/Proto/Vine.proto", "Disk"),
		Row("Tauri-Embed", Fork, "scripts/cocoon/bootstrap-fork.js", "Disk"),
		Row("Tauri-Embed", "Element/Sky/Target/Favicon", "Favicon", "Disk"),
		Row("Tauri-Embed", "Element/Sky/Target/Isolation", "Isolation", "Disk"),
		Row(
			"Tauri-Embed",
			"Element/Sky/Target/Manifest.json",
			"Manifest.json",
			"Disk",
		),
		Row("Tauri-Embed", "Element/Sky/Target/_astro", "_astro", "Embed"),
		Row(
			"Tauri-Embed",
			"Element/Sky/Target/index.html",
			"index.html",
			"Embed",
		),
		Row("Tauri-Embed", Vs, "Static/Application/vs", "Embed"),
		Row(
			"Tauri-Embed",
			Extensions,
			"Static/Application/extensions",
			"Embed",
		),
		Row("Tauri-Embed", Worker, "Worker.js", "Embed"),
		Row(
			"Tauri-Embed",
			Asar,
			"Static/Application/node_modules.asar",
			"Embed",
		),
		// Node: upstream's resources/app shape the server serves.
		Row("Node", "Element/Rest/Target/Microsoft/VSCode/out", "out", "Disk"),
		Row("Node", Extensions, "extensions", "Disk"),
		Row(
			"Node",
			"Element/Rest/Target/Microsoft/VSCode/product.json",
			"product.json",
			"Disk",
		),
		Row(
			"Node",
			"Element/Rest/Target/Microsoft/VSCode/package.json",
			"package.json",
			"Disk",
		),
		Row(
			"Node",
			"Element/Rest/Target/Microsoft/VSCode/serve.js",
			"serve.js",
			"Disk",
		),
		Row(
			"Node",
			"Element/Rest/Target/Microsoft/VSCode/resources/server",
			"resources/server",
			"Disk",
		),
		Row("Node", Asar, "node_modules.asar", "Disk"),
		// Sky: the shell's Static/Application tree.
		Row("Sky", Vs, "Static/Application/vs", "Disk"),
		Row("Sky", Extensions, "Static/Application/extensions", "Disk"),
		Row("Sky", Asar, "Static/Application/node_modules.asar", "Disk"),
		Row("Sky", Worker, "Worker.js", "Disk"),
		Row(
			"Sky",
			Cocoon,
			"Cocoon/Target/Bootstrap/Implementation/Cocoon",
			"Disk",
		),
		Row("Sky", Vine, "MountainRoute/Proto/Vine.proto", "Disk"),
		Row("Sky", Fork, "scripts/cocoon/bootstrap-fork.js", "Disk"),
	]
}

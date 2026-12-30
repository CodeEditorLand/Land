//! # LibraryStore::Host_Entry: one artefact placed by a host adapter
//!
//! ## Contract
//!
//! - `Host_Entry` rows `{ Host, From, To, Mode }` MUST record one artefact
//!   placement keyed by `Host/From`; `Mode` is `Disk` or `Embed`.
//! - An entry without host, source or destination, or a mode outside
//!   `Disk`/`Embed`, MUST be refused at write naming it.
//!
//! ## Limits
//!
//! - Every placement is a fact the assembler reads and checks gate; no per-host
//!   literal map.
//! - Declaration only.

Family! {

	Host_Entry,

	Schema: "Land.Knowledge.HostEntry/dev",

	Table: Tabular::Storage::Table::Host::Adapter::Host_Entry::Const,

	Title: "HostEntries",

	Projection: "host_entries",

	Field {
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

		Operational::Seal::One_Of::Fn(
			"host entry",

			&Each.From,

			"mode",

			&Each.Mode,

			&["Disk", "Embed"],
		)?;

		Ok(())
	},

	Message: "every host entry names its host, source address, destination and mode (Disk or Embed)",
}

/// The placements each host adapter declares, from the hand maps it replaces.
fn Defaults_Decl() -> Vec<Type> {

	let Row = |Host:&str, From:&str, To:&str, Mode:&str| {
		Type {
			From:String::from(From),

			Host:String::from(Host),

			Mode:String::from(Mode),

			To:String::from(To),
		}
	};

	let Cocoon = "Element/Cocoon/Target/Bootstrap/Implementation/Cocoon";

	let Manifest =
		"Element/Rest/Target/Microsoft/VSCode/extensions.manifest.json";

	let Product = "Element/Sky/Target/product.json";

	let Vine = "Element/Mountain/Proto/Vine.proto";

	let Vs = "Element/Rest/Target/Microsoft/VSCode/out/vs";

	let Extensions = "Element/Rest/Target/Microsoft/VSCode/extensions";

	let Asar = "Element/Rest/Target/Microsoft/VSCode/node_modules.asar";

	let Worker = "Element/Worker/Target/Worker.js";

	let WorkerDir = "Element/Worker/Target/Worker";

	let WorkerTelemetry = "Element/Worker/Target/Telemetry";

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

		// `importAMDNodeModule("@xterm/addon-...", "lib/...")` resolves
		// against `nodeModulesPath` = `vs/../../node_modules`, i.e.
		// `Resources/Static/Application/node_modules`; without it the webview
		// gets the HTML fallback for the addon imports (4x `Unexpected token
		// '<'` in console).
		Row(
			"Tauri",

			"Element/Rest/Target/Microsoft/VSCode/node_modules",

			"Static/Application/node_modules",

			"Disk",
		),

		// The renderer's `ExtensionsScannerService` scans
		// `builtinExtensionsPath` = `/Static/extensions` (AppRoot +
		// ../extensions) through the file service →
		// `Resources/Static/extensions`; place the builtin extensions there so
		// they are readable on disk.
		Row("Tauri", Extensions, "Static/extensions", "Disk"),

		Row("Tauri", Worker, "Worker.js", "Disk"),

		Row("Tauri", WorkerDir, "Worker", "Disk"),

		Row("Tauri", WorkerTelemetry, "Telemetry", "Disk"),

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

		Row("Tauri-Embed", Extensions, "Static/extensions", "Disk"),

		Row("Tauri-Embed", Worker, "Worker.js", "Embed"),

		Row("Tauri-Embed", WorkerDir, "Worker", "Embed"),

		Row("Tauri-Embed", WorkerTelemetry, "Telemetry", "Embed"),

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

		// Tauri-Server: the `Server` route (Tauri shell, vanilla Node server
		// workbench and extension host). The bundle carries the server tree
		// the launcher (`ProcessManagement::ServerManagement`) spawns from
		// `Contents/Resources/Server/Target/Microsoft/VSCode/serve.js`; the
		// static workbench tree and the embedded frontend are not placed.
		// The destination root is `Server/`, not `Rest/`: `tauri_build`
		// copies every resource under `Target/<profile>/`, where a `Rest`
		// directory would collide with the `Rest` executable file.
		Row(
			"Tauri-Server",

			"Element/Rest/Target/Microsoft/VSCode/serve.js",

			"Server/Target/Microsoft/VSCode/serve.js",

			"Disk",
		),

		Row(
			"Tauri-Server",

			"Element/Rest/Target/Microsoft/VSCode/out",

			"Server/Target/Microsoft/VSCode/out",

			"Disk",
		),

		Row(
			"Tauri-Server",

			Extensions,

			"Server/Target/Microsoft/VSCode/extensions",

			"Disk",
		),

		Row(
			"Tauri-Server",

			Manifest,

			"Server/Target/Microsoft/VSCode/extensions.manifest.json",

			"Disk",
		),

		Row(
			"Tauri-Server",

			"Element/Rest/Target/Microsoft/VSCode/node_modules",

			"Server/Target/Microsoft/VSCode/node_modules",

			"Disk",
		),

		Row(
			"Tauri-Server",

			"Element/Rest/Target/Microsoft/VSCode/package.json",

			"Server/Target/Microsoft/VSCode/package.json",

			"Disk",
		),

		Row(
			"Tauri-Server",

			"Element/Rest/Target/Microsoft/VSCode/product.json",

			"Server/Target/Microsoft/VSCode/product.json",

			"Disk",
		),

		Row(
			"Tauri-Server",

			"Element/Rest/Target/Microsoft/VSCode/resources/server",

			"Server/Target/Microsoft/VSCode/resources/server",

			"Disk",
		),

		// Sky: the shell's Static/Application tree.
		Row("Sky", Vs, "Static/Application/vs", "Disk"),

		Row("Sky", Extensions, "Static/Application/extensions", "Disk"),

		Row("Sky", Asar, "Static/Application/node_modules.asar", "Disk"),

		Row("Sky", Worker, "Worker.js", "Disk"),

		Row("Sky", WorkerDir, "Worker", "Disk"),

		Row("Sky", WorkerTelemetry, "Telemetry", "Disk"),

		Row(
			"Sky",

			Cocoon,

			"Cocoon/Target/Bootstrap/Implementation/Cocoon",

			"Disk",
		),

		Row("Sky", Vine, "MountainRoute/Proto/Vine.proto", "Disk"),
	]
}

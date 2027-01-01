//! # LibraryStore::Interface::Host: the dispersion contract of one host adapter
//!
//! ## Contract
//!
//! - `Host` rows `{ ID, Root, FrontendDist }` MUST record one row per host
//!   adapter (`Tauri`, `Tauri-Embed`, `Tauri-Server`, `Node`, `Sky`); `Root` is
//!   product-relative, `FrontendDist` is the embedded frontend directory for
//!   the Tauri asset map (`Target/frontend`, the Mountain build's private copy
//!   of the Astro output + Rest tree), a URL when the window loads an external
//!   server (`Tauri-Server`), and empty when the host has no frontend of its
//!   own (`Node`, `Sky`).
//! - A host without an id or root MUST be refused at write.
//! - Host rows MUST be the facts the assembler reads and checks gate; no
//!   hand-copied map in an Element.
//!
//! ## Limits
//!
//! - Declaration only; the dispersion assembler owns consumption.
//! - `Host` declares host adapters; entries are separate rows.

#[path = "Host/Declaration.rs"]
pub mod Declaration;

#[path = "Host/Dispersion.rs"]
pub mod Dispersion;

Family! {

	Host,

	Schema: "Land.Knowledge.Host/dev",

	Table: Tabular::Storage::Table::Host::Adapter::Host::Const,

	Title: "Hosts",

	Projection: "hosts",

	Field {
		ID: String,

		Root: String,

		FrontendDist: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Root.is_empty() {
			return Err(String::from("a host needs an id and a root"));
		}

		Ok(())
	},

	Message: "every host names its id, root and frontendDist",
}

/// The host adapters the tree disperses for.
fn Defaults_Decl() -> Vec<Type> {
	vec![
		Type {
			ID: String::from("Tauri"),

			Root: String::from("Contents/Resources"),

			// A directory, not a URL: the window loads the localhost plugin's
			// dynamic URL (`WindowBuild`), and `tauri-plugin-localhost` serves
			// only `asset_resolver().get()` - the embedded asset map built
			// from this `frontendDist`. A URL here leaves the asset map empty
			// (`asset not found: index.html`). `Materialize_Static_Application`
			// assembles `Target/frontend` (a private copy of `../Sky/Target`
			// plus the Rest/Worker trees) so the embedded walker carries
			// `index.html`, `_astro` and `Static/Application/*` and a
			// concurrent Sky rebuild cannot wipe them mid-compile; the Disk
			// resources remain for `vscode-file://`, Cocoon and Worker.
			FrontendDist: String::from("Target/frontend"),
		},
		Type {
			ID: String::from("Tauri-Embed"),

			Root: String::from("Contents/Resources"),

			FrontendDist: String::from("Target/frontend"),
		},
		Type {
			ID: String::from("Node"),

			Root: String::from("Element/Rest/Target/Microsoft/VSCode"),

			FrontendDist: String::new(),
		},
		// Tauri-Server: the `Server` route (`Workbench=Server`,
		// `ExtensionHost=ServerNode`) and the `Remote` route
		// (`Workbench=RemoteWeb`, whose window loads the local server URL when
		// `LandRemoteURL` is unset). Tauri owns the window, the vanilla
		// Node server owns the workbench and the extension host, so the
		// bundle carries the server tree beside the binary instead of the
		// static workbench. `FrontendDist` is a URL: the window loads the
		// server URL (`ServerManagement`), so nothing is embedded in the
		// binary and the shell stays small.
		Type {
			ID: String::from("Tauri-Server"),

			Root: String::from("Contents/Resources"),

			FrontendDist: String::from("http://127.0.0.1:8129/"),
		},
		Type {
			ID: String::from("Sky"),

			Root: String::from("/Static/Application"),

			FrontendDist: String::new(),
		},
	]
}

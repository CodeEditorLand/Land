//! # Store::Host: the dispersion contract of one host adapter
//!
//! ## Contract
//!
//! - `Host` rows `{ ID, Root, FrontendDist }` MUST record one row per host
//!   adapter (`Tauri`, `Tauri-Embed`, `Tauri-Server`, `Node`, `Sky`); `Root` is
//!   product-relative, `FrontendDist` empty when served from disk.
//! - A host without an id or root MUST be refused at write.
//! - Host rows MUST be the facts the assembler reads and checks gate; no
//!   hand-copied map in an Element.
//!
//! ## Limits
//!
//! - Declaration only; the dispersion assembler owns consumption.
//! - `Host` declares host adapters; entries are separate rows.

pub mod Contract;

pub mod Entry;

pub mod Override;

pub mod Provider;

pub mod Substitution;

pub mod Template;

Family! {

	Host,

	Schema: "Land.Knowledge.Host/dev",

	Table: Host,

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
			ID:String::from("Tauri"),

			Root:String::from("Contents/Resources"),

			// A URL, not a directory: the window loads the localhost plugin's
			// URL (`WindowBuild`), so nothing is embedded in the binary. A
			// directory here made `tauri-codegen` embed the whole Sky target
			// while `bundle.resources` copied the same tree to disk.
			FrontendDist:String::from("http://localhost:8129/"),
		},
		Type {
			ID:String::from("Tauri-Embed"),

			Root:String::from("Contents/Resources"),

			FrontendDist:String::from("../Sky/Target"),
		},
		Type {
			ID:String::from("Node"),

			Root:String::from("Element/Rest/Target/Microsoft/VSCode"),

			FrontendDist:String::new(),
		},
		// Tauri-Server: the `Server` route (`Workbench=Server`,
		// `ExtensionHost=ServerNode`). Tauri owns the window, the vanilla
		// Node server owns the workbench and the extension host, so the
		// bundle carries the server tree beside the binary instead of the
		// static workbench. `FrontendDist` is a URL: the window loads the
		// server URL (`ServerManagement`), so nothing is embedded in the
		// binary and the shell stays small.
		Type {
			ID:String::from("Tauri-Server"),

			Root:String::from("Contents/Resources"),

			FrontendDist:String::from("http://127.0.0.1:8129/"),
		},
		Type {
			ID:String::from("Sky"),

			Root:String::from("/Static/Application"),

			FrontendDist:String::new(),
		},
	]
}

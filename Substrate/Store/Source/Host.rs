//! # Store::Host: the dispersion contract of one host adapter
//!
//! ## Contract
//!
//! - `Host` rows `{ Id, Root, FrontendDist }` MUST record one row per host
//!   adapter (`Tauri`, `Tauri-Embed`, `Node`, `Sky`); `Root` is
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
		Id: String,

		Root: String,

		FrontendDist: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Root.is_empty() {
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
			Id:String::from("Tauri"),

			Root:String::from("Contents/Resources"),

			FrontendDist:String::new(),
		},

		Type {
			Id:String::from("Tauri-Embed"),

			Root:String::from("Contents/Resources"),

			FrontendDist:String::from("../Sky/Target"),
		},

		Type {
			Id:String::from("Node"),

			Root:String::from("Element/Rest/Target/Microsoft/VSCode"),

			FrontendDist:String::new(),
		},

		Type {
			Id:String::from("Sky"),

			Root:String::from("/Static/Application"),

			FrontendDist:String::new(),
		},
	]
}

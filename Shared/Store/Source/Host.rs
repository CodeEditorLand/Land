//! # Store::Host: the dispersion contract of one host adapter
//!
//! ## What this is
//!
//! `Host` rows: `{ Id, Root, FrontendDist }` - one row per host adapter a
//! dispersion packs for (`Tauri`, `Tauri-Embed`, `Node`, `Sky`). `Root` is the
//! product-relative destination root; `FrontendDist` is the Tauri frontend
//! directory (empty when the host serves from disk).
//!
//! ## Why it exists
//!
//! The dispersion layout lived in hand-copied maps in several Elements
//! (Mountain `Build/Tauri.rs`, Maintain `TauriConfigOverride`, Rest
//! `Artifact/Server/Candidate`, Sky `astro.config.ts`). As rows, the host and
//! its entries are facts the assembler reads and the checks gate.
//!
//! ## What it refuses
//!
//! - A host without an id or a root: refused at write.
//!
//! Schema index: `Host` declares the host adapters of the dispersion.

Family! {

	Host,

	Schema: "Land.Knowledge.Host/dev",

	Table: Host,

	Title: "Hosts",

	Projection: "hosts",

	Fields {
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

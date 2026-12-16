//! # Store::ExtensionPoint: declared extension points
//!
//! ## What this is
//!
//! `ExtensionPoint` rows: `{ Id, Owner, Module, Line }` - one row per
//! extension point a module registers, naming the owner and the declaration
//! site as evidence.
//!
//! Declared through `Family!` (`Projection: "extensionpoints"`, `Keys: Summary`).
//!
//! ## What it refuses
//!
//! - An extension point without an id or owner.

crate::Family! {
	ExtensionPoint,
	Schema: "Land.Knowledge.ExtensionPoint/dev",
	Table: ExtensionPoint,
	Title: "ExtensionPoints",
	Projection: "extensionpoints",
	Keys: Summary,
	Fields {
		Id: String,
		Owner: String,
		Module: String,
		Line: Option<u32>,
	},
	Key: |Each: &Type| Each.Id.clone(),
	Defaults: Vec::new(),
	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Owner.is_empty() {
			return Err(String::from("an extension point needs an id and an owner"));
		}

		Ok(())
	},
	Message: "every extension point names its id, owner, module and line",
}

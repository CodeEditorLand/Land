//! # Store::Selection: the active composition and destination
//!
//! ## What this is
//!
//! `Selection` rows: `{ Id: "Active", Composition, Destination }` - the
//! authored choice of which composition (and destination) the build is for.
//! Switching composition is a record change, not an environment override.
//!
//! Declared through `Family!` (with `Projection: "selections"` so the write
//! also records `Metadata/selections`); `Active` reads the one active row.
//!
//! ## Why it exists
//!
//! The rails are reduced against the selected composition. Keeping the
//! selection as a row means the same single source drives rails, cfg flags,
//! routes and the manifest, and the selection is visible to the REPL, the
//! emulator and the build alike.
//!
//! ## What it refuses
//!
//! - A selection without a composition: refused at write.
//! - Reading when no selection exists: an explicit error naming the absent row.

crate::Family! {

	Selection,

	Schema: "Land.Knowledge.Selection/dev",

	Table: Selection,

	Title: "Selections",

	Projection: "selections",

	Fields {
		Id: String,

		Composition: String,

		Destination: String,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Composition.is_empty() {
			return Err(String::from(
				"a selection needs an id and a composition",
			));
		}

		Ok(())
	},

	Message: "every selection has an id and a composition",
}

/// The authored default selection.
fn Defaults_Decl() -> Vec<Type> {
	vec![Type {
		Id:String::from("Active"),

		Composition:String::from("Desktop+Sky"),

		Destination:String::from("Desktop"),
	}]
}

/// The active selection, or an explicit error naming the absent row.
pub fn Active(Store:&std::path::Path) -> Result<Type, String> {
	let Rows = Read(Store)?;

	Rows.into_iter().find(|Each| Each.Id == "Active").ok_or_else(|| {
		String::from(
			"no `Active` selection row: run `store select <store> \
			 <composition>`",
		)
	})
}

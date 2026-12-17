//! # Store::Desired: the constraints a composition must satisfy
//!
//! ## What this is
//!
//! `Desired` rows: `{ Id, Host, Required, Forbidden }` - the declared
//! constraints a build asks of its composition. `Host` names the destination,
//! `Required` names the capability ids the composition must provide and
//! `Forbidden` names the ids it must not provide.
//!
//! Declared through `Family!` (with `Projection: "desired"` so the write also
//! records `Metadata/desired`). `Defaults` holds the one `Active` row for the
//! desktop build.
//!
//! ## Why it exists
//!
//! `Selection::Derive` needs declared ground to solve against. Without a
//! constraint record, the active selection is an authored answer that can drift
//! from the composition and capability tables. As a row, the constraints are
//! visible to the reducer, the checks and the projections, and changing what a
//! build requires is a record change rather than an environment override.
//!
//! ## What it refuses
//!
//! - A desired record without an id or a host: refused at write.
//! - A capability id present in both `Required` and `Forbidden`: refused at
//!   write, because no composition can both provide and omit it.

Family! {

	Desired,

	Schema: "Land.Knowledge.Desired/dev",

	Table: Desired,

	Title: "Desired",

	Projection: "desired",

	Fields {
		Id: String,

		Host: String,

		Required: Vec<String>,

		Forbidden: Vec<String>,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Host.is_empty() {
			return Err(String::from(
				"a desired record needs an id and a host",
			));
		}

		for Id in &Each.Required {
			if Each.Forbidden.iter().any(|Each| Each == Id) {
				return Err(format!(
					"desired `{}` requires and forbids `{Id}`",
					Each.Id
				));
			}
		}

		Ok(())
	},

	Message: "every desired record has an id and host; no id is both required and forbidden",
}

/// The authored default constraints for the active desktop build.
fn Defaults_Decl() -> Vec<Type> {
	vec![Type {
		Id:String::from("Active"),

		Host:String::from("Desktop"),

		Required:vec![
			String::from("CommandRelay"),
			String::from("Window"),
			String::from("DocumentService"),
		],

		Forbidden:Vec::new(),
	}]
}

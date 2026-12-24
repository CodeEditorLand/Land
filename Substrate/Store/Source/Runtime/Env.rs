//! # LibraryStore::Runtime::Env: the keys the `.env.Land*` profiles declare, and who reads them
//!
//! ## Contract
//!
//! - `Env` rows `{ Key, Profiles, Value, Reader, Verdict }` MUST record one key
//!   per `.env.Land*` file, profiles, primary value, first reader and verdict
//!   (`Read`/`Orphan`).
//! - Rows MUST be declared through `Family!` (`Key_Mode: Summary`);
//!   `Derive(Root)` MUST read profile files and walk source once for readers; a
//!   key without name or declaring profile MUST be refused.
//!
//! ## Limits
//!
//! - Authored `.env.Land*` stays the input; the store answers who reads each
//!   key.
//! - No hand-written env list.

Family! {

	Env,

	Schema: "Land.Knowledge.Env/dev",

	Table: Tabular::Storage::Table::Foundation::Runtime::Env::Const,

	Title: "Env",

	Projection: "env",

	Key_Mode: Summary,

	Field {
		Key: String,

		Profiles: Vec<String>,

		Value: String,

		Reader: String,

		Verdict: String,
	},

	Key: |Each: &Type| Each.Key.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Key.is_empty() || Each.Profiles.is_empty() {
			return Err(String::from(
				"an env key needs a name and at least one profile",
			));
		}

		S!(Guard(
			["Read", "Orphan"].contains(&Each.Verdict.as_str()),

			format!(
				"env key `{}`: verdict `{}` is not Read or Orphan",

				Each.Key, Each.Verdict
			)
		));

		Ok(())
	},

	Message: "every env key names a key, its profiles, a reader and a verdict",
}

pub mod Walk;

pub mod Derive;

pub mod Sources;

pub mod Land_Key;

pub mod Scan;

pub mod Read_Keys;

pub mod Undeclared;


//! # LibraryStore::Flow::Reducer: the registered reducers and what they read and write
//!
//! ## Contract
//!
//! - `Reducer` rows `{ ID, Element, Kind: Derive | Reduce, Reads, Writes }`
//!   MUST be the reducer registry; implementation stays in the owning Element.
//! - A reducer without an id or element MUST be refused at write.
//!
//! ## Limits
//!
//! - `Derive` reads source and writes records; `Reduce` reads records and
//!   writes state.
//! - Console, dispatcher and gates list reducers from the store, never
//!   hard-coded.

#[path = "Reducer/Run.rs"]
pub mod Run;

Family! {

	Reducer,

	Schema: "Land.Knowledge.Reducer/dev",

	Table: Tabular::Storage::Table::Contract::Capability::Reducer::Const,

	Title: "Reducers",

	Projection: "reducers",

	Field {
		ID: String,

		Element: String,

		/// `Derive` | `Reduce`.
		Kind: String,

		/// `` | `Init` | `Connected` | `Disconnected` | `Upgrade`.
		#[serde(default)]
		Lifecycle: String,

		Reads: Vec<String>,

		Writes: Vec<String>,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Element.is_empty() {
			return Err(String::from(
				"a reducer needs an id and an element",
			));
		}

		if !matches!(
			Each.Lifecycle.as_str(),

			"" | "Init" | "Connected" | "Disconnected" | "Upgrade"
		) {
			return Err(format!(
				"a reducer lifecycle is empty, Init, Connected, Disconnected or Upgrade (got `{}`)",

				Each.Lifecycle
			));
		}

		Ok(())
	},

	Message: "every reducer names its id, element, kind, lifecycle, reads and writes",
}

thread_local! {
	static Running:std::cell::RefCell<Vec<String>> = const {
		std::cell::RefCell::new(Vec::new())
	};
}

#[path = "Reducer/Defaults_Decl.rs"]
pub mod Defaults_Decl;

#[path = "Reducer/With_Lifecycle.rs"]
pub mod With_Lifecycle;

#[path = "Reducer/Run_In_Context.rs"]
pub mod Run_In_Context;

#[path = "Reducer/Run_Lifecycle.rs"]
pub mod Run_Lifecycle;

#[path = "Reducer/Run_Lifecycle_With.rs"]
pub mod Run_Lifecycle_With;

#[path = "Reducer/Active.rs"]
pub mod Active;

#[path = "Reducer/External.rs"]
pub mod External;

#[path = "Reducer/Registered.rs"]
pub mod Registered;

#[path = "Reducer/Register.rs"]
pub mod Register;

#[path = "Reducer/External_For.rs"]
pub mod External_For;

/// Dispatch one reducer by id: the single entry point for the Console and any
/// caller. A reducer the table knows but this build does not implement is
/// refused by name, naming its Element and Kind; an id the table does not know
/// is refused too.
pub fn Run(Store: &Path, ID: &str) -> Result<String, String> {
	Run::Fn(Store, ID)
}

use std::{path::Path, sync::OnceLock};

//! # LibraryStore::Flow::Connection: declared edges between reducers
//!
//! ## Contract
//!
//! - `Connection` rows `{ ID, From, To, Kind, Order }` MUST record one
//!   reducer-to-reducer edge; `Kind` is `Compose`, `After`, `Before` or
//!   `Order`; `Edges(Store, From)` MUST return outgoing edges ordered by
//!   `Order` then `ID`.
//! - A connection without id, source or target, an unknown kind, or a self-edge
//!   (`From == To`) MUST be refused at write.
//!
//! ## Limits
//!
//! - `Hook` is table -> reducer, `Schedule` time -> reducer, `Connection`
//!   reducer -> reducer.
//! - Written by `Connection::Write` or `Connection::Derive`, read by `Cascade`,
//!   checks and Console.

Family! {

	Connection,

	Schema: "Land.Knowledge.Connection/dev",

	Table: Tabular::Storage::Table::Model::Boundary::Connection::Const,

	Title: "Connections",

	Projection: "connections",

	Key_Mode: Summary,

	Field {
		/// The edge id (`From->To/Kind`).
		ID: String,

		/// The reducer that runs first (the caller for `Compose`).
		From: String,

		/// The reducer that runs next (the callee for `Compose`).
		To: String,

		/// `Compose` | `After` | `Before`.
		Kind: String,

		/// The order among edges of the same `From` and `Kind`.
		Order: u32,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.From.is_empty() || Each.To.is_empty() {
			return Err(String::from(
				"a connection needs an id, a source reducer and a target reducer",
			));
		}

		if Each.From == Each.To {
			return Err(format!(
				"connection `{}` points a reducer at itself",

				Each.ID
			));
		}

		if !matches!(
			Each.Kind.as_str(),

			"Compose" | "After" | "Before" | "Order"
		) {
			return Err(format!(
				"a connection kind is Compose, After, Before or Order (got `{}`)",

				Each.Kind
			));
		}

		Ok(())
	},

	Message: "every connection names its id, source, target, kind and order",
}

#[path = "Connection/Defaults_Decl.rs"]
pub mod Defaults_Decl;

#[path = "Connection/Edges.rs"]
pub mod Edges;

#[path = "Connection/Of_Kind.rs"]
pub mod Of_Kind;

#[path = "Connection/Follow.rs"]
pub mod Follow;

#[path = "Connection/Derive.rs"]
pub mod Derive;


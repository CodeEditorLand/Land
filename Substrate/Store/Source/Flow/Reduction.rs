//! # LibraryStore::Flow::Reduction: the reducer event journal
//!
//! ## Contract
//!
//! - `Reduction` rows `{ Reducer, Seq, Output_Digest, Touches }` MUST record
//!   one reducer run whose output digest changed; an idempotent re-run with the
//!   same digest MUST append nothing.
//! - A reduction without a reducer id MUST be refused at write.
//!
//! ## Limits
//!
//! - Subscribers watch `Reduction/<Reducer>` for the act of reducing.
//! - No duplicate digest for the same reducer.

use std::path::Path;

Family! {

	Reduction,

	Schema: "Land.Knowledge.Reduction/dev",

	Table: Tabular::Storage::Table::Structure::Flow::Reduction::Const,

	Title: "Reductions",

	Projection: "reductions",

	Visibility: Internal,

	Append: true,

	Field {
		Reducer: String,

		Seq: u64,

		Output_Digest: String,

		Touches: Vec<String>,
	},

	Key: |Each: &Type| format!("{}#{}", Each.Reducer, Each.Seq),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Reducer.is_empty() {
			return Err(String::from("a reduction needs a reducer id"));
		}

		Ok(())
	},

	Message: "every reduction names its reducer, sequence, output digest and touches",
}

#[path = "Reduction/Latest.rs"]
pub mod Latest;

#[path = "Reduction/Append.rs"]
pub mod Append;


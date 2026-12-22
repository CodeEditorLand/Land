//! # LibraryStore::Reduction: the reducer event journal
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

	Table: Reduction,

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

/// The latest sequence number for one reducer (0 when it has no reduction).
pub fn Latest(Store:&Path, Reducer:&str) -> Result<u64, String> {

	let Row = S!(Read(Store) |> Default);

	Ok(S!(Or(
		Row.iter()
			.filter(|Each| Each.Reducer == Reducer)
			.map(|Each| Each.Seq)
			.max(),

		0
	)))
}

/// Append a reduction if its output digest changed; returns the new sequence
/// number.
pub fn Append(
	Store:&Path,

	Reducer:&str,

	Output_Digest:&str,

	Touches:&[String],
) -> Result<Option<u64>, String> {

	if Reducer.is_empty() {
		return Err(String::from("a reduction needs a reducer id"));
	}

	let Existing = S!(Read(Store) |> Default);

	let Last = Existing
		.iter()
		.filter(|Each| Each.Reducer == Reducer)
		.max_by_key(|Each| Each.Seq);

	if let Some(Before) = Last {
		if Before.Output_Digest == Output_Digest {
			return Ok(None);
		}
	}

	let Seq = S!(Or_Map(Last, |Each| Each.Seq + 1, 1));

	let One = Type {
		Output_Digest:Output_Digest.to_string(),

		Reducer:Reducer.to_string(),

		Seq,

		Touches:Touches.to_vec(),
	};

	Write(Store, &[One])?;

	Ok(Some(Seq))
}

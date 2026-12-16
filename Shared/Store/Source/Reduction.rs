//! # Store::Reduction: the reducer event journal
//!
//! ## What this is
//!
//! `Reduction` rows: `{ Reducer, Seq, Output_Digest, Touches }` - one row per
//! reducer run whose output digest changed. An idempotent re-run (same digest)
//! appends nothing.
//!
//! ## Why it exists
//!
//! Subscribing to the *act* of reducing (not only to rail state) needs an
//! event. The reduction row is that event: reducers append it, subscribers
//! (checks, projections, further reducers) watch `Reduction/<Reducer>`.
//!
//! ## What it refuses
//!
//! - A reduction without a reducer id: refused at write.
//! - A duplicate digest for the same reducer: skipped, not appended.


use FactoryMacro::T;
use std::path::Path;

Family! {

	Reduction,

	Schema: "Land.Knowledge.Reduction/dev",

	Table: Reduction,

	Title: "Reductions",

	Projection: "reductions",

	Append: true,

	Fields {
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
	let Rows = Read(Store).unwrap_or_default();

	Ok(T!(Or(
		Rows.iter()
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

	let Existing = Read(Store).unwrap_or_default();

	let Last = Existing
		.iter()
		.filter(|Each| Each.Reducer == Reducer)
		.max_by_key(|Each| Each.Seq);

	if let Some(Before) = Last {
		if Before.Output_Digest == Output_Digest {
			return Ok(None);
		}
	}

	let Seq = T!(Or_Map(Last, |Each| Each.Seq + 1, 1));

	let One = Type {
		Reducer:Reducer.to_string(),

		Seq,

		Output_Digest:Output_Digest.to_string(),

		Touches:Touches.to_vec(),
	};

	Write(Store, &[One])?;

	Ok(Some(Seq))
}

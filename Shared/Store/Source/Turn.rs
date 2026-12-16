//! # Store::Turn: one recorded REPL turn
//!
//! ## What this is
//!
//! `Turn` rows: `{ Session, Seq, Side, Form, Args, Input_Digest, Output_Digest,
//! Output, Wrote, Verdict }` - one prompt answered by a REPL. `Side: Model |
//! Live` separates a replayable model turn from a live-process observation;
//! the digests make a replay comparable.
//!
//! Declared through `Family!` (`Projection: "turns"`).

crate::Family! {
	Turn,
	Schema: "Land.Knowledge.Turn/dev",
	Table: Turn,
	Title: "Turns",
	Projection: "turns",
	Fields {
		Session: String,
		Seq: u64,
		Side: String,
		Form: String,
		Args: Vec<String>,
		Input_Digest: String,
		Output_Digest: String,
		Output: String,
		Wrote: Vec<String>,
		Verdict: String,
	},
	Key: |Each: &Type| format!("{}#{}", Each.Session, Each.Seq),
	Defaults: Vec::new(),
	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Session.is_empty()
			|| Each.Form.is_empty()
			|| Each.Input_Digest.is_empty()
			|| Each.Output_Digest.is_empty()
		{
			return Err(String::from(
				"a turn needs a session, form, input digest and output digest",
			));
		}

		if !["Model", "Live"].contains(&Each.Side.as_str()) {
			return Err(format!(
				"turn `{}#{}` has unknown side `{}`",
				Each.Session, Each.Seq, Each.Side
			));
		}

		Ok(())
	},
	Message: "every turn names its session, sequence, side, form, digests and verdict",
}

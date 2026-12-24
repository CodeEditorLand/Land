//! # LibraryStore::Knowledge::Turn: one recorded Console turn
//!
//! ## Contract
//!
//! - `Turn` rows `{ Session, Seq, Side, Form, Args, Input_Digest,
//!   Output_Digest, Output, Wrote, Verdict }` MUST record one prompt answered
//!   by a Console.
//! - `Side: Model | Live` MUST separate a replayable model turn from a
//!   live-process observation; digests MUST make replay comparable.
//! - Rows MUST be declared through `Family!` (`Projection: "turns"`); a row not
//!   matching declared fields MUST be refused at write.
//!
//! ## Limits
//!
//! - Declaration only; `Family!` derives the typed read/write surface.
//! - No caller re-declares the row shape, table or projection.

Family! {

	Turn,

	Schema: "Land.Knowledge.Turn/dev",

	Table: Tabular::Storage::Table::Contract::Fact::Turn::Const,

	Title: "Turns",

	Projection: "turns",

	Key_Mode: None,

	Append: true,

	Field {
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

		S!(Guard(
			["Model", "Live"].contains(&Each.Side.as_str()),

			format!(
				"turn `{}#{}` has unknown side `{}`",

				Each.Session, Each.Seq, Each.Side
			)
		));

		Ok(())
	},

	Message: "every turn names its session, sequence, side, form, digests and verdict",
}

#[path = "Turn/Next_Seq.rs"]
pub mod Next_Seq;

#[path = "Turn/Record.rs"]
pub mod Record;

#[path = "Turn/Export.rs"]
pub mod Export;


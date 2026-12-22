//! # LibraryStore::Turn: one recorded Console turn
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

	Table: Turn,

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

/// The next sequence number for one session.
pub fn Next_Seq(Store:&std::path::Path, Session:&str) -> Result<u64, String> {

	let Row = S!(Read(Store) |> Default);

	Ok(Row
		.iter()
		.filter(|Each| Each.Session == Session)
		.map(|Each| Each.Seq)
		.max()
		.unwrap_or(0)
		+ 1)
}

/// Append one turn to the journal; returns the row written.
pub fn Record(
	Store:&std::path::Path,

	Session:&str,

	Side:&str,

	Form:&str,

	Args:&[String],

	Input_Digest:&str,

	Output_Digest:&str,

	Wrote:&[String],

	Verdict:&str,
) -> Result<Type, String> {

	let Seq = Next_Seq(Store, Session)?;

	let One = Type {
		Args:Args.to_vec(),

		Form:Form.to_string(),

		Input_Digest:Input_Digest.to_string(),

		Output:String::new(),

		Output_Digest:Output_Digest.to_string(),

		Seq,

		Session:Session.to_string(),

		Side:Side.to_string(),

		Verdict:Verdict.to_string(),

		Wrote:Wrote.to_vec(),
	};

	Write(Store, &[One.clone()])?;

	Ok(One)
}

/// Render one session's turns as JSONL lines: the redacted corpus export
/// (records carry no personal paths).
pub fn Export(Store:&std::path::Path, Session:&str) -> Result<String, String> {

	let mut Out = Hosted::Text::Builder::New();

	for Each in Read(Store)?.into_iter().filter(|Each| Each.Session == Session)

	{
		let Line = S!(Try(serde_json::to_string(&Each)))?;

		Out.Line(&Line);
	}

	Ok(Out.Finish())
}

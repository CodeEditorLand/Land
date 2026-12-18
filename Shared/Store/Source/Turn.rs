//! # Store::Turn: one recorded Console turn
//!
//! ## What this is
//!
//! `Turn` rows: `{ Session, Seq, Side, Form, Args, Input_Digest, Output_Digest,
//! Output, Wrote, Verdict }` - one prompt answered by a Console. `Side: Model |
//! Live` separates a replayable model turn from a live-process observation;
//! the digests make a replay comparable.
//!
//! Declared through `Family!` (`Projection: "turns"`).
//!
//! ## Why it exists
//!
//! The row shape, table and projection are declared once here; `Family!`
//! derives the typed read/write surface so no caller re-declares them.
//!
//! ## What it refuses
//!
//! - A row that does not match the declared fields: refused at write by the
//!   generated `Family!` surface.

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
	let Rows = S!(Read(Store) |> Default);

	Ok(Rows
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
		Session:Session.to_string(),

		Seq,

		Side:Side.to_string(),

		Form:Form.to_string(),

		Args:Args.to_vec(),

		Input_Digest:Input_Digest.to_string(),

		Output_Digest:Output_Digest.to_string(),

		Output:String::new(),

		Wrote:Wrote.to_vec(),

		Verdict:Verdict.to_string(),
	};

	Write(Store, &[One.clone()])?;

	Ok(One)
}

/// Render one session's turns as JSONL lines: the redacted corpus export
/// (records carry no personal paths).
pub fn Export(Store:&std::path::Path, Session:&str) -> Result<String, String> {
	let mut Out = String::new();

	for Each in Read(Store)?.into_iter().filter(|Each| Each.Session == Session)
	{
		let Line = S!(Try(serde_json::to_string(&Each)))?;

		Out.push_str(&Line);

		Out.push('\n');
	}

	Ok(Out)
}

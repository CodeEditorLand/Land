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

/// The next sequence number for one session.
pub fn Next_Seq(Store:&std::path::Path, Session:&str) -> Result<u64, String> {
	let Rows = Read(Store).unwrap_or_default();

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

	let mut Rows = Read(Store).unwrap_or_default();

	Rows.push(One.clone());

	Write(Store, &Rows)?;

	Ok(One)
}

/// Render one session's turns as JSONL lines: the redacted corpus export
/// (records carry no personal paths and no agent names).
pub fn Export(Store:&std::path::Path, Session:&str) -> Result<String, String> {
	let mut Out = String::new();

	for Each in Read(Store)?
		.into_iter()
		.filter(|Each| Each.Session == Session)
	{
		let Line =
			serde_json::to_string(&Each).map_err(|Each| format!("{Each}"))?;

		Out.push_str(&Line);

		Out.push('\n');
	}

	Ok(Out)
}

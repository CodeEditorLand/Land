//! # LibraryStore::Knowledge::Turn::Record: append one turn to the journal; returns the row written

/// Append one turn to the journal; returns the row written.
pub fn Fn(
	Store: &std::path::Path,

	Session: &str,

	Side: &str,

	Form: &str,

	Args: &[String],

	Input_Digest: &str,

	Output_Digest: &str,

	Wrote: &[String],

	Verdict: &str,
) -> Result<Type, String> {
	let Seq = Next_Seq::Fn(Store, Session)?;

	let One = Type {
		Args: Args.to_vec(),

		Form: Form.to_string(),

		Input_Digest: Input_Digest.to_string(),

		Output: String::new(),

		Output_Digest: Output_Digest.to_string(),

		Seq,

		Session: Session.to_string(),

		Side: Side.to_string(),

		Verdict: Verdict.to_string(),

		Wrote: Wrote.to_vec(),
	};

	Write(Store, &[One.clone()])?;

	Ok(One)
}

use super::*;

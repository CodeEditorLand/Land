//! # LibraryStore::Knowledge::Candidate::Propose: append a `Proposed` candidate (review's write path): id, subject, kind, why, evidence and gate; the status starts at `Proposed`

/// Append a `Proposed` candidate (review's write path): id, subject, kind,
/// why, evidence and gate; the status starts at `Proposed`.
pub fn Fn(
	Store: &std::path::Path,

	ID: &str,

	Subject: &str,

	Kind: &str,

	Why: &str,

	Evidence: &[String],

	Gate: &str,
) -> Result<Type, String> {
	let One = Type {
		Evidence: Evidence.to_vec(),

		Gate: Gate.to_string(),

		ID: ID.to_string(),

		Input: String::new(),

		Kind: Kind.to_string(),

		Output: String::new(),

		Phase: String::from("review"),

		Score: 0,

		Status: String::from("Proposed"),

		Subject: Subject.to_string(),

		Tool: String::new(),

		Why: Why.to_string(),
	};

	let mut Row = S!(Read(Store) |> Default);

	if Row.iter().any(|Each| Each.ID == One.ID) {
		return Err(format!("candidate `{ID}` already exists"));
	}

	Row.push(One.clone());

	Write(Store, &Row)?;

	Ok(One)
}

use super::*;

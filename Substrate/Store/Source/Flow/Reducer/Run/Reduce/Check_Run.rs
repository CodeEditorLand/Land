//! # LibraryStore::Flow::Reducer::Run::Reduce::Check_Run: run the checks and record the diagnostic digest
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: runs `Check::Run::Fn`, digests
//!   the sorted, deduplicated `Check@Subject` pairs, appends a `Reduction` row
//!   and returns the full diagnostic listing.
//!
//! ## Limits
//!
//! - The digest is sorted so a hash-ordered finding set settles the cascade.

/// Run the checks and record the diagnostic digest.
pub fn Fn(Store:&Path) -> Result<String, String> {

	let Diagnostics = crate::Build::Check::Run::Fn(Store)?;

	let mut Diagnostic_Parts:Vec<String> = S!(Mapped(Diagnostics, |Each| {
		format!("{}@{}", Each.Check, Each.Subject)
	}));

	// The digest must be order-independent: a check that builds
	// its findings from a hash-keyed collection can return the same
	// set in a different order on each call, and an unsorted digest
	// then looks like a new reduction every pass so the cascade
	// never settles.
	Diagnostic_Parts.sort();

	Diagnostic_Parts.dedup();

	let Digest = Projective::File::Digest_Of::Fn(&Diagnostic_Parts.join(";"));

	let Seq =
		crate::Flow::Reduction::Append::Fn(Store, "Check::Run", &Digest, &[])?;

	let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

	Out.Text(&format!(
		"reduce Check::Run -> {} diagnostic(s), reduction {:?}",

		Diagnostics.len(),

		Seq
	));

	for Each in &Diagnostics {
		Out.Text(&format!(
			"\n{}[{}]: {} at {}",

			Each.Severity.to_lowercase(),

			Each.Check,

			Each.Message,

			Each.Subject
		));
	}

	Ok(Out.Finish())
}

use std::path::Path;

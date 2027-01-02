//! # Hosted::Derivation::Drift::Certificate::Certificate_Verification_Identity: semantic identity of one certificate verification

/// Semantic identity of one certificate verification: committed certificate
/// content, the fresh certificate's canonical emitted bytes, the current
/// input/output section roots through
/// `Hosted::Certificate::Current_Section_Root::Fn` and the authority/policy
/// vocabulary. `None` when the committed certificate cannot be read/parsed or
/// the fresh certificate cannot be emitted, so those failures always run
/// uncached.
pub fn Fn<F>(
	Root: &Path,

	Relative: &str,

	Fresh: &Certificate,

	Generator: &Generator,

	Resolve: &F,
) -> Option<String>
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync, {
	let At = Root.join(Relative);

	// Cross-run content digest through the persistent stamp-validated
	// file-digest owner rooted at the shared scan-cache family directory.
	let (Content, _) = Persistent_File_Digest(Root, &At)?;

	// Cross-run parsed certificate through the shared persistent scan cache:
	// an unchanged certificate stamp returns the parsed rows without reading
	// or parsing the JSON again.
	let Parsed = crate::Scan::File::Parsed::<
		Option<crate::Derivation::Certificate>,
	>("provenance.certificate", &At, |Text| {
		crate::Certificate::Parse(Text).ok()
	})
	.ok()?;

	let Committed = Parsed.as_ref().clone()?;

	let Fresh_Text = crate::Provenance::Emit::JSON(Fresh).ok()?;

	let Fresh_Digest = crate::Digest::Bytes::Fn(Fresh_Text.as_bytes());

	let Inputs = crate::Certificate::Current_Section_Root::Fn(
		Root,
		&Committed.Inputs,
		Resolve,
	);

	let Outputs = crate::Certificate::Current_Section_Root::Fn(
		Root,
		&Committed.Outputs,
		Resolve,
	);

	let Parts: Vec<&str> = vec![
		"land.certificate-verification/1",
		crate::Certificate::Schema,
		crate::Derivation::MachineVersion,
		crate::Certificate::Digest_Algorithm,
		Relative,
		Content.as_str(),
		Fresh_Digest.as_str(),
		Inputs.as_str(),
		Outputs.as_str(),
		Generator.Domain.as_str(),
		Generator.ID.as_str(),
		Generator.Version.as_str(),
		Generator.Schema.as_str(),
		Generator.Regen.as_str(),
		Generator.Policy.as_str(),
	];

	Some(crate::Digest::Parts::Fn(&Parts))
}

use std::path::Path;

use crate::{
	Certificate::DigestRow,
	Derivation::Certificate,
	Provenance::Emit::Generator,
};

use super::Persistent_File_Digest::Fn as Persistent_File_Digest;

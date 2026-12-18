//! # Store::Verifier: the artefact gate, shared by the binary and the Console
//!
//! ## What this is
//!
//! One function that checks a built binary against a composition's manifest
//! (`Manifest::Verify`: forbidden tokens absent, included tokens present),
//! writes a `Receipt` (`manifest:verify`, `admitted` or `refused`) and returns
//! the verdict with its report lines.
//!
//! ## Why it exists
//!
//! `store verify` and the Console's `verify` must be the same check; keeping the
//! logic in `Bin.rs` would mean the Console either duplicates it or cannot ask the
//! question.
//!
//! ## What it refuses
//!
//! - An absent manifest or composition: named.
//! - A binary that cannot be read: the `Manifest::Verify` error, returned.

use std::path::Path;

/// Verify one binary against one composition's manifest; returns (clean, text).
pub fn Fn(
	Store:&Path,

	Composition:&str,

	Binary:&Path,
) -> Result<(bool, String), String> {
	let Manifests = crate::Manifest::Read(Store)?;

	let Manifest = S!(Let_Some(
		Manifests.iter().find(|Each| Each.Composition == Composition),
		Manifest,
		{ return Err(format!("manifest `{Composition}` is absent")); }
	));

	let Capabilities = S!(crate::Capability::Read(Store) |> Default);

	let Report = crate::Manifest::Verify(Manifest, &Capabilities, Binary)?;

	let Clean = Report.Clean();

	let Bytes = Report.Binary_Bytes.to_string();

	let Hits = format!("{:?}", Report.Forbidden_Hits);

	let Included = format!("{:?}", Report.Missing_Included);

	let Tokens = format!("{:?}", Report.Missing_Tokens);

	let Digest = crate::Seal::Digest(&[
		&Report.Composition,
		&Bytes,
		&Hits,
		&Included,
		&Tokens,
	]);

	let Receipt = crate::Receipt::Type {
		Element:String::from("Build"),

		Id:format!("manifest:{}", Report.Composition),

		Rule:String::from("manifest:verify"),

		Revision:Report.Composition.clone(),

		Output:Digest,

		Gate:String::from("Manifest::Verify"),

		Verdict:String::from(if Clean { "admitted" } else { "refused" }),
	};

	crate::Receipt::Write_With(
		Store,
		&[Receipt],
		"manifest:verify",
		"receipts",
	)?;

	let mut Out = format!(
		"verify\t{} bytes {} forbidden_hits {} missing_included {} \
		 missing_tokens {} => {}",
		Report.Composition,
		Report.Binary_Bytes,
		Report.Forbidden_Hits.len(),
		Report.Missing_Included.len(),
		Report.Missing_Tokens.len(),
		if Clean { "admitted" } else { "refused" }
	);

	for Each in Report.Forbidden_Hits.iter() {
		Out.push_str(&format!("\n  forbidden present: {Each}"));
	}

	for Each in Report.Missing_Included.iter() {
		Out.push_str(&format!("\n  included missing: {Each}"));
	}

	for Each in Report.Missing_Tokens.iter() {
		Out.push_str(&format!("\n  token missing: {Each}"));
	}

	Ok((Clean, Out))
}

//! # LibraryStore::Build::Verifier: the artefact gate, shared by the binary and the Console
//!
//! ## Contract
//!
//! - `Fn` MUST check a built binary against a composition's manifest (forbidden
//!   tokens absent, included tokens present), write a `Receipt`
//!   (`manifest:verify`, `admitted`/`refused`), and return verdict plus report
//!   lines.
//! - An absent manifest or composition MUST be named; an unreadable binary MUST
//!   return the `Manifest::Verify` error.
//!
//! ## Limits
//!
//! - One check shared by `Store verify` and the Console's `verify`.
//! - No duplicate verification in `Bin.rs`.

/// Verify one binary against one composition's manifest; returns (clean, text).
pub fn Fn(
	Store:&Path,

	Composition:&str,

	Binary:&Path,
) -> Result<(bool, String), String> {

	let Manifests = crate::Build::Manifest::Read(Store)?;

	let Manifest = S!(Let_Some(
		Manifests.iter().find(|Each| Each.Composition == Composition),

		Manifest,

		{
			return Err(format!("manifest `{Composition}` is absent"));
		}
	));

	let Capabilities = S!(crate::Contract::Capability::Read(Store) |> Default);

	let Report =
		crate::Build::Manifest::Verify::Fn(Manifest, &Capabilities, Binary)?;

	let Clean = Report.Clean();

	let Bytes = Report.Binary_Bytes.to_string();

	let Hits = format!("{:?}", Report.Forbidden_Hits);

	let Included = format!("{:?}", Report.Missing_Included);

	let Tokens = format!("{:?}", Report.Missing_Tokens);

	let Digest = Operational::Seal::Digest::Fn(&[
		&Report.Composition,

		&Bytes,

		&Hits,

		&Included,

		&Tokens,
	]);

	crate::Workflow::Receipt::Write_With(
		Store,

		&[crate::Workflow::Receipt::Type {
			Element:String::from("Build"),

			Gate:String::from("Manifest::Verify"),

			ID:format!("manifest:{}", Report.Composition),

			Output:Digest,

			Revision:Report.Composition.clone(),

			Rule:String::from("manifest:verify"),

			Verdict:String::from(if Clean { "admitted" } else { "refused" }),
		}],

		"manifest:verify",

		"receipts",
	)?;

	let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

	Out.Text(&format!(
		"verify	{} bytes {} forbidden_hits {} missing_included {} \
		 missing_tokens {} => {}",
		Report.Composition,

		Report.Binary_Bytes,

		Report.Forbidden_Hits.len(),

		Report.Missing_Included.len(),

		Report.Missing_Tokens.len(),

		if Clean { "admitted" } else { "refused" }
	));

	for Each in Report.Forbidden_Hits.iter() {
		Out.Text(&format!("\n  forbidden present: {Each}"));
	}

	for Each in Report.Missing_Included.iter() {
		Out.Text(&format!("\n  included missing: {Each}"));
	}

	for Each in Report.Missing_Tokens.iter() {
		Out.Text(&format!("\n  token missing: {Each}"));
	}

	Ok((Clean, Out.Finish()))
}

use std::path::Path;

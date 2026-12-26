//! # LibraryStore::Build::Manifest::Verify

/// Measure a built binary against a manifest and the capabilities it declares:
/// forbidden tokens must be absent; included route commands and the tokens of
/// included capabilities must be present. Plain Rust byte scan, no external
/// tool.
pub fn Fn(
	Manifest:&Type,

	Capabilities:&[crate::Contract::Capability::Type],

	Binary:&Path,
) -> Result<Report, String> {

	let Bytes = S!(Context(std::fs::read(Binary), Binary.display()))?;

	let Forbidden_Hits:Vec<String> = Manifest
		.Forbidden
		.iter()
		.filter(|Token| Contains::Fn(&Bytes, Token))
		.cloned()
		.collect();

	let mut Missing_Included:Vec<String> = Vec::new();

	for Item in &Manifest.Included {
		if let Some(Rest) = Item.strip_prefix("route:") {
			if !Contains::Fn(&Bytes, S!(Or(Rest.split('|').next(), ""))) {
				Missing_Included.push(Item.clone());
			}
		}
	}

	let mut Missing_Tokens:Vec<String> = Vec::new();

	for Capability in Capabilities {
		if !Manifest
			.Included
			.iter()
			.any(|Each| *Each == format!("cap:{}", Capability.ID))

		{
			continue;
		}

		for Token in &Capability.Tokens {
			if !Contains::Fn(&Bytes, Token) {
				Missing_Tokens.push(Token.clone());
			}
		}
	}

	Ok(Report {
		Binary_Bytes:Bytes.len() as u64,

		Composition:Manifest.Composition.clone(),

		Forbidden_Hits,

		Missing_Included,

		Missing_Tokens,
	})
}

use super::*;

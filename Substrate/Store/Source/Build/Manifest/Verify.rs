//! # LibraryStore::Build::Manifest::Verify: measure a built binary against a manifest: forbidden tokens must be absent and included route commands and capability tokens must be present

/// Measure a built binary against a manifest and the capabilities it declares:
/// forbidden tokens must be absent; included route commands and the tokens of
/// included capabilities must be present. Plain Rust byte scan streamed in
/// bounded chunks, no external tool.
pub fn Fn(
	Manifest: &Type,

	Capabilities: &[crate::Contract::Capability::Type],

	Binary: &Path,
) -> Result<Report, String> {
	let mut Needles: Vec<&str> = Vec::new();

	for Token in &Manifest.Forbidden {
		Needles.push(Token.as_str());
	}

	let mut Routes: Vec<(String, usize)> = Vec::new();

	for Item in &Manifest.Included {
		if let Some(Rest) = Item.strip_prefix("route:") {
			let Index = Needles.len();

			Needles.push(S!(Or(Rest.split('|').next(), "")));

			Routes.push((Item.clone(), Index));
		}
	}

	let mut Capability_Tokens: Vec<(String, usize)> = Vec::new();

	for Capability in Capabilities {
		if !Manifest
			.Included
			.iter()
			.any(|Each| *Each == format!("cap:{}", Capability.ID))
		{
			continue;
		}

		for Token in &Capability.Tokens {
			let Index = Needles.len();

			Needles.push(Token.as_str());

			Capability_Tokens.push((Token.clone(), Index));
		}
	}

	let (Binary_Bytes, Found) =
		S!(Context(Scan_Token::Fn(Binary, &Needles), Binary.display()))?;

	let Forbidden_Hits: Vec<String> = Manifest
		.Forbidden
		.iter()
		.enumerate()
		.filter(|(Index, _)| Found[*Index])
		.map(|(_, Token)| Token.clone())
		.collect();

	let Missing_Included: Vec<String> = Routes
		.iter()
		.filter(|(_, Index)| !Found[*Index])
		.map(|(Item, _)| Item.clone())
		.collect();

	let Missing_Tokens: Vec<String> = Capability_Tokens
		.iter()
		.filter(|(_, Index)| !Found[*Index])
		.map(|(Token, _)| Token.clone())
		.collect();

	Ok(Report {
		Binary_Bytes,

		Composition: Manifest.Composition.clone(),

		Forbidden_Hits,

		Missing_Included,

		Missing_Tokens,
	})
}

use super::*;

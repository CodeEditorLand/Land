//! # Hosted::ExtensionCompatibility::Engine::Parse::Parse_Engine_Range: parse one engines.vscode range

pub(in crate::ExtensionCompatibility::Engine) fn Fn(Text: &str) -> Option<Engine_Range> {
	let Trimmed = Text.trim();

	if Trimmed == "*" {
		return Some(Engine_Range {
			Caret: false,

			Minimum: false,

			Major: 0,

			MajorEqual: false,

			Minor: 0,

			MinorEqual: false,

			NotBefore: None,

			Patch: 0,

			PatchEqual: false,
		});
	}

	let (Caret, Minimum, Rest) = if let Some(Rest) = Trimmed.strip_prefix('^') {
		(true, false, Rest)
	} else if let Some(Rest) = Trimmed.strip_prefix(">=") {
		(false, true, Rest)
	} else {
		(false, false, Trimmed)
	};

	let Core = Rest.split(['-', '+']).next().unwrap_or(Rest);

	let NotBefore = Rest
		.split_once('-')
		.and_then(|(_, Suffix)| Parse_Engine_NotBefore(Suffix));

	let Parts: Vec<&str> = Core.split('.').collect();

	if Parts.len() < 2 || Parts.len() > 3 {
		return None;
	}

	let mut Values = [(0u64, false); 3];

	for (Index, Part) in Parts.iter().enumerate() {
		if Part.eq_ignore_ascii_case("x") || *Part == "*" {
			Values[Index] = (0, false);
		} else {
			let Number = Part.parse::<u64>().ok()?;

			Values[Index] = (Number, true);
		}
	}

	Some(Engine_Range {
		Caret,

		Minimum,

		Major: Values[0].0,

		MajorEqual: Values[0].1,

		Minor: Values[1].0,

		MinorEqual: Values[1].1,

		NotBefore,

		Patch: Values[2].0,

		PatchEqual: Values[2].1,
	})
}

use super::Engine_Range::Struct as Engine_Range;
use super::Parse_Engine_NotBefore::Fn as Parse_Engine_NotBefore;

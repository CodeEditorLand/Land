//! # Hosted::ExtensionCompatibility::Range::Parse::Range_Components: parse one dot-separated version component list with wildcards

pub(super) fn Fn(Text: &str) -> Option<Vec<Option<u64>>> {
	let Text = Text.trim().trim_start_matches(['v', '=']);

	let Text = Text.split(['-', '+']).next()?;

	if Text.is_empty() {
		return None;
	}

	let mut Out: Vec<Option<u64>> = Vec::new();

	let mut Wild = false;

	for Part in Text.split('.') {
		if Part == "*" || Part.eq_ignore_ascii_case("x") {
			Wild = true;

			Out.push(None);

			continue;
		}

		if Wild {
			return None;
		}

		Out.push(Some(Part.parse().ok()?));
	}

	if Out.is_empty() || Out.len() > 3 {
		return None;
	}

	Some(Out)
}

//! # LibraryStore::Projection::Rule::Apply::Evaluate: evaluate one rule against rail states: `On` is true, `Off` is false, an absent input is refused by name

// Implementation detail: evaluate one rule against the current rail states;
// `On` is `true`, `Off` is `false`, an absent input is refused by name.
pub(super) fn Fn(
	One: &crate::Projection::Rule::Type,

	States: &BBTreeMap<String, bool>,
) -> Result<bool, String> {
	let mut Values: Vec<bool> = Vec::new();

	for Input in &One.Inputs {
		Values.push(*S!(Let_Some(States.get(Input), Value, {
			return Err(format!(
				"rule `{}` names absent rail `{Input}` (Unknown refuses)",
				One.ID
			));
		})));
	}

	match One.Kind.as_str() {
		"All" => Ok(Values.iter().all(|Each| *Each)),

		"Any" => Ok(Values.iter().any(|Each| *Each)),

		"Not" => Ok(!Values[0]),

		"Implies" => Ok(!Values[0] || Values[1]),

		"Unless" => Ok(Values[0] && !Values[1]),

		Other => Err(format!("rule `{}` has unknown kind `{Other}`", One.ID)),
	}
}

use super::*;

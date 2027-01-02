//! # Hosted::ExtensionCompatibility::Range::Satisfies: whether a version satisfies the npm-style range

/// Whether `Version_Text` satisfies the npm-style `Range`, or `None` when
/// either cannot be interpreted.
pub fn Fn(Range: &str, Version_Text: &str) -> Option<bool> {
	let Host = Parse_Range_Host(Version_Text)?;

	let Range = Range.trim();

	if Range.is_empty() {
		return Some(true);
	}

	let mut Seen = false;

	for Text in Range.split("||") {
		let Prims = Range_Alternative(Text)?;

		Seen = true;

		if Prims.iter().all(|Each| Range_Check(*Each, Host)) {
			return Some(true);
		}
	}

	match Seen {
		true => Some(false),

		false => None,
	}
}

use super::Parse::Parse_Range_Host::Fn as Parse_Range_Host;
use super::Parse::Range_Alternative::Fn as Range_Alternative;
use super::Parse::Range_Check::Fn as Range_Check;

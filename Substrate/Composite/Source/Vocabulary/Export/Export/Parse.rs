//! # Composite::Vocabulary::Export::Export::Parse: Export::Parse

use super::Struct as Export;
use crate::Vocabulary::Dialect::Dialect::Struct as Dialect;
use crate::Vocabulary::Predicate::Match::Prefix::Struct as Prefix;
use crate::Vocabulary::Version::Version::Struct as Version;

impl Export {
	/// Parse one declaration from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let Parts:Vec<&str> = Text.splitn(11, '|').collect();

		if Parts.len() != 11 {
			return None;
		}

		let List = |Part:&str, Marker:&str| -> Option<Vec<String>> {
			let Rest = Part.strip_prefix(Marker)?;

			if Rest.is_empty() {
				return Some(Vec::new());
			}

			Some(Rest.split(',').map(ToString::to_string).collect())
		};

		let Inputs = List(Parts[6], "i:")?;

		let Outputs = List(Parts[7], "o:")?;

		let Requires = List(Parts[8], "r:")?;

		let Provides = List(Parts[9], "p:")?;

		let Source = Parts[10].strip_prefix("s:")?;

		let Out = Self {
			ID:Parts[0].to_string(),

			Owner:Parts[1].to_string(),

			Dialect:Parts[2].to_string(),

			Operation:Parts[3].to_string(),

			Schema:Parts[4].to_string(),

			Version:Parts[5].to_string(),

			Inputs,

			Outputs,

			Requires,

			Provides,

			Source:Source.to_string(),
		};

		Out.Check().ok()?;

		Some(Out)
	}
}

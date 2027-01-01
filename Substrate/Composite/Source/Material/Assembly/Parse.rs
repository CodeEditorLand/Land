//! # Composite::Material::Assembly::Parse: Assembly::Parse

impl Assembly {
	/// Parse an assembly from its single-line text form.
	pub fn Parse(Text: &str) -> Option<Self> {
		let List = |Part: &str, Marker: &str| -> Option<Vec<String>> {
			let Rest = Part.strip_prefix(Marker)?;

			if Rest.is_empty() {
				return Some(Vec::new());
			}

			Some(Rest.split(',').map(ToString::to_string).collect())
		};

		let mut Parts = Text.split('|');

		let Name = Parts.next()?;

		let Materials = List(Parts.next()?, "m:")?;

		let Assemblies = List(Parts.next()?, "a:")?;

		let Requires = List(Parts.next()?, "r:")?;

		let Provides = List(Parts.next()?, "p:")?;

		if Parts.next().is_some() {
			return None;
		}

		let Out = Self {
			Assemblies,

			Materials,

			Name: Name.to_string(),

			Provides,

			Requires,
		};

		Out.Check().ok()?;

		Some(Out)
	}
}

use super::MaterialAssembly as Assembly;
use crate::Vocabulary::Predicate::Match::Prefix::MatchPrefix as Prefix;

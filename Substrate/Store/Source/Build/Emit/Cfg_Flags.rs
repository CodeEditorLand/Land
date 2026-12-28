//! # LibraryStore::Build::Emit::Cfg_Flags

pub fn Fn(
	Composition:&crate::Contract::Composition::Type,

	Capabilities:&[crate::Contract::Capability::Type],
) -> String {

	let mut Declared = Compositional::Cfg::Cfg::Struct::New();

	let mut Provided = Compositional::Cfg::Cfg::Struct::New();

	for Capability in Capabilities {
		if !Capability.Compiled || Capability.Feature.is_empty() {
			continue;
		}

		let Name = Compositional::Cfg::Capability::Capability_Name::Fn(
			&Capability.Feature,
		);

		Declared.Flag(&Name);

		if crate::Contract::Composition::Provides_Capability::Fn(
			Composition,

			Capability,
		) {
			Provided.Flag(&Name);
		}
	}

	Render_Cfg::Fn(&Declared, &Provided)
}

use super::*;

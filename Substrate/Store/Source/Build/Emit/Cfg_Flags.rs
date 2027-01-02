//! # LibraryStore::Build::Emit::Cfg_Flags: cfg flags

pub fn Fn(
	Composition: &crate::Contract::Composition::Type,

	Capabilities: &[crate::Contract::Capability::Type],
) -> String {
	let mut Declared = Compositional::Cfg::Cfg::CfgCfg::New();

	let mut Provided = Compositional::Cfg::Cfg::CfgCfg::New();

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

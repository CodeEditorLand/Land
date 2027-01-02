//! # LibraryStore::Build::Emit::Render_Cfg: the cfg flags a composition selects: `cargo:rustc-check-cfg` for every compiled capability and `cargo:rustc-cfg=land_cap_<feature>` for the ones it provides

/// The cfg flags a composition selects: `cargo:rustc-check-cfg` for every
/// compiled capability and `cargo:rustc-cfg=land_cap_<feature>` for the ones it
/// provides.
/// Render the declared check-cfg lines and the provided cfg lines for two sets.
pub(super) fn Fn(
	Declared: &Compositional::Cfg::Cfg::CfgCfg,

	Provided: &Compositional::Cfg::Cfg::CfgCfg,
) -> String {
	let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

	for Line in Declared.Check_Lines() {
		Out.Line(&Line);
	}

	for Line in Provided.Lines() {
		Out.Line(&Line);
	}

	Out.Finish()
}

use super::*;

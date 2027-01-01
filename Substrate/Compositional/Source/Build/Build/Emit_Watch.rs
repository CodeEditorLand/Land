//! # Build::Build::Emit_Watch: Build::Emit_Watch

impl Build {

	/// Print a single `rerun-if-changed` directive through the one renderer.
	pub fn Emit_Watch(Path:&str) -> Result<(), String> {
		let mut Directives = Self::New();

		Directives.Watch(Path);

		Directives.Emit()
	}
}

use super::BuildBuild as Build;

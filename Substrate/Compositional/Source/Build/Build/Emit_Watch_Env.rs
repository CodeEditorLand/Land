//! # Build::Build::Emit_Watch_Env: Build::Emit_Watch_Env

use super::Struct as Build;

impl Build {
	/// Print a single `rerun-if-env-changed` directive through the one
	/// renderer.
	pub fn Emit_Watch_Env(Name:&str) -> Result<(), String> {
		let mut Directives = Self::New();

		Directives.Watch_Env(Name);

		Directives.Emit()
	}
}

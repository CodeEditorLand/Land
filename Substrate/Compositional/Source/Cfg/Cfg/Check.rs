//! # Cfg::Cfg::Check: Cfg::Check

impl Cfg {

	/// Render the `cargo:rustc-check-cfg=cfg(...)` declarations for the set.
	pub fn Check(&self) -> Vec<String> {
		let Names:Vec<String> =
			self.Flags.keys().map(|Each| format!("cfg({Each})")).collect();

		if Names.is_empty() {
			return Vec::new();
		}

		vec![format!("cargo:rustc-check-cfg={}", Names.join(", "))]
	}
}

use super::CfgCfg as Cfg;

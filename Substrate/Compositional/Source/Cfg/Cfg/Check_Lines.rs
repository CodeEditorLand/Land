//! # Cfg::Cfg::Check_Lines: Cfg::Check_Lines

use super::Struct as Cfg;

impl Cfg {
	/// Render the `cargo:rustc-check-cfg` lines in stable name order.
	pub fn Check_Lines(&self) -> Vec<String> {
		self.Flags
			.keys()
			.map(|Name| format!("cargo:rustc-check-cfg=cfg({Name})"))
			.collect()
}
}

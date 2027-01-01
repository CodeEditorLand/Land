//! # Cfg::Cfg::Check_Text: Cfg::Check_Text

impl Cfg {

	/// The rendered `cargo:rustc-check-cfg` lines as one newline-joined string.
	pub fn Check_Text(&self) -> String { self.Check_Lines().join("\n") }
}

use super::CfgCfg as Cfg;

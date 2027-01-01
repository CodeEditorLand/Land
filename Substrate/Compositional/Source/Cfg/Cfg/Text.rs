//! # Cfg::Cfg::Text: Cfg::Text

impl Cfg {

	/// The rendered `cargo:rustc-cfg` lines as one newline-joined string.
	pub fn Text(&self) -> String { self.Lines().join("\n") }
}

use super::CfgCfg as Cfg;

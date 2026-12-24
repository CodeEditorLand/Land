//! # Cfg::Cfg::Text: Cfg::Text

use super::Struct as Cfg;

impl Cfg {
	/// The rendered `cargo:rustc-cfg` lines as one newline-joined string.
	pub fn Text(&self) -> String { self.Lines().join("\n") }
}

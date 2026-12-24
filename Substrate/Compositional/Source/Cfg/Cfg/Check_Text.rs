//! # Cfg::Cfg::Check_Text: Cfg::Check_Text

use super::Struct as Cfg;

impl Cfg {
	/// The rendered `cargo:rustc-check-cfg` lines as one newline-joined string.
	pub fn Check_Text(&self) -> String { self.Check_Lines().join("\n") }
}

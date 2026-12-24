//! # Cfg::Cfg::New: Cfg::New

use super::Struct as Cfg;

impl Cfg {
	/// Build an empty cfg set.
	pub fn New() -> Self { Self::default() }
}

//! # Cfg::Cfg::Equals: Cfg::Equals

use super::Struct as Cfg;

impl Cfg {
	/// Whether a flag is present with the given value.
	pub fn Equals(&self, Name:&str, Value:&str) -> bool {
		self.Get(Name).is_some_and(|Each| Each == Value)
}
}

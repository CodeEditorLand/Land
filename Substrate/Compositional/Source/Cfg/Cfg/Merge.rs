//! # Cfg::Cfg::Merge: Cfg::Merge

impl Cfg {

	/// Merge another cfg set into this one, replacing same-named flags.
	pub fn Merge(&mut self, Other:&Cfg) -> &mut Self {
		for (Name, Value) in &Other.Flags {
			self.Flags.insert(Name.clone(), Value.clone());
		}

		self
	}
}

use super::Struct as Cfg;

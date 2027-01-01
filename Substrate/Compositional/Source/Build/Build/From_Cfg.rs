//! # Build::Build::From_Cfg: Build::From_Cfg

impl Build {

	/// Add every flag in a `Compositional::Cfg` set and declare its check-cfg.
	pub fn From_Cfg(&mut self, Set:&crate::Cfg::Cfg::CfgCfg) -> &mut Self {
		for (Name, Value) in &Set.Flags {
			match Value {
				Some(Value) => {
					self.Value(Name, Value);
				},

				None => {
					self.Flag(Name);
				},
			}

			self.Check(Name);
		}

		self
	}
}

use super::BuildBuild as Build;

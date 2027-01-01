//! # Build::Build::Merge: Build::Merge

impl Build {
	/// Merge another record into this one, preserving this record's order.
	pub fn Merge(&mut self, Other: &Build) -> &mut Self {
		for Path in &Other.Rerun {
			self.Watch(Path);
		}

		for Name in &Other.Env_Watch {
			self.Watch_Env(Name);
		}

		for (Key, Value) in &Other.Env {
			self.Set(Key, Value);
		}

		for (Key, Value) in &Other.Cfg {
			match Value {
				Some(Value) => {
					self.Value(Key, Value);
				},

				None => {
					self.Flag(Key);
				},
			}
		}

		for Name in &Other.Check {
			self.Check(Name);
		}

		for Message in &Other.Warning {
			self.Warn(Message);
		}

		self
	}
}

use super::BuildBuild as Build;

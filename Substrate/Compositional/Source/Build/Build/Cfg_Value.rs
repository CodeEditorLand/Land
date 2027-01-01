//! # Build::Build::Cfg_Value: Build::Cfg_Value

impl Build {
	/// Add one more enabled `Key="Value"` cfg pair, keeping earlier pairs of
	/// the same key: several features may be enabled at once
	/// (`cargo:rustc-cfg=feature="A"`, `cargo:rustc-cfg=feature="B"`), which
	/// `Value` cannot express because it replaces the key's one slot.
	pub fn Cfg_Value(&mut self, Key: &str, Value: &str) -> &mut Self {
		if !self.Cfg.iter().any(|(Each_Key, Each_Value)| {
			Each_Key == Key && Each_Value.as_deref() == Some(Value)
		}) {
			self.Cfg.push((Key.to_string(), Some(Value.to_string())));
		}

		self
	}
}

use super::BuildBuild as Build;

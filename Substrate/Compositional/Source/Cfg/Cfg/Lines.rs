//! # Cfg::Cfg::Lines: Cfg::Lines

impl Cfg {

	/// Render the `cargo:rustc-cfg` lines in stable name order.
	pub fn Lines(&self) -> Vec<String> {
		let mut Out = Vec::with_capacity(self.Flags.len());

		for (Name, Value) in &self.Flags {
			match Value {
				Some(Value) => {
					Out.push(format!("cargo:rustc-cfg={Name}=\"{Value}\""))
				},

				None => Out.push(format!("cargo:rustc-cfg={Name}")),
			}
		}

		Out
	}
}

use super::Struct as Cfg;

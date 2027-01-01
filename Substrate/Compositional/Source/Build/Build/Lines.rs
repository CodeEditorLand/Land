//! # Build::Build::Lines: Build::Lines

impl Build {

	/// Render the Cargo directive lines in stable order.
	pub fn Lines(&self) -> Vec<String> {
		let mut Out = Vec::new();

		for Path in &self.Rerun {
			Out.push(format!("cargo:rerun-if-changed={Path}"));
		}

		for Name in &self.Env_Watch {
			Out.push(format!("cargo:rerun-if-env-changed={Name}"));
		}

		for (Key, Value) in &self.Env {
			Out.push(format!("cargo:rustc-env={Key}={Value}"));
		}

		for (Key, Value) in &self.Cfg {
			match Value {
				Some(Value) => {
					Out.push(format!("cargo:rustc-cfg={Key}=\"{Value}\""))
				},

				None => Out.push(format!("cargo:rustc-cfg={Key}")),
			}
		}

		for Name in &self.Check {
			Out.push(format!("cargo:rustc-check-cfg=cfg({Name})"));
		}

		for Message in &self.Warning {
			Out.push(format!("cargo:warning={Message}"));
		}

		Out
	}
}

use super::BuildBuild as Build;

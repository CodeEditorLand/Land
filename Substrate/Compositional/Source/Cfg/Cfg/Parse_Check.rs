//! # Cfg::Cfg::Parse_Check: Cfg::Parse_Check

impl Cfg {

	/// Parse rendered `cargo:rustc-check-cfg` declarations back into bare
	/// flags.
	pub fn Parse_Check(Text:&str) -> Result<Self, String> {
		let mut Out = Self::New();

		for Line in Text.lines() {
			let Line = Line.trim();

			if Line.is_empty() {
				continue;
			}

			let Rest = Line.strip_prefix("cargo:rustc-check-cfg=").ok_or_else(
				|| format!("unknown check-cfg directive `{Line}`"),
			)?;

			for Part in Rest.split(',') {
				let Part = Part.trim();

				let Name = Part
					.strip_prefix("cfg(")
					.and_then(|Each| Each.strip_suffix(')'))
					.ok_or_else(|| {
						format!("check-cfg entry `{Part}` is not cfg(name)")
					})?;

				if Name.is_empty() {
					return Err(format!(
						"check-cfg entry `{Part}` has no name"
					));
				}

				Out.Flag(Name);
			}
		}

		Out.Validate()?;

		Ok(Out)
	}
}

use super::CfgCfg as Cfg;

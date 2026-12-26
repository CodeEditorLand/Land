//! # Cfg::Cfg::Parse: Cfg::Parse

impl Cfg {

	/// Parse rendered `cargo:rustc-cfg` lines back into a cfg set.
	pub fn Parse(Text:&str) -> Result<Self, String> {
		let mut Out = Self::New();

		for Line in Text.lines() {
			let Line = Line.trim();

			if Line.is_empty() {
				continue;
			}

			let Rest = Line
				.strip_prefix("cargo:rustc-cfg=")
				.ok_or_else(|| format!("unknown cfg directive `{Line}`"))?;

			if let Some(Pos) = Rest.find("=\"") {
				if Rest.ends_with('"') && Rest.len() > Pos + 2 {
					Out.Value(&Rest[..Pos], &Rest[Pos + 2..Rest.len() - 1]);

					continue;
				}
			}

			Out.Flag(Rest);
		}

		Out.Validate()?;

		Ok(Out)
	}
}

use super::Struct as Cfg;

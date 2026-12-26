//! # Cfg::Cfg::Parse_Directives: Cfg::Parse_Directives

impl Cfg {

	/// Parse a mixed stream of `cargo:rustc-check-cfg=` and `cargo:rustc-cfg=`
	/// directives into the check set and the value set, validating both.
	pub fn Parse_Directives(Text:&str) -> Result<(Self, Self), String> {
		let mut Checks = Self::New();

		let mut Values = Self::New();

		for Line in Text.lines() {
			let Line = Line.trim();

			if Line.is_empty() {
				continue;
			}

			if Line.starts_with("cargo:rustc-check-cfg=") {
				Checks.Merge(&Self::Parse_Check(Line)?);

				continue;
			}

			if Line.starts_with("cargo:rustc-cfg=") {
				Values.Merge(&Self::Parse(Line)?);

				continue;
			}

			return Err(format!("unknown cfg directive `{Line}`"));
		}

		Checks.Validate()?;

		Values.Validate()?;

		Ok((Checks, Values))
	}
}

use super::Struct as Cfg;

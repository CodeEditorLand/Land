//! # Build::Build::Parse: Build::Parse

impl Build {

	/// Parse rendered Cargo directives back into a build record.
	pub fn Parse(Text:&str) -> Result<Self, String> {
		let mut Out = Self::New();

		for Line in Text.lines() {
			let Line = Line.trim();

			if Line.is_empty() {
				continue;
			}

			if let Some(Path) = Line.strip_prefix("cargo:rerun-if-changed=") {
				Out.Watch(Path);

				continue;
			}

			if let Some(Name) = Line.strip_prefix("cargo:rerun-if-env-changed=")

			{
				Out.Watch_Env(Name);

				continue;
			}

			if let Some(Rest) = Line.strip_prefix("cargo:rustc-env=") {
				let (Key, Value) = Rest.split_once('=').ok_or_else(|| {
					format!("build environment `{Rest}` has no value")
				})?;

				Out.Set(Key, Value);

				continue;
			}

			if let Some(Rest) = Line.strip_prefix("cargo:rustc-cfg=") {
				if let Some(Pos) = Rest.find("=\"") {
					if Rest.ends_with('"') && Rest.len() > Pos + 2 {
						Out.Value(&Rest[..Pos], &Rest[Pos + 2..Rest.len() - 1]);

						continue;
					}
				}

				Out.Flag(Rest);

				continue;
			}

			if let Some(Rest) = Line.strip_prefix("cargo:rustc-check-cfg=") {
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

					Out.Check(Name);
				}

				continue;
			}

			if let Some(Message) = Line.strip_prefix("cargo:warning=") {
				Out.Warn(Message);

				continue;
			}

			return Err(format!("unknown build directive `{Line}`"));
		}

		Out.Validate()?;

		Ok(Out)
	}
}

use super::BuildBuild as Build;

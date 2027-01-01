//! # Factory::Report::Manifest::Write: write the manifest to a file
//!
//! ## Contract
//!
//! - `Struct::Write(<Path>) -> Result<(), String>`: writes the manifest to a
//!   file, creating parent directories.
//!
//! ## Limits
//!
//! - Writes the rendered `Text` only.

impl ReportManifest {

	/// Write the manifest to a file, creating parent directories.
	pub fn Write(&self, Path:&std::path::Path) -> Result<(), String> {
		if let Some(Parent) = Path.parent() {
			std::fs::create_dir_all(Parent).map_err(|Why| {
				format!("cannot create `{}`: {Why}", Parent.display())
			})?;
		}

		std::fs::write(Path, self.Text())
			.map_err(|Why| format!("cannot write `{}`: {Why}", Path.display()))
	}
}

use super::ReportManifest;

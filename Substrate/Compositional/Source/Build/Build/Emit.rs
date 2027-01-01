//! # Build::Build::Emit: Build::Emit

impl Build {

	/// Validate the record and print every rendered directive line.
	pub fn Emit(&self) -> Result<(), String> {
		self.Validate()?;

		for Line in self.Lines() {
			println!("{Line}");
		}

		Ok(())
	}
}

use super::BuildBuild as Build;

//! # Build::Build::Emit: Build::Emit

use super::Struct as Build;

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

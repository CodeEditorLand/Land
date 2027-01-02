//! # Hosted::Platform::Process::Verify::Observed::Missing: an identity snapshot whose fields could not be read

impl super::Struct {
	/// An identity snapshot whose fields could not be read.
	pub fn Missing(PID: u32) -> Self {
		Self { PID, Image: None, Command_Line: None, Created_At: None }
	}
}

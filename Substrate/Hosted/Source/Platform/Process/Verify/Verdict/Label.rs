//! # Hosted::Platform::Process::Verify::Verdict::Label: stable lowercase-free label for logs and reports

impl super::Enum {
	/// Stable lowercase-free label for logs and reports.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Stale => "Stale",

			Self::Self_Process => "SelfProcess",

			Self::Unverified => "Unverified",

			Self::Foreign_Image => "ForeignImage",

			Self::Foreign_Command_Line => "ForeignCommandLine",

			Self::Newer_Than_Bound => "NewerThanBound",
		}
	}
}

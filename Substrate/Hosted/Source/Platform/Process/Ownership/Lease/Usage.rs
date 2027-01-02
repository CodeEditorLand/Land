//! # Hosted::Platform::Process::Ownership::Lease::Usage: aggregate child usage accounted to this lease's job

impl super::Struct {
	/// Aggregate child usage accounted to this lease's job, when the platform
	/// exposes job accounting.
	pub fn Usage(&self) -> crate::Platform::Process::Usage::Struct::Struct {
		#[cfg(windows)]
		{
			if self.Job != 0 {
				return crate::Platform::Process::Usage::Read_Job::Fn(self.Job);
			}
		}

		crate::Platform::Process::Usage::Struct::Struct::default()
	}
}

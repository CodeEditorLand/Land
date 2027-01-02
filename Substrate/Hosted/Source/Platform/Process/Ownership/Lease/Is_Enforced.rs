//! # Hosted::Platform::Process::Ownership::Lease::Is_Enforced: whether the lease currently enforces tree termination

impl super::Struct {
	/// Whether the lease currently holds a Windows kill-on-close job handle or
	/// an owned Unix process.
	pub fn Is_Enforced(&self) -> bool {
		#[cfg(windows)]
		{
			self.Job != 0
		}

		#[cfg(not(windows))]
		{
			!self.Is_Detached()
		}
	}
}

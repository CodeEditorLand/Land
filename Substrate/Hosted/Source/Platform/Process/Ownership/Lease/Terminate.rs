//! # Hosted::Platform::Process::Ownership::Lease::Terminate: immediately terminate the whole tree owned by this lease

impl super::Struct {
	/// Immediately terminates the whole tree owned by this lease. Detached
	/// leases are left running.
	pub fn Terminate(&self) {
		if self.Is_Detached() {
			return;
		}

		#[cfg(windows)]
		{
			if self.Job != 0 {
				crate::Platform::Process::Native::Windows::Terminate_Job::Fn(
					self.Job,
				);
			} else {
				let _ = crate::Platform::Process::Native::Windows::Terminate_Tree::Fn(
					self.PID,
				);
			}
		}

		#[cfg(unix)]
		{
			let _ = crate::Platform::Process::Native::Unix::Terminate_Tree::Fn(
				self.PID,
				self.Grace,
			);
		}

		#[cfg(not(any(windows, unix)))]
		{
			let _ = (self.PID, self.Grace);
		}
	}
}

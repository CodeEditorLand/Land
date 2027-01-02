//! # Hosted::Platform::Process::Ownership::Lease::ImplDrop: release the lease when it is dropped

impl Drop for super::Struct {
	fn drop(&mut self) {
		if self.Is_Detached() {
			return;
		}

		#[cfg(windows)]
		{
			if self.Job != 0 {
				let Job = std::mem::replace(&mut self.Job, 0);

				crate::Platform::Process::Native::Windows::Close_Handle::Fn(
					Job,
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
				self.PID, self.Grace,
			);
		}

		#[cfg(not(any(windows, unix)))]
		{
			let _ = (self.PID, self.Grace);
		}
	}
}

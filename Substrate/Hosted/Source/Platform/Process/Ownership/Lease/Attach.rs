//! # Hosted::Platform::Process::Ownership::Lease::Attach: attach a process lease under an ownership policy

impl super::Struct {
	/// Attaches `PID` under `Policy`.
	///
	/// # Errors
	///
	/// Returns a message naming the failed Windows call when an `Owned` job
	/// object cannot be created, configured or assigned to `PID`; `PID` zero is
	/// always refused. Unix attachment cannot fail for a non-zero PID.
	pub fn Attach(
		PID: u32,

		Policy: Policy,

		Grace: Duration,
	) -> Result<Self, String> {
		if PID == 0 {
			return Err(String::from("cannot attach a process lease to PID 0"));
		}

		match Policy {
			Policy::Detached => {
				Ok(Self {
					PID,

					Policy,

					Grace,

					#[cfg(windows)]
					Job: 0,
				})
			},

			Policy::Owned => {
				#[cfg(windows)]
				{
					let Job =
						crate::Platform::Process::Native::Windows::Attach::Fn(
							PID,
						)?;

					Ok(Self { PID, Policy, Grace, Job })
				}

				#[cfg(not(windows))]
				{
					Ok(Self { PID, Policy, Grace })
				}
			},
		}
	}
}

use std::time::Duration;

use super::super::Policy::Enum as Policy;

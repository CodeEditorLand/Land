//! # Hosted::Platform::Process::Ownership::Lease::Attach: attach a process lease under an ownership policy

impl super::Struct {
	/// Attaches `PID` under `Policy` with plain kill-on-close restrictions.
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
		Self::Attach_Limited(PID, Policy, Grace, Limits::default())
	}

	/// Attaches `PID` under `Policy`, applying `Limits` to an owned Windows job.
	///
	/// `Limits` are the optional Windows job restrictions (`Ownership::Limits`):
	/// an empty value creates the plain kill-on-close job, otherwise the job
	/// also gets the memory caps, hard CPU rate and die-on-unhandled-exception
	/// flag. On Unix the pre-exec policy travels on
	/// `Hosted::Process::Specification::Specification` and the lease only tracks the process
	/// group; `Detached` ignores limits.
	///
	/// # Errors
	///
	/// Returns a message naming the failed Windows call when an `Owned` job
	/// object cannot be created, configured or assigned to `PID`; `PID` zero is
	/// always refused. Unix attachment cannot fail for a non-zero PID.
	pub fn Attach_Limited(
		PID: u32,

		Policy: Policy,

		Grace: Duration,

		Limits: Limits,
	) -> Result<Self, String> {
		if PID == 0 {
			return Err(String::from("cannot attach a process lease to PID 0"));
		}

		#[cfg(not(windows))]
		let _ = &Limits;

		match Policy {
			Policy::Detached => {
				#[cfg(windows)]
				let _ = &Limits;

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
							PID, &Limits,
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

use super::super::Limits::Struct as Limits;

use super::super::Policy::Enum as Policy;

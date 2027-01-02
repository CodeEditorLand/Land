//! # Hosted::Platform::Process::Native::Unix::Terminate_Tree: terminate the Unix process group/PID and its descendants with SIGTERM, wait up to Grace, then send SIGKILL

/// Terminates the Unix process group/PID and its descendants with `SIGTERM`,
/// waits up to `Grace`, then sends `SIGKILL`.
#[cfg(unix)]
pub(in crate::Platform::Process) fn Fn(PID: u32, Grace: Duration) -> usize {
	if PID == 0 || PID == std::process::id() {
		return 0;
	}

	let mut Targets = super::Descendants_Of::Fn(PID);

	Targets.push(PID);

	// A negative PID addresses the process group led by `PID`; when `PID` is
	// not a group leader the call fails with ESRCH and only the direct PIDs
	// below are signalled.
	let Group = -(PID as i32);

	let Group_Valid = super::Probe_Alive::Fn(Group);

	if Group_Valid {
		// SAFETY: plain integer signal to the target's own process group.
		unsafe {
			libc::kill(Group, libc::SIGTERM);
		}
	}

	for &Target in Targets.iter().rev() {
		// SAFETY: plain integer signal to a target PID.
		unsafe {
			libc::kill(Target as i32, libc::SIGTERM);
		}
	}

	let Deadline = std::time::Instant::now() + Grace;

	loop {
		let Alive = Targets.iter().any(|&Target| super::Is_Alive::Fn(Target))
			|| (Group_Valid && super::Probe_Alive::Fn(Group));

		if !Alive || std::time::Instant::now() >= Deadline {
			break;
		}

		std::thread::sleep(Duration::from_millis(10));
	}

	if Group_Valid {
		// SAFETY: plain integer SIGKILL to the target's own process group.
		unsafe {
			libc::kill(Group, libc::SIGKILL);
		}
	}

	for &Target in Targets.iter().rev() {
		// SAFETY: plain integer SIGKILL to a target PID.
		unsafe {
			libc::kill(Target as i32, libc::SIGKILL);
		}
	}

	Targets.len()
}

use std::time::Duration;

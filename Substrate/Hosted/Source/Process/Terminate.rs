//! # Hosted::Process::Terminate: process-tree termination for one child
//!
//! ## Contract
//!
//! - `Tree(PID, Grace)`: synchronously terminates the process tree rooted at
//!   `PID` through `Hosted::Platform::Process::Native::Terminate_Tree::Fn`: on
//!   Unix the child is a process-group leader, so the whole group receives
//!   `SIGTERM`, is probed until it disappears or `Grace` elapses, and then
//!   receives `SIGKILL`; on Windows the descendants and root are terminated
//!   with `TerminateProcess` from a Toolhelp snapshot (no `taskkill` process).
//! - `Guard::New(PID, Grace)` / `Disarm()`: an armed guard terminates the tree
//!   synchronously when dropped; disarming on normal settlement prevents a
//!   second kill.
//! - `Stop_Async(&mut Child, PID, Grace)`: the async cancellation/timeout path.
//!   Unix sends `SIGTERM` to the group, waits up to `Grace` for the direct
//!   child, then `SIGKILL`s the whole group (including descendants that
//!   outlived a graceful leader) and reaps the child. Windows runs
//!   `Hosted::Platform::Process::Native::Terminate_Tree::Fn`, then ensures the
//!   direct child is killed and reaped.
//! - `Reap(PID)`: after a natural exit, Unix sends `SIGKILL` to any remaining
//!   process-group member; Windows descendants are covered by the job lease
//!   `Run::Await` retains and releases when the run ends.
//!
//! ## Limits
//!
//! - Unix descendants that call `setsid` leave the process group and survive;
//!   Windows descendants that are re-parented before the snapshot can outlive
//!   the tree walk; both are outside this tree definition. Owned children
//!   additionally hold a kill-on-close job lease from `Run::Await`.
//! - `Tree` and the drop guard block for at most `Grace` on Unix while waiting
//!   for `SIGTERM`; Windows termination is a bounded synchronous snapshot and
//!   `TerminateProcess` walk.
//! - Kill-command failures are ignored: the direct child is still reaped and
//!   the structured outcome reports timeout or cancellation, not kill errors.

use std::time::Duration;

#[cfg(windows)]
pub(crate) const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Armed tree-termination guard for one spawned direct child.
pub(crate) struct Guard {
	/// Process ID of the direct child; `None` when already reaped or absent.
	PID: Option<u32>,

	/// Unix grace between `SIGTERM` and `SIGKILL`.
	Grace: Duration,
}

impl Guard {
	/// Arms a guard for `PID`.
	pub(crate) fn New(PID: Option<u32>, Grace: Duration) -> Self {
		Self { PID, Grace }
	}

	/// Prevents the drop path from terminating the tree again.
	pub(crate) fn Disarm(&mut self) { self.PID = None; }
}

impl Drop for Guard {
	fn drop(&mut self) {
		if let Some(PID) = self.PID.take() {
			Tree(PID, self.Grace);
		}
	}
}

/// Synchronously terminates the process tree rooted at `PID`.
pub fn Tree(PID: u32, Grace: Duration) {
	let _ = crate::Platform::Process::Native::Terminate_Tree::Fn(PID, Grace);
}

/// Async cancellation/timeout termination: kill the tree and reap the child.
pub(crate) async fn Stop_Async(
	Child: &mut tokio::process::Child,

	PID: Option<u32>,

	Grace: Duration,
) -> std::io::Result<std::process::ExitStatus> {
	#[cfg(unix)]
	{
		let _ = Grace;

		if let Some(PID) = PID {
			let Group = -(PID as i32);

			// SAFETY: plain integer syscall on the child's process group.
			unsafe {
				libc::kill(Group, libc::SIGTERM);
			}

			let Result = match tokio::time::timeout(Grace, Child.wait()).await {
				Ok(Result) => Result,

				Err(_) => {
					unsafe {
						libc::kill(Group, libc::SIGKILL);
					}

					Child.wait().await
				},
			};

			// Descendants that outlived a graceful leader still belong to the
			// group and must not be left behind.
			unsafe {
				libc::kill(Group, libc::SIGKILL);
			}

			Result
		} else {
			let _ = Child.start_kill();

			Child.wait().await
		}
	}

	#[cfg(windows)]
	{
		let _ = Grace;

		if let Some(PID) = PID {
			let _ = crate::Platform::Process::Native::Terminate_Tree::Fn(
				PID, Grace,
			);
		}

		let _ = Child.start_kill();

		Child.wait().await
	}

	#[cfg(not(any(unix, windows)))]
	{
		let _ = (PID, Grace);

		let _ = Child.start_kill();

		Child.wait().await
	}
}

/// After a natural exit, removes remaining members of the child's group.
pub(crate) fn Reap(PID: Option<u32>) {
	#[cfg(unix)]
	if let Some(PID) = PID {
		// SAFETY: plain integer syscall on the child's process group.
		unsafe {
			libc::kill(-(PID as i32), libc::SIGKILL);
		}
	}

	#[cfg(not(unix))]
	let _ = PID;
}

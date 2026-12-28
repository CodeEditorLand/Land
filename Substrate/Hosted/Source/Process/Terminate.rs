//! # Hosted::Process::Terminate: process-tree termination for one child
//!
//! ## Contract
//!
//! - `Tree(PID, Grace)`: synchronously terminates the process tree rooted at
//!   `PID`. On Unix the child is a process-group leader, so the whole group
//!   receives `SIGTERM`, is probed until it disappears or `Grace` elapses, and
//!   then receives `SIGKILL`. On Windows `taskkill /PID <pid> /T /F` runs with
//!   a hidden console and null stdio. Other platforms do nothing.
//! - `Guard::New(PID, Grace)` / `Disarm()`: an armed guard terminates the tree
//!   synchronously when dropped; disarming on normal settlement prevents a
//!   second kill.
//! - `Stop_Async(&mut Child, PID, Grace)`: the async cancellation/timeout path.
//!   Unix sends `SIGTERM` to the group, waits up to `Grace` for the direct
//!   child, then `SIGKILL`s the whole group (including descendants that
//!   outlived a graceful leader) and reaps the child. Windows runs `taskkill /T
//!   /F`, then ensures the direct child is killed and reaped.
//! - `Reap(PID)`: after a natural exit, Unix sends `SIGKILL` to any remaining
//!   process-group member; Windows has no equivalent without a job object.
//!
//! ## Limits
//!
//! - Unix descendants that call `setsid` leave the process group and survive;
//!   Windows descendants that break away from the parent chain can outlive
//!   `taskkill /T`; both are outside this tree definition.
//! - `Tree` and the drop guard block for at most `Grace` on Unix while waiting
//!   for `SIGTERM`; Windows `taskkill` is a bounded synchronous call.
//! - Kill-command failures are ignored: the direct child is still reaped and
//!   the structured outcome reports timeout or cancellation, not kill errors.

use std::time::Duration;

#[cfg(windows)]
pub(crate) const CREATE_NO_WINDOW:u32 = 0x0800_0000;

/// Armed tree-termination guard for one spawned direct child.
pub(crate) struct Guard {
	/// Process ID of the direct child; `None` when already reaped or absent.
	PID:Option<u32>,

	/// Unix grace between `SIGTERM` and `SIGKILL`.
	Grace:Duration,
}

impl Guard {
	/// Arms a guard for `PID`.
	pub(crate) fn New(PID:Option<u32>, Grace:Duration) -> Self {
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
pub fn Tree(PID:u32, Grace:Duration) {
	#[cfg(unix)]
	{
		let Group = -(PID as i32);

		// SAFETY: `kill` is an async-signal-safe syscall over plain integers;
		// a negative PID addresses the child's own process group.
		unsafe {
			libc::kill(Group, libc::SIGTERM);
		}

		let Deadline = std::time::Instant::now() + Grace;

		loop {
			let Alive = unsafe { libc::kill(Group, 0) } == 0;

			if !Alive || std::time::Instant::now() >= Deadline {
				break;
			}

			std::thread::sleep(Duration::from_millis(10));
		}

		unsafe {
			libc::kill(Group, libc::SIGKILL);
		}
	}

	#[cfg(windows)]
	{
		let _ = Grace;

		use std::os::windows::process::CommandExt;

		let _ = std::process::Command::new(TaskKill_Program())
			.args(["/PID", &PID.to_string(), "/T", "/F"])
			.stdin(std::process::Stdio::null())
			.stdout(std::process::Stdio::null())
			.stderr(std::process::Stdio::null())
			.creation_flags(CREATE_NO_WINDOW)
			.status();
	}

	#[cfg(not(any(unix, windows)))]
	{
		let _ = (PID, Grace);
	}
}

/// Async cancellation/timeout termination: kill the tree and reap the child.
pub(crate) async fn Stop_Async(
	Child:&mut tokio::process::Child,

	PID:Option<u32>,

	Grace:Duration,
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
			let mut Killer = tokio::process::Command::new(TaskKill_Program());

			Killer
				.args(["/PID", &PID.to_string(), "/T", "/F"])
				.stdin(std::process::Stdio::null())
				.stdout(std::process::Stdio::null())
				.stderr(std::process::Stdio::null())
				.kill_on_drop(true);

			Killer.creation_flags(CREATE_NO_WINDOW);

			let _ = Killer.status().await;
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
pub(crate) fn Reap(PID:Option<u32>) {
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

/// The `taskkill` executable, preferring the system copy over `PATH`.
#[cfg(windows)]
fn TaskKill_Program() -> std::path::PathBuf {
	if let Some(Root) = std::env::var_os("SystemRoot") {
		let Candidate = std::path::PathBuf::from(Root)
			.join("System32")
			.join("taskkill.exe");

		if Candidate.is_file() {
			return Candidate;
		}
	}

	std::path::PathBuf::from("taskkill")
}

//! # Hosted::Platform::Process::Native::Working_Directory: read a live process's current working directory
//!
//! ## Contract
//!
//! - `Fn(PID) -> Option<String>`: live current working directory of `PID`; Linux
//!   reads the `/proc/<PID>/cwd` symlink target, macOS queries
//!   `proc_pidinfo(PROC_PIDVNODEPATHINFO)` and flattens the NUL-terminated
//!   `pvi_cdir.vip_path`; PID `0`, unsupported platforms, a failed query or an
//!   empty path return `None`.
//!
//! ## Limits
//!
//! - The owner answers on Linux and macOS only. Windows and other Unix
//!   platforms return `None` (owner gap: no PEB read or `lsof` ABI is added), so
//!   callers keep their own fallback; a dead or protected PID also returns
//!   `None`.
//! - Linux converts the symlink target lossily when it is not UTF-8; macOS
//!   converts the flattened C path lossily. Neither path verifies liveness.

/// The current working directory of `PID`, or `None` when unavailable.
pub fn Fn(PID: u32) -> Option<String> {
	#[cfg(target_os = "linux")]
	{
		if PID == 0 {
			return None;
		}

		std::fs::read_link(format!("/proc/{PID}/cwd"))
			.ok()
			.map(|Path| Path.to_string_lossy().into_owned())
			.filter(|Path| !Path.is_empty())
	}

	#[cfg(target_os = "macos")]
	{
		MacOS_Working_Directory(PID)
	}

	#[cfg(not(any(target_os = "linux", target_os = "macos")))]
	{
		let _ = PID;

		None
	}
}

/// macOS current working directory from `proc_pidinfo(PROC_PIDVNODEPATHINFO)`.
#[cfg(target_os = "macos")]
fn MacOS_Working_Directory(PID: u32) -> Option<String> {
	if PID == 0 || PID > i32::MAX as u32 {
		return None;
	}

	// SAFETY: proc_vnodepathinfo is plain C structs, for which all zeroes is
	// valid.
	let mut Info: libc::proc_vnodepathinfo = unsafe { std::mem::zeroed() };

	let Size = std::mem::size_of::<libc::proc_vnodepathinfo>() as libc::c_int;

	// SAFETY: `Info` is a writable proc_vnodepathinfo of `Size` bytes, as
	// PROC_PIDVNODEPATHINFO requires.
	let Read = unsafe {
		libc::proc_pidinfo(
			PID as libc::c_int,
			libc::PROC_PIDVNODEPATHINFO,
			0,
			std::ptr::addr_of_mut!(Info).cast(),
			Size,
		)
	};

	if Read != Size {
		return None;
	}

	let mut Bytes: Vec<u8> = Vec::new();

	'Path: for Row in &Info.pvi_cdir.vip_path {
		for &Byte in Row {
			if Byte == 0 {
				break 'Path;
			}

			Bytes.push(Byte as u8);
		}
	}

	if Bytes.is_empty() {
		return None;
	}

	Some(String::from_utf8_lossy(&Bytes).into_owned())
}

#[cfg(test)]
mod Test {
	use super::Fn as Working_Directory;

	#[test]
	fn Working_Directory_Refuses_Zero_And_Invalid_Pid() {
		assert_eq!(Working_Directory(0), None);

		assert_eq!(Working_Directory(u32::MAX), None);
	}

	#[cfg(any(target_os = "linux", target_os = "macos"))]
	#[test]
	fn Working_Directory_Reads_Current_Process() {
		let Path = Working_Directory(std::process::id())
			.expect("current process working directory");

		assert!(!Path.is_empty());
	}
}

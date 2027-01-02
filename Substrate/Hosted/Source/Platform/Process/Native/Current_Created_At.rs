//! # Hosted::Platform::Process::Native::Current_Created_At: this process's creation time in epoch milliseconds
//!
//! ## Contract
//!
//! - `Fn() -> Option<u64>`: this process's creation time in epoch milliseconds:
//!   Windows `GetProcessTimes`; Linux `/proc/self/stat` with `/proc/stat`
//!   `btime`; macOS `proc_pidinfo(PROC_PIDTBSDINFO)`; `None` on other
//!   platforms or when the platform read fails.

/// This process's creation time in epoch milliseconds.
pub fn Fn() -> Option<u64> {
	#[cfg(windows)]
	{
		crate::Platform::Process::Native::Windows::Current_Created_At::Fn()
	}

	#[cfg(target_os = "linux")]
	{
		crate::Platform::Process::Native::Unix::Process_Created_At::Fn(
			std::process::id(),
		)
	}

	#[cfg(target_os = "macos")]
	{
		MacOS_Created_At()
	}

	#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
	{
		None
	}
}

/// macOS process creation time from `proc_pidinfo(PROC_PIDTBSDINFO)`.
#[cfg(target_os = "macos")]
fn MacOS_Created_At() -> Option<u64> {
	// SAFETY: proc_bsdinfo is plain integers, for which all zeroes is valid.
	let mut Info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };

	let Size = std::mem::size_of::<libc::proc_bsdinfo>() as libc::c_int;

	// SAFETY: `Info` is a writable proc_bsdinfo of `Size` bytes, as
	// PROC_PIDTBSDINFO requires.
	let Read = unsafe {
		libc::proc_pidinfo(
			std::process::id() as libc::c_int,
			libc::PROC_PIDTBSDINFO,
			0,
			std::ptr::addr_of_mut!(Info).cast(),
			Size,
		)
	};

	if Read != Size {
		return None;
	}

	Some(
		Info.pbi_start_tvsec
			.saturating_mul(1_000)
			.saturating_add(Info.pbi_start_tvusec / 1_000),
	)
}

#[cfg(test)]
mod Test {
	use super::Fn as Current_Created_At;

	#[test]
	fn Current_Created_At_Is_Past_And_Recent() {
		#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
		{
			let Created =
				Current_Created_At().expect("current process creation time");

			let Now = std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|Each| Each.as_millis() as u64)
				.unwrap_or(0);

			assert!(Created > 1_000_000_000_000, "{Created}");

			assert!(Now.saturating_sub(Created) < 86_400_000, "{Created}");
		}

		#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
		{
			assert!(Current_Created_At().is_none());
		}
	}
}

//! # Hosted::Platform::Process::Native::Unix::Process_Created_At: read a Linux process start time from /proc/<pid>/stat plus /proc/stat btime

/// Reads a Linux process start time from `/proc/<pid>/stat` plus
/// `/proc/stat` `btime`.
#[cfg(target_os = "linux")]
pub(in crate::Platform::Process) fn Fn(PID: u32) -> Option<u64> {
	let Stat = std::fs::read_to_string(format!("/proc/{PID}/stat")).ok()?;

	let Close = Stat.rfind(')')?;

	let Rest: Vec<&str> = Stat[Close + 1..].split_whitespace().collect();

	// Field 3 is state (index 0 after `)`), so field 22 (starttime) is index
	// 19.
	let Start_Ticks = Rest.get(19)?.parse::<u64>().ok()?;

	let System = std::fs::read_to_string("/proc/stat").ok()?;

	let Boot_Seconds = System
		.lines()
		.find_map(|Line| Line.strip_prefix("btime "))
		.and_then(|Value| Value.trim().parse::<u64>().ok())?;

	// SAFETY: sysconf(_SC_CLK_TCK) is a pure system query with no pointers.
	let Ticks_Per_Second = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };

	let Ticks_Per_Second =
		if Ticks_Per_Second > 0 { Ticks_Per_Second as u64 } else { 100 };

	Some(
		Boot_Seconds.saturating_mul(1_000).saturating_add(
			Start_Ticks.saturating_mul(1_000) / Ticks_Per_Second,
		),
	)
}

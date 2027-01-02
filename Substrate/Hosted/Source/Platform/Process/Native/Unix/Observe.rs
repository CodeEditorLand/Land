//! # Hosted::Platform::Process::Native::Unix::Observe: read image, command line and creation time from /proc/<pid>

/// Reads image, command line and creation time from `/proc/<pid>`.
#[cfg(target_os = "linux")]
pub(in crate::Platform::Process) fn Fn(PID: u32) -> Observed {
	if PID == 0 {
		return Observed::Missing(PID);
	}

	let Root = format!("/proc/{PID}");

	let Image = std::fs::read_link(format!("{Root}/exe"))
		.ok()
		.map(|Path| Path.to_string_lossy().into_owned())
		.or_else(|| {
			std::fs::read_to_string(format!("{Root}/comm"))
				.ok()
				.map(|Text| Text.trim().to_string())
		});

	let Command_Line = std::fs::read(format!("{Root}/cmdline"))
		.ok()
		.map(|Bytes| {
			String::from_utf8_lossy(&Bytes)
				.replace('\0', " ")
				.trim()
				.to_string()
		})
		.filter(|Text| !Text.is_empty());

	let Created_At = super::Process_Created_At::Fn(PID);

	Observed { PID, Image, Command_Line, Created_At }
}

use crate::Platform::Process::Verify::Observed::Struct as Observed;

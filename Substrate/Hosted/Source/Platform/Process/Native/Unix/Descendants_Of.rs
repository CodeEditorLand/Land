//! # Hosted::Platform::Process::Native::Unix::Descendants_Of: descendant PIDs of a PID from /proc, or empty on non-Linux Unix

/// Descendant PIDs of `PID` on Linux, from `/proc/<pid>/stat` parent fields.
#[cfg(target_os = "linux")]
pub(in crate::Platform::Process) fn Fn(PID: u32) -> Vec<u32> {
	let mut Rows = Vec::new();

	if let Ok(Processes) = std::fs::read_dir("/proc") {
		for Process in Processes.flatten() {
			let Name = Process.file_name();

			let Some(Text) = Name.to_str() else {
				continue;
			};

			let Ok(Child) = Text.parse::<u32>() else {
				continue;
			};

			if let Ok(Stat) =
				std::fs::read_to_string(Process.path().join("stat"))
			{
				if let Some(Close) = Stat.rfind(')') {
					let Rest: Vec<&str> =
						Stat[Close + 1..].split_whitespace().collect();

					if let Some(Parent) =
						Rest.get(1).and_then(|Value| Value.parse::<u32>().ok())
					{
						Rows.push((Child, Parent));
					}
				}
			}
		}
	}

	super::super::Collect_Descendants::Fn(&Rows, PID)
}

/// Descendant PIDs are not enumerated on non-Linux Unix platforms.
#[cfg(all(unix, not(target_os = "linux")))]
pub(in crate::Platform::Process) fn Fn(PID: u32) -> Vec<u32> {
	let _ = PID;

	Vec::new()
}

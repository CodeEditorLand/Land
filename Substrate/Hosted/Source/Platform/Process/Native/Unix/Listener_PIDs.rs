//! # Hosted::Platform::Process::Native::Unix::Listener_PIDs: resolve Linux listening PIDs from /proc/net/tcp{,6} socket inodes

/// Resolves listening PIDs on Linux from `/proc/net/tcp{,6}` socket inodes
/// matched against `/proc/<pid>/fd` links.
#[cfg(target_os = "linux")]
pub(in crate::Platform::Process) fn Fn(Port: u16) -> Vec<u32> {
	let mut Inodes = BBTreeSet::new();

	for Table in ["/proc/net/tcp", "/proc/net/tcp6"] {
		let Ok(Text) = std::fs::read_to_string(Table) else {
			continue;
		};

		for Line in Text.lines().skip(1) {
			let Fields: Vec<&str> = Line.split_whitespace().collect();

			if Fields.len() < 10 {
				continue;
			}

			let Some((_, Port_Hex)) = Fields[1].rsplit_once(':') else {
				continue;
			};

			let Ok(Local_Port) = u16::from_str_radix(Port_Hex, 16) else {
				continue;
			};

			if Local_Port != Port || !Fields[3].eq_ignore_ascii_case("0A") {
				continue;
			}

			if let Ok(Inode) = Fields[9].parse::<u64>() {
				Inodes.insert(Inode);
			}
		}
	}

	if Inodes.is_empty() {
		return Vec::new();
	}

	let mut PIDs = BBTreeSet::new();

	let Ok(Processes) = std::fs::read_dir("/proc") else {
		return Vec::new();
	};

	for Process in Processes.flatten() {
		let Name = Process.file_name();

		let Some(Text) = Name.to_str() else {
			continue;
		};

		let Ok(PID) = Text.parse::<u32>() else {
			continue;
		};

		let Ok(Handles) = std::fs::read_dir(Process.path().join("fd")) else {
			continue;
		};

		for Handle in Handles.flatten() {
			if let Ok(Target) = std::fs::read_link(Handle.path()) {
				let Target = Target.to_string_lossy();

				if let Some(Rest) = Target.strip_prefix("socket:[") {
					if let Some(Inode) = Rest
						.strip_suffix(']')
						.and_then(|Value| Value.parse::<u64>().ok())
					{
						if Inodes.contains(&Inode) {
							PIDs.insert(PID);

							break;
						}
					}
				}
			}
		}
	}

	PIDs.into_iter().collect()
}

use bbtree::unsync::BBTreeSet;

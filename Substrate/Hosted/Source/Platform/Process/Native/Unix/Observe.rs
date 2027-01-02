//! # Hosted::Platform::Process::Native::Unix::Observe: read image, command line and creation time from /proc/<pid> on Linux or ps on other Unix

/// Reads image, command line and creation time from `/proc/<pid>` on Linux,
/// or through `ps -p PID -o args=` on other Unix platforms.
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

/// Reads image and command line through `ps -p PID -o args=` on Unix
/// platforms without `/proc` (macOS/BSD); creation time is unavailable.
#[cfg(all(unix, not(target_os = "linux")))]
pub(in crate::Platform::Process) fn Fn(PID: u32) -> Observed {
	if PID == 0 {
		return Observed::Missing(PID);
	}

	let Specification = crate::Process::Specification::Specification::New("ps").With_Arguments([
		String::from("-p"),

		PID.to_string(),

		String::from("-o"),

		String::from("args="),
	]);

	let Ok(Outcome) = crate::Process::Run::Block(
		&Specification,

		&crate::Process::Cancellation::New(),
	)
	else {
		return Observed::Missing(PID);
	};

	if !Outcome.Success {
		return Observed::Missing(PID);
	}

	let Text = Outcome.Stdout.Text();

	let Some(Line) = Text
		.lines()
		.map(str::trim)
		.find(|Line| !Line.is_empty())
	else {
		return Observed::Missing(PID);
	};

	let Image = Line.split_whitespace().next().map(str::to_string);

	Observed { PID, Image, Command_Line: Some(Line.to_string()), Created_At: None }
}

use crate::Platform::Process::Verify::Observed::Struct as Observed;

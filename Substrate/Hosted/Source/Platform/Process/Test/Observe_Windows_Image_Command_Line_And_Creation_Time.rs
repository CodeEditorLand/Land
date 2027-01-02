//! # Hosted::Platform::Process::Test::Observe_Windows_Image_Command_Line_And_Creation_Time: observe Windows image, command line and creation time

#[cfg(windows)]
#[test]
fn Fn() {
	let Marker = "Start-Sleep -Seconds 30";

	let mut Child = Windows_Sleep_Command(Marker);

	let PID = Child.id();

	let Observed = Observe(PID);

	assert!(
		Observed
			.Image
			.as_deref()
			.map(|Image| {
				Image.to_ascii_lowercase().ends_with("powershell.exe")
			})
			.unwrap_or(false),
		"image was {:?}",
		Observed.Image
	);

	assert!(
		Observed
			.Command_Line
			.as_deref()
			.map(|Line| Line.contains(Marker))
			.unwrap_or(false),
		"command line was {:?}",
		Observed.Command_Line
	);

	assert!(Observed.Created_At.is_some());

	let Bound =
		Current_Created_At().expect("current process creation time");

	let Expected = Expected {
		Image: String::from("PowerShell.EXE"),

		Command_Line_Fragments: vec![String::from(Marker)],

		Created_Before: Bound,
	};

	// The helper was created after this process, so it is never stale.
	assert_eq!(
		Classify(&Observed, &Expected, std::process::id(), true),
		Verdict::Newer_Than_Bound
	);

	let _ = Child.kill();

	let _ = Child.wait();
}

use crate::Platform::Process::Native::Current_Created_At::Fn as Current_Created_At;
use crate::Platform::Process::Native::Observe::Fn as Observe;
use crate::Platform::Process::Verify::Classify::Fn as Classify;
use crate::Platform::Process::Verify::Expected::Struct as Expected;
use crate::Platform::Process::Verify::Verdict::Enum as Verdict;

#[cfg(windows)]
use super::Windows_Sleep_Command::Fn as Windows_Sleep_Command;

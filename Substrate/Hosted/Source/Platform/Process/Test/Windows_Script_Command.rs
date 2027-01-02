//! # Hosted::Platform::Process::Test::Windows_Script_Command: spawn one hidden powershell helper

/// Spawns one hidden powershell helper running `Script`.
#[cfg(windows)]
pub(super) fn Fn(Script: &str) -> std::process::Child {
	std::process::Command::new("powershell")
		.args([
			"-NoProfile",
			"-NonInteractive",
			"-WindowStyle",
			"Hidden",
			"-Command",
			Script,
		])
		.stdin(std::process::Stdio::null())
		.stdout(std::process::Stdio::null())
		.stderr(std::process::Stdio::null())
		.spawn()
		.expect("spawn powershell helper")
}

//! # Hosted::Platform::Process::Test::Windows_Sleep_Command: spawn one sleeping powershell helper

/// Spawns one sleeping powershell helper carrying `Marker`.
#[cfg(windows)]
pub(super) fn Fn(Marker: &str) -> std::process::Child {
	super::Windows_Script_Command::Fn(&format!(
		"Start-Sleep -Seconds 30 # {Marker}"
	))
}

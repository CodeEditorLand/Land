//! # Hosted::Platform::Process::Test::Tree_Marker_Script: a powershell tree script whose outer shell starts a hidden grandchild and then sleeps

/// A powershell tree script: the outer shell starts a hidden grandchild and
/// then sleeps; `Marker` is kept in a trailing comment.
#[cfg(windows)]
pub(super) fn Fn(Marker: &str) -> String {
	format!(
		"$p = Start-Process -FilePath powershell -ArgumentList \
		 '-NoProfile','-NonInteractive','-Command','Start-Sleep -Seconds 60' \
		 -PassThru -WindowStyle Hidden; [Console]::Out.WriteLine($p.Id); \
		 Start-Sleep -Seconds 60 # {Marker}"
	)
}

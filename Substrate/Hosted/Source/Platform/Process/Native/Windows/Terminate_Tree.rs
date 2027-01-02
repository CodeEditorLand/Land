//! # Hosted::Platform::Process::Native::Windows::Terminate_Tree: terminate a PID and all of its descendants via TerminateProcess

/// Terminates `PID` and all of its descendants via `TerminateProcess`.
#[cfg(windows)]
pub(in crate::Platform::Process) fn Fn(PID: u32) -> usize {
	if PID == 0 || PID == std::process::id() {
		return 0;
	}

	let Descendants =
		crate::Platform::Process::Native::Collect_Descendants::Fn(
			&super::Process_Rows::Fn(),
			PID,
		);

	let mut Count = 0usize;

	// Descendants are collected root-first, so reverse order terminates leaves
	// before the processes that could respawn them; the root is terminated
	// last.
	for &Child in Descendants.iter().rev() {
		if super::Terminate_PID::Fn(Child) {
			Count += 1;
		}
	}

	if super::Terminate_PID::Fn(PID) {
		Count += 1;
	}

	Count
}

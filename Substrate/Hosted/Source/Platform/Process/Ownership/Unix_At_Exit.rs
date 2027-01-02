//! # Hosted::Platform::Process::Ownership::Unix_At_Exit: atexit callback registered by Install_Exit_Hook on Unix

/// `atexit` callback registered by `Install_Exit_Hook` on Unix.
#[cfg(unix)]
pub(super) extern "C" fn Fn() {
	let _ = super::Registry::Release_All::Fn();
}

//! # Hosted::Platform::Process::Ownership::Install_Exit_Hook: release owned leases before the previous panic hook runs and on Unix atexit

/// Chains the process panic hook and, on Unix, an `atexit` handler so owned
/// leases are released before the previous hook runs or the process exits.
/// Safe to call more than once; only the first call installs the hooks.
pub fn Fn() {
	static INSTALLED: Once = Once::new();

	INSTALLED.call_once(|| {
		let Previous = std::panic::take_hook();

		std::panic::set_hook(Box::new(move |Information| {
			let _ =
				crate::Platform::Process::Ownership::Registry::Release_All::Fn(
				);

			Previous(Information);
		}));

		#[cfg(unix)]
		{
			// SAFETY: the callback only drains a process-wide mutex and drops
			// owned leases; it is registered once and never unregistered.
			unsafe {
				libc::atexit(super::Unix_At_Exit::Fn);
			}
		}
	});
}

use std::sync::Once;

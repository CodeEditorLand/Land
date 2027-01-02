//! # Hosted::Platform::Process::Ownership::Registry::Release_All: drain and drop every named lease

/// Drains every lease and drops it outside the lock, terminating owned
/// children and leaving detached ones running. Returns the number of
/// leases released.
pub fn Fn() -> usize {
	let Taken = {
		let mut Guard = super::Lock::Fn();

		std::mem::take(&mut *Guard)
	};

	let Count = Taken.len();

	drop(Taken);

	Count
}

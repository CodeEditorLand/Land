//! # Hosted::Platform::Process::Ownership::Registry::Release: remove and drop the named lease

/// Removes and drops the named lease; returns whether one existed.
pub fn Fn(Name: &str) -> bool {
	let Taken = { super::Lock::Fn().remove(Name) };

	match Taken {
		Some(Lease) => {
			drop(Lease);

			true
		},

		None => false,
	}
}

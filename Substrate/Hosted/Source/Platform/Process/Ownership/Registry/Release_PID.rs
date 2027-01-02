//! # Hosted::Platform::Process::Ownership::Registry::Release_PID: remove and drop the named lease only while it still names the PID

/// Removes and drops the named lease only when it still names `PID`;
/// returns whether a matching lease existed.
pub fn Fn(Name: &str, PID: u32) -> bool {
	let Taken = {
		let mut Guard = super::Lock::Fn();

		if Guard.get(Name).map(super::super::Lease::Struct::PID) == Some(PID)
		{
			Guard.remove(Name)
		} else {
			None
		}
	};

	match Taken {
		Some(Lease) => {
			drop(Lease);

			true
		},

		None => false,
	}
}

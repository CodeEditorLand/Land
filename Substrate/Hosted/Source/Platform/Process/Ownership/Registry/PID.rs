//! # Hosted::Platform::Process::Ownership::Registry::PID: the PID of the lease held under a name

/// The PID of the lease held under `Name`.
pub fn Fn(Name: &str) -> Option<u32> {
	super::Lock::Fn().get(Name).map(super::super::Lease::Struct::PID)
}

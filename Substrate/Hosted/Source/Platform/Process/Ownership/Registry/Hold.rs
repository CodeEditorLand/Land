//! # Hosted::Platform::Process::Ownership::Registry::Hold: store a lease under a name, returning the previous one

/// Stores `Lease` under `Name`, returning the previous lease (dropping it
/// terminates the previous owned process).
pub fn Fn(Name: &str, Lease: Lease) -> Option<Lease> {
	super::Lock::Fn().insert(Name.to_string(), Lease)
}

use super::super::Lease::Struct as Lease;

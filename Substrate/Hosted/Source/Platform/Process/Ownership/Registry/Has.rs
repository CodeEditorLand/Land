//! # Hosted::Platform::Process::Ownership::Registry::Has: whether a lease is currently held under a name

/// Whether a lease is currently held under `Name`.
pub fn Fn(Name: &str) -> bool { super::Lock::Fn().contains_key(Name) }

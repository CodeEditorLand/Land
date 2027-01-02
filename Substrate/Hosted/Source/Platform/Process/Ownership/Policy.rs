//! # Hosted::Platform::Process::Ownership::Policy: how an owned process relates to its host lifetime

/// How an owned process relates to its host lifetime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// Killed with its whole tree when the lease is dropped or the host exits.
	Owned,

	/// Explicitly allowed to outlive the host; never signalled by this module.
	Detached,
}

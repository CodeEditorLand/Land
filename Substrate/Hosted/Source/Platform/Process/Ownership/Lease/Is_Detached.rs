//! # Hosted::Platform::Process::Ownership::Lease::Is_Detached: whether the lease allows the process to outlive the host

impl super::Struct {
	/// Whether this lease explicitly allows the process to outlive the host.
	pub fn Is_Detached(&self) -> bool {
		matches!(self.Policy, super::super::Policy::Enum::Detached)
	}
}

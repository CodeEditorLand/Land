//! # Hosted::Platform::Process::Verify::Verdict::Is_Stale: whether this verdict authorizes termination

impl super::Enum {
	/// Whether this verdict authorizes termination.
	pub fn Is_Stale(&self) -> bool { matches!(self, Self::Stale) }
}

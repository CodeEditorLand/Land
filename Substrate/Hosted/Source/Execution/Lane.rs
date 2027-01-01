//! # Hosted::Execution::Lane: typed execution admission lane
//!
//! ## Contract
//!
//! - `Enum { Interactive, Normal, Background }`: the closed set of admission
//!   lanes; `Interactive` carries direct user-facing work, `Normal` carries
//!   standard effect and IPC work, `Background` carries deferrable work.
//! - `Index` returns the lane's fixed slot `0..=2`; `Capacity` returns the
//!   lane's compiled default permit count from `Capacity::Base`.
//!
//! ## Limits
//!
//! - Carries no numeric scheduling rank: lane priority orders admission only.
//! - Product priority types map to these lanes in their owning Element; the
//!   domain-neutral substrate keeps no product dependency.

/// The admission lane of a bounded execution task.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ExecutionLane {

	/// Direct user-facing work; bounded by `Capacity::Interactive` (64).
	Interactive,

	/// Standard effect and IPC work; bounded by `Capacity::Normal` (128).
	Normal,

	/// Background or deferrable work; bounded by `Capacity::Background` (32).
	Background,
}

impl ExecutionLane {

	/// Fixed slot index of this lane in the registry.
	pub const fn Index(self) -> usize {
		match self {
			Self::Interactive => 0,

			Self::Normal => 1,

			Self::Background => 2,
		}
	}

	/// Compiled default permit count for this lane.
	pub fn Capacity(self) -> usize { super::Capacity::Base(self) }
}

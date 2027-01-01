//! # Reactor::Capability::Plan::Assemble: resolve requirements against availability
//!
//! ## Contract
//!
//! - `assemble(requirements, available)` MUST resolve every distinct capability
//!   deterministically, keep the first declared requirement for a duplicate
//!   capability, and never choose `Route::Native` when the capability is absent
//!   from `available`.
//!
//! ## Limits
//!
//! - Assembly clones the requirement list to sort it; plans are expected to be
//!   assembled once and reused.

impl super::Plan {
	/// Assemble a plan from requirements and the set of available capabilities.
	pub fn assemble(
		requirements: &[super::super::Requirement],

		available: &super::super::CapabilitySet,
	) -> Self {
		let mut ordered = requirements.to_vec();

		ordered.sort_by(|left, right| left.capability.cmp(&right.capability));

		let mut resolutions: Vec<super::super::Resolution> =
			Vec::with_capacity(ordered.len());

		for requirement in ordered {
			if resolutions
				.last()
				.is_some_and(|last| last.capability == requirement.capability)
			{
				continue;
			}

			let route = super::super::Route::Resolve(
				available.contains(requirement.capability),
				requirement.fallback,
			);

			resolutions.push(super::super::Resolution {
				capability: requirement.capability,

				fallback: requirement.fallback,

				route,
			});
		}

		Self { resolutions }
	}
}

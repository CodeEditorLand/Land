//! # Reactor::Capability::Plan::Coverage: summarize plan coverage
//!
//! ## Contract
//!
//! - `coverage(&self) -> Coverage` MUST count each route exactly once, derive
//!   `missing = total - available` and `fallback = legacy + degraded`, and list
//!   every non-native capability id in ascending order.
//!
//! ## Limits
//!
//! - Allocates one `Vec` for the missing capability ids; callers that only need
//!   one route should call `resolve`.

impl super::Plan {
	/// Summarize how this plan covers its requirements.
	pub fn coverage(&self) -> super::super::Coverage {
		let mut available = Carrier::ContainerCount::Zero();

		let mut legacy = Carrier::ContainerCount::Zero();

		let mut degraded = Carrier::ContainerCount::Zero();

		let mut unavailable = Carrier::ContainerCount::Zero();

		let mut missing_capabilities = Vec::new();

		for resolution in &self.resolutions {
			match resolution.route {
				super::super::Route::Native => {
					available += Carrier::ContainerCount::One()
				},

				super::super::Route::Legacy => {
					legacy += Carrier::ContainerCount::One();

					missing_capabilities.push(resolution.capability);
				},

				super::super::Route::Degraded => {
					degraded += Carrier::ContainerCount::One();

					missing_capabilities.push(resolution.capability);
				},

				super::super::Route::Unavailable => {
					unavailable += Carrier::ContainerCount::One();

					missing_capabilities.push(resolution.capability);
				},
			}
		}

		let total = Carrier::ContainerCount::New(self.resolutions.len() as u64);

		super::super::Coverage {
			total,

			available,

			missing: total.Saturating_Sub(available),

			fallback: legacy + degraded,

			legacy,

			degraded,

			unavailable,

			missing_capabilities,
		}
	}
}

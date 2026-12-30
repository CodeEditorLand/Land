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
		let mut available = 0usize;

		let mut legacy = 0usize;

		let mut degraded = 0usize;

		let mut unavailable = 0usize;

		let mut missing_capabilities = Vec::new();

		for resolution in &self.resolutions {
			match resolution.route {
				super::super::Route::Native => available += 1,

				super::super::Route::Legacy => {
					legacy += 1;

					missing_capabilities.push(resolution.capability);
				},

				super::super::Route::Degraded => {
					degraded += 1;

					missing_capabilities.push(resolution.capability);
				},

				super::super::Route::Unavailable => {
					unavailable += 1;

					missing_capabilities.push(resolution.capability);
				},
			}
		}

		let total = self.resolutions.len();

		super::super::Coverage {
			total,

			available,

			missing:total - available,

			fallback:legacy + degraded,

			legacy,

			degraded,

			unavailable,

			missing_capabilities,
		}
	}
}

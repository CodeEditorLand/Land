//! # Reactor::Coverage::CoveragePlan: a policy resolved against available implementations
//!
//! ## Contract
//!
//! - `new(policy, available)` MUST sort and deduplicate `available` and keep
//!   the policy unchanged.
//! - `has_implementation(id)` MUST binary-search the sorted availability list.
//! - `classify(method, flags)` MUST classify through the policy, then choose
//!   the first decision in the winning rule's chain whose implementation is
//!   available. The primary decision checks `rule.requires` when set, otherwise
//!   its default implementation id; each fallback decision checks its own
//!   default id. An exhausted chain MUST resolve to `Unavailable`.
//! - When no rule matches, the policy fallback is used if available and
//!   otherwise resolves to `Unavailable`.
//! - `report(samples)` MUST count each sample's final decision, list the
//!   methods whose final decision is `Unavailable` in sample order, and report
//!   the gap count.
//! - Classification MUST never panic and MUST never return an unavailable
//!   implementation's decision.
//!
//! ## Limits
//!
//! - The plan owns no implementations; callers execute the returned decision.
//! - Availability is a fixed list of ids; it is not refreshed after assembly.
//! - Reporting covers the supplied samples only, not the whole rule table.

/// A policy together with the implementation ids that are available at runtime.
#[derive(Clone, Debug)]
pub struct CoveragePlan {

	/// The classification policy.
	policy:Policy,

	/// Sorted, duplicate-free implementation ids that are available.
	available:Vec<&'static str>,
}

impl CoveragePlan {

	/// Assemble a plan from a policy and the available implementation ids.
	pub fn new(policy:Policy, available:&[&'static str]) -> Self {
		let mut sorted = available.to_vec();

		sorted.sort_unstable();

		sorted.dedup();

		Self { policy, available:sorted }
	}

	/// Assemble a plan directly from rules, a fallback and available ids.
	pub fn from_rules(
		rules:Vec<Rule>,

		fallback:Decision,

		available:&[&'static str],
	) -> Self {
		Self::new(Policy::new(rules, fallback), available)
	}

	/// The underlying classification policy.
	pub fn policy(&self) -> &Policy { &self.policy }

	/// The sorted, duplicate-free available implementation ids.
	pub fn available(&self) -> &[&'static str] { &self.available }

	/// Whether `implementation` is available.
	pub fn has_implementation(&self, implementation:&str) -> bool {
		self.available.binary_search(&implementation).is_ok()
	}

	/// Whether a candidate decision's implementation is available.
	fn available_for(
		&self,

		required:Option<&'static str>,

		decision:Decision,
	) -> bool {
		match required {
			Some(implementation) => self.has_implementation(implementation),

			None => {
				match decision.required_implementation() {
					Some(implementation) => {
						self.has_implementation(implementation)
					},

					None => true,
				}
			},
		}
	}

	/// Classify `method` under `flags`, applying availability fallbacks.
	pub fn classify(&self, method:&str, flags:Flags) -> Classification {
		match self.policy.winning_rule(method, flags) {
			Some((_, rule)) => {
				let mut candidates = rule.chain();

				let Some(primary) = candidates.next() else {
					return Classification::fallback(
						rule.decision,

						Decision::Unavailable,

						rule.reason,

						rule.confidence,
					);
				};

				if self.available_for(rule.requires, primary) {
					return Classification::direct(
						primary,

						rule.reason,

						rule.confidence,
					);
				}

				for candidate in candidates {
					if self.available_for(None, candidate) {
						return Classification::fallback(
							primary,

							candidate,

							rule.reason,

							rule.confidence,
						);
					}
				}

				Classification::fallback(
					primary,

					Decision::Unavailable,

					rule.reason,

					rule.confidence,
				)
			},

			None => {
				let fallback = self.policy.fallback;

				match self.available_for(None, fallback) {
					true => {
						Classification::direct(
							fallback,

							self.policy.fallback_reason,

							self.policy.fallback_confidence,
						)
					},

					false => {
						Classification::fallback(
							fallback,

							Decision::Unavailable,

							self.policy.fallback_reason,

							self.policy.fallback_confidence,
						)
					},
				}
			},
		}
	}

	/// Classify every `(method, flags)` sample and summarize the coverage.
	pub fn report(&self, samples:&[(&str, Flags)]) -> CoverageReport {
		let mut counts = RouteCounts::default();

		let mut missing = Vec::new();

		for (method, flags) in samples {
			let classification = self.classify(method, *flags);

			counts.increment(classification.decision);

			if classification.decision == Decision::Unavailable {
				missing.push((*method).to_string());
			}
		}

		CoverageReport::new(counts, missing)
	}

	/// Whether `method` classifies as `Unavailable` under `flags`.
	pub fn is_unavailable(&self, method:&str, flags:Flags) -> bool {
		self.classify(method, flags).decision == Decision::Unavailable
	}
}

use super::{
	Classification,
	CoverageReport,
	Decision,
	Flags,
	Policy,
	RouteCounts,
	Rule,
};

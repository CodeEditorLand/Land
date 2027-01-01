//! # Reactor::Coverage::Policy: an ordered rule table with deterministic priority
//!
//! ## Contract
//!
//! - `Policy::new(rules, fallback)` MUST keep rules in declaration order and
//!   use `fallback` when no rule matches.
//! - `winning_rule(method, flags)` MUST pick the matching rule with the highest
//!   `(tier, specificity)`; a later rule replaces the current winner only when
//!   it is strictly higher, so an earlier declared rule wins a tie.
//! - `classify(method, flags)` MUST return the winning rule's primary decision
//!   with its reason and confidence, or the policy fallback when no rule
//!   matches.
//! - Priority MUST be: exact > namespace/prefix (longest match wins) > suffix
//!   (longest match wins) > predicate > fallback.
//!
//! ## Limits
//!
//! - `Policy` knows nothing about availability; `CoveragePlan` applies the
//!   fallback chain when an implementation is missing.
//! - A policy is an immutable in-process value; classification is a linear scan
//!   over its rules.

/// An ordered rule table with a declared fallback.
#[derive(Clone, Debug)]
pub struct Policy {
	/// Rules in declaration order.
	rules: Vec<Rule>,

	/// Decision used when no rule matches.
	pub(crate) fallback: Decision,

	/// Why the fallback declares its route.
	pub(crate) fallback_reason: &'static str,

	/// How sure the fallback is.
	pub(crate) fallback_confidence: Confidence,
}

impl Policy {
	/// Build a policy with `rules` and a fallback decision.
	pub fn new(rules: Vec<Rule>, fallback: Decision) -> Self {
		Self {
			rules,

			fallback,

			fallback_reason: "no rule matched",

			fallback_confidence: Confidence::Speculative,
		}
	}

	/// Set the static reason reported when the fallback is used.
	pub fn with_fallback_reason(mut self, reason: &'static str) -> Self {
		self.fallback_reason = reason;

		self
	}

	/// Set the confidence reported when the fallback is used.
	pub fn with_fallback_confidence(mut self, confidence: Confidence) -> Self {
		self.fallback_confidence = confidence;

		self
	}

	/// The rules in declaration order.
	pub fn rules(&self) -> &[Rule] { &self.rules }

	/// The decision used when no rule matches.
	pub fn fallback(&self) -> Decision { self.fallback }

	/// The number of declared rules.
	pub fn len(&self) -> usize { self.rules.len() }

	/// Whether the policy declares no rules.
	pub fn is_empty(&self) -> bool { self.rules.is_empty() }

	/// The highest-priority matching rule and its index in declaration order.
	pub fn winning_rule(
		&self,

		method: &str,

		flags: Flags,
	) -> Option<(usize, &Rule)> {
		let mut best: Option<(usize, &Rule, (u8, u16))> = None;

		for (index, rule) in self.rules.iter().enumerate() {
			let Some(priority) = rule.priority(method, flags) else {
				continue;
			};

			let better = match best {
				None => true,

				Some((_, _, current)) => {
					priority.0 > current.0
						|| (priority.0 == current.0 && priority.1 > current.1)
				},
			};

			if better {
				best = Some((index, rule, priority));
			}
		}

		best.map(|(index, rule, _)| (index, rule))
	}

	/// Classify `method` under `flags` without consulting availability.
	pub fn classify(&self, method: &str, flags: Flags) -> Classification {
		match self.winning_rule(method, flags) {
			Some((_, rule)) => {
				Classification::direct(
					rule.decision,
					rule.reason,
					rule.confidence,
				)
			},

			None => {
				Classification::direct(
					self.fallback,
					self.fallback_reason,
					self.fallback_confidence,
				)
			},
		}
	}
}

use super::{Classification, Confidence, Decision, Flags, Rule};

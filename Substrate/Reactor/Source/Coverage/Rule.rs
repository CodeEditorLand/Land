//! # Reactor::Coverage::Rule: one classification rule and its fallback chain
//!
//! ## Contract
//!
//! - A rule pairs a `RuleKind` with its primary `Decision`, a static `reason`,
//!   a `Confidence`, an optional required implementation id and an optional
//!   required flag mask.
//! - `requires(id)` MUST attach an implementation id to the primary decision
//!   only; fallback decisions use their own default implementation id.
//! - `requiring(flags)` MUST make the rule match only when the supplied flags
//!   contain every bit of `flags`.
//! - `or(decision)` MUST append a fallback decision in declaration order.
//! - `chain` MUST yield the primary decision followed by every fallback.
//!
//! ## Limits
//!
//! - A rule never executes anything; it only names a route and its reason.
//! - `reason` is a static string; dynamic detail belongs to the caller.

/// One classification rule and the fallback decisions it declares.
#[derive(Clone, Debug)]
pub struct Rule {
	/// How the rule matches a method name.
	pub kind: RuleKind,

	/// The primary route the rule asks for.
	pub decision: Decision,

	/// Why the rule declares this route.
	pub reason: &'static str,

	/// How sure the rule is about the route.
	pub confidence: Confidence,

	/// Implementation id required by the primary decision, if any.
	pub requires: Option<&'static str>,

	/// Flags that must all be set for the rule to match.
	pub required_flags: Flags,

	/// Fallback decisions tried in order when an implementation is missing.
	pub fallbacks: Vec<Decision>,
}

impl Rule {
	/// Build a rule with `Certain` confidence, no requirement and no fallback.
	pub fn new(
		kind: RuleKind,

		decision: Decision,

		reason: &'static str,
	) -> Self {
		Self {
			kind,

			decision,

			reason,

			confidence: Confidence::Certain,

			requires: None,

			required_flags: Flags::EMPTY,

			fallbacks: Vec::new(),
		}
	}

	/// Build an exact-match rule.
	pub fn exact(
		method: &'static str,

		decision: Decision,

		reason: &'static str,
	) -> Self {
		Self::new(RuleKind::Exact(method), decision, reason)
	}

	/// Build a namespace-match rule.
	pub fn namespace(
		namespace: &'static str,

		decision: Decision,

		reason: &'static str,
	) -> Self {
		Self::new(RuleKind::Namespace(namespace), decision, reason)
	}

	/// Build a prefix-match rule.
	pub fn prefix(
		prefix: &'static str,

		decision: Decision,

		reason: &'static str,
	) -> Self {
		Self::new(RuleKind::Prefix(prefix), decision, reason)
	}

	/// Build a suffix-match rule.
	pub fn suffix(
		suffix: &'static str,

		decision: Decision,

		reason: &'static str,
	) -> Self {
		Self::new(RuleKind::Suffix(suffix), decision, reason)
	}

	/// Build a predicate-match rule.
	pub fn predicate(
		predicate: fn(&str, Flags) -> bool,

		decision: Decision,

		reason: &'static str,
	) -> Self {
		Self::new(RuleKind::Predicate(predicate), decision, reason)
	}

	/// Set the rule's confidence.
	pub fn with_confidence(mut self, confidence: Confidence) -> Self {
		self.confidence = confidence;

		self
	}

	/// Require `implementation` for the primary decision.
	pub fn requires(mut self, implementation: &'static str) -> Self {
		self.requires = Some(implementation);

		self
	}

	/// Require every bit of `flags` for the rule to match.
	pub fn requiring(mut self, flags: Flags) -> Self {
		self.required_flags = flags;

		self
	}

	/// Append one fallback decision.
	pub fn or(mut self, fallback: Decision) -> Self {
		self.fallbacks.push(fallback);

		self
	}

	/// The match specificity when the rule applies to `method` and `flags`.
	pub fn matches(&self, method: &str, flags: Flags) -> Option<u16> {
		if !self.required_flags.is_empty()
			&& !flags.contains(self.required_flags)
		{
			return None;
		}

		self.kind.matches(method, flags)
	}

	/// The `(tier, specificity)` priority when the rule applies.
	pub fn priority(&self, method: &str, flags: Flags) -> Option<(u8, u16)> {
		self.matches(method, flags)
			.map(|specificity| (self.kind.tier(), specificity))
	}

	/// The primary decision followed by every declared fallback.
	pub fn chain(&self) -> impl Iterator<Item = Decision> + '_ {
		std::iter::once(self.decision).chain(self.fallbacks.iter().copied())
	}
}

use super::{Confidence, Decision, Flags, RuleKind};

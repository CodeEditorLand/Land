//! # Reactor::Conformance::Report: suite aggregation, certificates and fidelity

use bbtree::unsync::BBTreeMap;

use crate::Routing::Fidelity;
use super::{Certificate, OracleKind, Suite, Verdict};

/// One suite's contribution to a `(endpoint, family)` certificate.
struct Aggregate {
	/// Canonical endpoint spelling of the group: the lexicographically
	/// smallest raw spelling that contributed a check.
	endpoint: String,

	/// Canonical family spelling of the group: the lexicographically smallest
	/// raw spelling that contributed a check.
	family: String,

	/// Contributing suite names, kept unique.
	suites: Vec<String>,

	/// `Behavioural` as soon as one contributing suite is behavioural.
	oracle: OracleKind,

	/// Total checks aggregated.
	checks: usize,

	/// Passing checks aggregated.
	passed: usize,

	/// Failing checks aggregated.
	failed: usize,

	/// Checks with no oracle aggregated.
	unsupported: usize,

	/// Checks with no implementation or route aggregated.
	gaps: usize,
}

/// A collection of conformance suites that yields certificates and fidelity.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
	/// Suites in the order they were added.
	pub suites: Vec<Suite>,
}

impl Report {
	/// Build a report from suites.
	pub fn new(suites: Vec<Suite>) -> Self { Self { suites } }

	/// Suites in report order.
	pub fn suites(&self) -> &[Suite] { &self.suites }

	/// Whether the report has no suites.
	pub fn is_empty(&self) -> bool { self.suites.is_empty() }

	/// Total checks across every suite.
	pub fn total_checks(&self) -> usize {
		self.suites.iter().map(Suite::len).sum()
	}

	/// Passing checks across every suite.
	pub fn passed(&self) -> usize {
		self.suites.iter().map(Suite::passed).sum()
	}

	/// Failing checks across every suite.
	pub fn failed(&self) -> usize {
		self.suites.iter().map(Suite::failed).sum()
	}

	/// Checks with no oracle across every suite.
	pub fn unsupported(&self) -> usize {
		self.suites.iter().map(Suite::unsupported).sum()
	}

	/// Checks with no implementation or route across every suite.
	pub fn gaps(&self) -> usize { self.suites.iter().map(Suite::gaps).sum() }

	/// Whether the report as a whole earns `Exact`: at least one suite, at
	/// least one behavioural suite, every suite non-empty and every check
	/// passed. A structural failure or an empty suite blocks it; structural
	/// suites alone never grant it.
	pub fn is_exact(&self) -> bool {
		!self.suites.is_empty()
			&& self.suites.iter().any(Suite::is_behavioural)
			&& self
				.suites
				.iter()
				.all(|suite| !suite.is_empty() && suite.is_exact())
	}

	/// Report-level fidelity: `Exact` only when `is_exact`, else
	/// `Unverified`.
	pub fn fidelity(&self) -> Fidelity {
		if self.is_exact() { Fidelity::Exact } else { Fidelity::Unverified }
	}

	/// Certificates aggregated per `(endpoint, family)` across every suite,
	/// sorted ascending by `endpoint` then `family`.
	///
	/// `(endpoint, family)` identity is ASCII case-insensitive: spellings that
	/// differ only in ASCII letter case certify one canonical group, and every
	/// check of every spelling is summed into that group so distinct routes
	/// stay counted. The group reports the lexicographically smallest raw
	/// endpoint and family spelling among its checks.
	pub fn certificates(&self) -> Vec<Certificate> {
		let mut Aggregates: BBTreeMap<(String, String), Aggregate> =
			BBTreeMap::new();

		for suite in &self.suites {
			for check in &suite.checks {
				let Key = (
					check.endpoint.to_ascii_lowercase(),
					check.family.to_ascii_lowercase(),
				);

				let Aggregate = Aggregates.entry(Key).or_insert_with(|| {
					Aggregate {
						endpoint: check.endpoint.clone(),
						family: check.family.clone(),
						suites: Vec::new(),
						oracle: OracleKind::Structural,
						checks: 0,
						passed: 0,
						failed: 0,
						unsupported: 0,
						gaps: 0,
					}
				});

				if check.endpoint < Aggregate.endpoint {
					Aggregate.endpoint = check.endpoint.clone();
				}

				if check.family < Aggregate.family {
					Aggregate.family = check.family.clone();
				}

				if suite.is_behavioural() {
					Aggregate.oracle = OracleKind::Behavioural;
				}

				if !Aggregate.suites.iter().any(|name| name == &suite.name) {
					Aggregate.suites.push(suite.name.clone());
				}

				Aggregate.checks += 1;

				match &check.verdict {
					Verdict::Passed => Aggregate.passed += 1,

					Verdict::Failed(_) => Aggregate.failed += 1,

					Verdict::Unsupported(_) => Aggregate.unsupported += 1,

					Verdict::Gap(_) => Aggregate.gaps += 1,
				}
			}
		}

		let mut Rows: Vec<(String, String, Aggregate)> = Aggregates
			.into_iter()
			.map(|(_, Aggregate)| {
				(
					Aggregate.endpoint.clone(),
					Aggregate.family.clone(),
					Aggregate,
				)
			})
			.collect();

		Rows.sort_by(|Left, Right| {
			Left.0.cmp(&Right.0).then_with(|| Left.1.cmp(&Right.1))
		});

		Rows.into_iter()
			.map(|(endpoint, family, Aggregate)| {
				let mut Suites = Aggregate.suites;

				Suites.sort();

				Certificate {
					endpoint,
					family,
					suite: Suites.join(", "),
					oracle: Aggregate.oracle,
					checks: Aggregate.checks,
					passed: Aggregate.passed,
					failed: Aggregate.failed,
					unsupported: Aggregate.unsupported,
					gaps: Aggregate.gaps,
				}
			})
			.collect()
	}

	/// Certificates whose family equals `family` under ASCII case-insensitive
	/// comparison, sorted like `certificates()`.
	pub fn certificates_for_family(&self, family: &str) -> Vec<Certificate> {
		self.certificates()
			.into_iter()
			.filter(|certificate| {
				certificate.family.eq_ignore_ascii_case(family)
			})
			.collect()
	}

	/// Fidelity earned by one endpoint across every family, matching `endpoint`
	/// ASCII case-insensitively: `Exact` only when at least one check covers
	/// the endpoint, every check for it passed, and at least one behavioural
	/// suite covers it; otherwise `Unverified`.
	pub fn fidelity_for(&self, endpoint: &str) -> Fidelity {
		let mut Checks = 0usize;

		let mut All_Passed = true;

		let mut Behavioural = false;

		for suite in &self.suites {
			for check in &suite.checks {
				if !check.endpoint.eq_ignore_ascii_case(endpoint) {
					continue;
				}

				Checks += 1;

				if !check.is_passed() {
					All_Passed = false;
				}

				if suite.is_behavioural() {
					Behavioural = true;
				}
			}
		}

		if Checks > 0 && All_Passed && Behavioural {
			Fidelity::Exact
		} else {
			Fidelity::Unverified
		}
	}

	/// First suite with the exact `name`, if any.
	pub fn suite(&self, name: &str) -> Option<&Suite> {
		self.suites.iter().find(|suite| suite.name == name)
	}

	/// Append every suite from `suites`.
	pub fn extend(&mut self, suites: impl IntoIterator<Item = Suite>) {
		self.suites.extend(suites);
	}

	/// Append every suite of `other` to this report.
	pub fn merge(mut self, other: Self) -> Self {
		self.suites.extend(other.suites);

		self
	}
}

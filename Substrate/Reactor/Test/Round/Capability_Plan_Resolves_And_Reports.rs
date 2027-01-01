//! # Reactor::Test::Round::Capability_Plan_Resolves_And_Reports: capability plans, fallbacks and coverage

use std::sync::LazyLock;

use bbtree::unsync::BBTreeSet;

use Reactor::Capability::{
	Capability,
	CapabilitySet,
	Fallback,
	Plan,
	Requirement,
	Route,
};

static DEFAULT_PLAN:LazyLock<Plan> = LazyLock::new(|| {
	let alpha = Capability::new("alpha");

	let beta = Capability::new("beta");

	Plan::assemble(
		&[Requirement::Legacy(alpha), Requirement::Degraded(beta)],

		&CapabilitySet::from(&[alpha][..]),
	)
});

#[test]
fn Fn() {

	let alpha = Capability::new("alpha");

	let beta = Capability::new("beta");

	let gamma = Capability::new("gamma");

	let delta = Capability::new("delta");

	let unknown = Capability::new("unknown");

	// Capability ids are cheap, ordered wrappers around their text.
	assert_eq!(alpha.as_str(), "alpha");

	assert_eq!(alpha.to_string(), "alpha");

	assert_eq!(Capability::from("alpha"), alpha);

	assert!(alpha < beta);

	// CapabilitySet keeps ids sorted and duplicate-free.
	let mut set = CapabilitySet::new();

	assert!(set.is_empty());

	assert_eq!(set.len(), 0);

	assert!(set.insert(gamma));

	assert!(set.insert(alpha));

	assert!(set.insert(beta));

	assert!(!set.insert(alpha));

	assert_eq!(set.len(), 3);

	assert_eq!(set.as_slice(), &[alpha, beta, gamma]);

	assert_eq!(set.iter().collect::<Vec<_>>(), vec![alpha, beta, gamma]);

	assert!(set.contains(beta));

	assert!(!set.contains(delta));

	assert!(set.remove(beta));

	assert!(!set.remove(beta));

	assert_eq!(set.iter().collect::<Vec<_>>(), vec![alpha, gamma]);

	assert_eq!(
		CapabilitySet::from(&[gamma, alpha, gamma][..])
			.iter()
			.collect::<Vec<_>>(),

		vec![alpha, gamma]
	);

	let collected:CapabilitySet = [delta, alpha, delta].into_iter().collect();

	assert_eq!(collected.as_slice(), &[alpha, delta]);

	let hashed:BBTreeSet<Capability> = [gamma, alpha].into_iter().collect();

	assert!(hashed.contains(&alpha));

	// Route::Resolve maps availability and fallback policy.
	assert_eq!(Route::Resolve(true, Fallback::Legacy), Route::Native);

	assert_eq!(Route::Resolve(true, Fallback::Degraded), Route::Native);

	assert_eq!(Route::Resolve(true, Fallback::Unavailable), Route::Native);

	assert_eq!(Route::Resolve(false, Fallback::Legacy), Route::Legacy);

	assert_eq!(Route::Resolve(false, Fallback::Degraded), Route::Degraded);

	assert_eq!(
		Route::Resolve(false, Fallback::Unavailable),

		Route::Unavailable
	);

	let requirements = [
		Requirement::Legacy(alpha),

		Requirement::Degraded(beta),

		Requirement::Unavailable(gamma),

		Requirement::new(delta, Fallback::Legacy),
	];

	let all = CapabilitySet::from(&[alpha, beta, gamma, delta][..]);

	// Every capability present -> every requirement is native.
	let complete = Plan::assemble(&requirements, &all);

	assert_eq!(complete.len(), 4);

	assert!(!complete.is_empty());

	assert_eq!(
		complete
			.resolutions()
			.iter()
			.map(|resolution| resolution.capability)
			.collect::<Vec<_>>(),

		vec![alpha, beta, delta, gamma]
	);

	for requirement in &requirements {
		assert_eq!(
			complete.resolve(requirement.capability),

			Some(Route::Native)
		);
	}

	let coverage = complete.coverage();

	assert_eq!(coverage.total.Value(), 4);

	assert_eq!(coverage.available.Value(), 4);

	assert_eq!(coverage.missing.Value(), 0);

	assert_eq!(coverage.fallback.Value(), 0);

	assert_eq!(coverage.legacy.Value(), 0);

	assert_eq!(coverage.degraded.Value(), 0);

	assert_eq!(coverage.unavailable.Value(), 0);

	assert!(coverage.missing_capabilities.is_empty());

	assert!(coverage.is_complete());

	// Remove beta -> only beta adjusts to its declared degraded route.
	let mut without_beta = all.clone();

	assert!(without_beta.remove(beta));

	let adjusted = Plan::assemble(&requirements, &without_beta);

	assert_eq!(adjusted.resolve(alpha), Some(Route::Native));

	assert_eq!(adjusted.resolve(beta), Some(Route::Degraded));

	assert_eq!(adjusted.resolve(gamma), Some(Route::Native));

	assert_eq!(adjusted.resolve(delta), Some(Route::Native));

	assert_eq!(adjusted.resolve(unknown), None);

	assert!(adjusted.resolution(unknown).is_none());

	let coverage = adjusted.coverage();

	assert_eq!(coverage.total.Value(), 4);

	assert_eq!(coverage.available.Value(), 3);

	assert_eq!(coverage.missing.Value(), 1);

	assert_eq!(coverage.fallback.Value(), 1);

	assert_eq!(coverage.legacy.Value(), 0);

	assert_eq!(coverage.degraded.Value(), 1);

	assert_eq!(coverage.unavailable.Value(), 0);

	assert_eq!(coverage.missing_capabilities, vec![beta]);

	assert!(!coverage.is_complete());

	let resolution = adjusted.resolution(beta).unwrap();

	assert_eq!(resolution.fallback, Fallback::Degraded);

	assert_eq!(resolution.route, Route::Degraded);

	// Remove alpha, beta and gamma -> one route per declared fallback.
	let only_delta = CapabilitySet::from(&[delta][..]);

	let degraded = Plan::assemble(&requirements, &only_delta);

	assert_eq!(degraded.resolve(alpha), Some(Route::Legacy));

	assert_eq!(degraded.resolve(beta), Some(Route::Degraded));

	assert_eq!(degraded.resolve(gamma), Some(Route::Unavailable));

	assert_eq!(degraded.resolve(delta), Some(Route::Native));

	let coverage = degraded.coverage();

	assert_eq!(coverage.total.Value(), 4);

	assert_eq!(coverage.available.Value(), 1);

	assert_eq!(coverage.missing.Value(), 3);

	assert_eq!(coverage.fallback.Value(), 2);

	assert_eq!(coverage.legacy.Value(), 1);

	assert_eq!(coverage.degraded.Value(), 1);

	assert_eq!(coverage.unavailable.Value(), 1);

	assert_eq!(coverage.missing_capabilities, vec![alpha, beta, gamma]);

	// No capability present -> every requirement follows its fallback.
	let none_available = Plan::assemble(&requirements, &CapabilitySet::new());

	assert_eq!(none_available.resolve(alpha), Some(Route::Legacy));

	assert_eq!(none_available.resolve(beta), Some(Route::Degraded));

	assert_eq!(none_available.resolve(gamma), Some(Route::Unavailable));

	assert_eq!(none_available.resolve(delta), Some(Route::Legacy));

	let coverage = none_available.coverage();

	assert_eq!(coverage.total.Value(), 4);

	assert_eq!(coverage.available.Value(), 0);

	assert_eq!(coverage.missing.Value(), 4);

	assert_eq!(coverage.fallback.Value(), 3);

	assert_eq!(coverage.legacy.Value(), 2);

	assert_eq!(coverage.degraded.Value(), 1);

	assert_eq!(coverage.unavailable.Value(), 1);

	assert_eq!(coverage.missing_capabilities, vec![alpha, beta, delta, gamma]);

	// Assembly is deterministic regardless of requirement order.
	let reversed:Vec<Requirement> =
		requirements.iter().rev().copied().collect();

	assert_eq!(Plan::assemble(&reversed, &without_beta), adjusted);

	// A duplicate capability keeps the first declared fallback policy.
	let duplicate_first =
		[Requirement::Unavailable(alpha), Requirement::Legacy(alpha)];

	let duplicate_plan =
		Plan::assemble(&duplicate_first, &CapabilitySet::new());

	assert_eq!(duplicate_plan.len(), 1);

	assert_eq!(duplicate_plan.resolve(alpha), Some(Route::Unavailable));

	assert_eq!(
		Plan::assemble(
			&[Requirement::Legacy(alpha), Requirement::Unavailable(alpha)],

			&CapabilitySet::new()
		)
		.resolve(alpha),

		Some(Route::Legacy)
	);

	// An empty plan resolves nothing and reports zero coverage.
	let empty = Plan::default();

	assert!(empty.is_empty());

	assert_eq!(empty.len(), 0);

	assert_eq!(empty.resolve(alpha), None);

	assert_eq!(empty.resolutions(), &[]);

	let coverage = empty.coverage();

	assert_eq!(coverage, Reactor::Capability::Coverage::default());

	assert!(coverage.is_complete());

	assert_eq!(Plan::assemble(&[], &all), empty);

	// A static default plan is assembled once from compiled-in availability.
	assert_eq!(
		DEFAULT_PLAN.resolve(Capability::new("alpha")),

		Some(Route::Native)
	);

	assert_eq!(
		DEFAULT_PLAN.resolve(Capability::new("beta")),

		Some(Route::Degraded)
	);

	let first:&'static Plan = &DEFAULT_PLAN;

	let second:&'static Plan = &DEFAULT_PLAN;

	assert!(std::ptr::eq(first, second));
}

//! # Reactor::Test::Round::Coverage_Classifies_And_Bounds: route priority, adaptive fallback, reports and bounded gaps
//!
//! ## Contract
//!
//! - `Policy` MUST rank exact above namespace/prefix (longest match wins) above
//!   suffix (longest match wins) above predicate above fallback, and an earlier
//!   rule MUST win a tie.
//! - `Rule::requiring` MUST make a rule apply only when the supplied flags
//!   contain the required bits.
//! - `CoveragePlan` MUST fall through a rule's declared chain when an
//!   implementation id is missing, and finally to `Unavailable`.
//! - `CoverageReport` MUST count samples per route and list unavailable
//!   methods.
//! - `GapRing` MUST retain at most its capacity, count repeats, evict oldest,
//!   keep cumulative totals across `clear`, handle zero capacity and be safe
//!   across threads.
//!
//! ## Limits
//!
//! - Pure in-process classification and registry behavior only; no handler
//!   execution or payload decoding is covered.

#[test]
fn Policy_Priority_Is_Deterministic() {

	use Reactor::Coverage::{Confidence, Decision, Flags, Policy, Rule};

	let policy = Policy::new(
		vec![
			Rule::exact("language:provideHover", Decision::Native, "exact"),

			Rule::prefix("language:", Decision::Delegate, "prefix-language"),

			Rule::namespace(
				"language",

				Decision::Generic,

				"namespace-language",
			),

			Rule::suffix("Hover", Decision::DiscardAck, "suffix-hover"),

			Rule::predicate(
				|method, flags| {
					flags.contains(Flags::LOW_PRIORITY)

						&& method.starts_with("sky:")
				},

				Decision::Delegate,

				"predicate-sky-low",
			),
		],

		Decision::Unavailable,
	)
	.with_fallback_reason("fallback");

	let request = Flags::REQUEST;

	// Exact beats every prefix/namespace/suffix rule.
	let exact = policy.classify("language:provideHover", request);

	assert_eq!(exact.decision(), Decision::Native);

	assert_eq!(exact.reason(), "exact");

	assert!(!exact.fell_back());

	// Prefix (9 bytes) beats namespace (8 bytes).
	let prefixed = policy.classify("language:provideDefinition", request);

	assert_eq!(prefixed.decision(), Decision::Delegate);

	assert_eq!(prefixed.reason(), "prefix-language");

	// Namespace applies when no prefix matches (the dotted separator does not
	// satisfy the `language:` prefix rule).
	let namespaced = policy.classify("language.unknown", request);

	assert_eq!(namespaced.decision(), Decision::Generic);

	assert_eq!(namespaced.reason(), "namespace-language");

	// Suffix applies only when no exact/prefix/namespace rule matches.
	let suffixed = policy.classify("other:Hover", request);

	assert_eq!(suffixed.decision(), Decision::DiscardAck);

	assert_eq!(suffixed.reason(), "suffix-hover");

	// Namespace extraction treats ':' and '.' as separators.
	let dotted = policy.classify("language.provideUnknown", request);

	assert_eq!(dotted.decision(), Decision::Generic);

	// Predicate rules receive the caller's flags.
	let low = policy.classify("sky:model:contentChanged", Flags::LOW_PRIORITY);

	assert_eq!(low.decision(), Decision::Delegate);

	assert_eq!(low.reason(), "predicate-sky-low");

	let no_flag = policy.classify("sky:model:contentChanged", request);

	assert_eq!(no_flag.decision(), Decision::Unavailable);

	assert_eq!(no_flag.reason(), "fallback");

	assert_eq!(no_flag.confidence(), Confidence::Speculative);

	// Fallback is used when nothing matches.
	let fallback = policy.classify("unknown:method", request);

	assert_eq!(fallback.decision(), Decision::Unavailable);

	assert_eq!(fallback.reason(), "fallback");

	assert!(!fallback.fell_back());

	assert!(!fallback.is_covered());

	assert!(fallback.is_unavailable());
}

#[test]
fn Longest_Match_And_Declaration_Order_Break_Ties() {

	use Reactor::Coverage::{Decision, Flags, Policy, Rule};

	let policy = Policy::new(
		vec![
			Rule::prefix("language:", Decision::Delegate, "short-prefix"),

			Rule::prefix("language:provide", Decision::Generic, "long-prefix"),

			Rule::suffix("Hover", Decision::DiscardAck, "suffix"),

			Rule::namespace(
				"localFilesystem",

				Decision::Alias("file"),

				"alias",
			),

			Rule::prefix("tie:", Decision::Delegate, "first-tie"),

			Rule::prefix("tie:", Decision::DiscardAck, "second-tie"),
		],

		Decision::Unavailable,
	);

	assert_eq!(
		policy.classify("language:provideHover", Flags::EMPTY).reason(),

		"long-prefix"
	);

	assert_eq!(
		policy.classify("language:other", Flags::EMPTY).reason(),

		"short-prefix"
	);

	assert_eq!(
		policy.classify("other:Hover", Flags::EMPTY).decision(),

		Decision::DiscardAck
	);

	// Alias target survives classification.
	let alias = policy.classify("localFilesystem:stat", Flags::REQUEST);

	assert_eq!(alias.decision(), Decision::Alias("file"));

	assert_eq!(alias.decision().alias_target(), Some("file"));

	// Earlier declared rule wins an equal-priority tie.
	let tie = policy.classify("tie:method", Flags::EMPTY);

	assert_eq!(tie.decision(), Decision::Delegate);

	assert_eq!(tie.reason(), "first-tie");

	// Winning rule index is stable.
	let (index, rule) = policy
		.winning_rule("language:provideHover", Flags::EMPTY)
		.expect("a rule matches");

	assert_eq!(index, 1);

	assert_eq!(rule.reason, "long-prefix");

	// Rule table accessors.
	assert_eq!(policy.len(), 6);

	assert!(!policy.is_empty());

	assert_eq!(policy.rules().len(), 6);

	assert_eq!(policy.fallback(), Decision::Unavailable);
}

#[test]
fn Rule_Specificity_Saturates_For_Very_Long_Matches() {

	use Reactor::Coverage::{Decision, Flags, Rule, RuleKind};

	let Long:&'static str = Box::leak("a".repeat(70_000).into_boxed_str());

	assert_eq!(
		RuleKind::Prefix(Long).matches(Long, Flags::EMPTY),

		Some(u16::MAX)
	);

	assert_eq!(
		RuleKind::Suffix(Long).matches(Long, Flags::EMPTY),

		Some(u16::MAX)
	);

	assert_eq!(
		RuleKind::Exact(Long).matches(Long, Flags::EMPTY),

		Some(u16::MAX)
	);

	assert_eq!(
		RuleKind::Namespace(Long).matches(Long, Flags::EMPTY),

		Some(u16::MAX)
	);

	// A long prefix still outranks a shorter one instead of wrapping.
	let Rule = Rule::prefix(Long, Decision::Delegate, "long");

	assert_eq!(Rule.priority(Long, Flags::EMPTY), Some((3, u16::MAX)));
}

#[test]
fn Fallback_To_The_Same_Decision_Does_Not_Report_Fell_Back() {

	use Reactor::Coverage::{CoveragePlan, Decision, Flags, Rule};

	// The primary decision requires a missing custom implementation; the
	// declared fallback asks for the same decision through its default id.
	let Plan = CoveragePlan::new(
		Reactor::Coverage::Policy::new(
			vec![
				Rule::exact("method:delegate", Decision::Delegate, "rule")
					.requires("custom:delegate")
					.or(Decision::Delegate),
			],

			Decision::Unavailable,
		),

		&["delegate"],
	);

	let Classification = Plan.classify("method:delegate", Flags::REQUEST);

	assert_eq!(Classification.decision(), Decision::Delegate);

	assert_eq!(Classification.requested(), Decision::Delegate);

	assert!(!Classification.fell_back());

	assert!(Classification.is_covered());

	// A fallback that changes the decision still reports that it fell back.
	let Different = CoveragePlan::new(
		Reactor::Coverage::Policy::new(
			vec![
				Rule::exact("method:native", Decision::Native, "rule")
					.or(Decision::Delegate),
			],

			Decision::Unavailable,
		),

		&["delegate"],
	);

	let Fell_Back = Different.classify("method:native", Flags::REQUEST);

	assert_eq!(Fell_Back.decision(), Decision::Delegate);

	assert_eq!(Fell_Back.requested(), Decision::Native);

	assert!(Fell_Back.fell_back());
}

#[test]
fn Required_Flags_Gate_Discard_Rules() {

	use Reactor::Coverage::{Decision, Flags, Policy, Rule};

	let policy = Policy::new(
		vec![
			Rule::prefix(
				"telemetry:",

				Decision::DiscardAck,

				"telemetry-notification",
			)
			.requiring(Flags::NOTIFICATION),
		],

		Decision::Unavailable,
	);

	assert_eq!(
		policy.classify("telemetry:log", Flags::NOTIFICATION).decision(),

		Decision::DiscardAck
	);

	// A request-shaped call is never discarded by a notification-only row.
	assert_eq!(
		policy.classify("telemetry:log", Flags::REQUEST).decision(),

		Decision::Unavailable
	);

	// Empty flags do not satisfy a required flag.
	assert_eq!(
		policy.classify("telemetry:log", Flags::EMPTY).decision(),

		Decision::Unavailable
	);

	// Combined flags satisfy the requirement.
	let both = Flags::NOTIFICATION | Flags::KNOWN;

	assert!(both.contains(Flags::NOTIFICATION));

	assert!(both.contains(Flags::KNOWN));

	assert!(!both.contains(Flags::REQUEST));

	let mut mutable = Flags::EMPTY;

	mutable.insert(Flags::REQUEST);

	assert!(mutable.is_request());

	assert!(!mutable.is_notification());

	mutable.insert(Flags::NOTIFICATION);

	assert_eq!(
		mutable.bits(),

		Flags::REQUEST.bits() | Flags::NOTIFICATION.bits()
	);

	mutable.remove(Flags::REQUEST);

	assert!(!mutable.is_request());

	assert_eq!(Flags::new(0), Flags::EMPTY);
}

#[test]
fn Plan_Falls_Through_Missing_Implementations() {

	use Reactor::Coverage::{
		Confidence,
		CoveragePlan,
		Decision,
		Flags,
		Policy,
		Rule,
	};

	let rules = vec![
		Rule::exact("file:stat", Decision::Native, "descriptor")
			.requires("native:file")
			.or(Decision::Delegate)
			.or(Decision::Unavailable),

		Rule::exact("language:provideHover", Decision::Delegate, "ext-host"),

		Rule::exact("telemetry:log", Decision::DiscardAck, "discard")
			.requiring(Flags::NOTIFICATION),

		Rule::exact("native-only", Decision::Native, "native-only")
			.requires("native:only"),
	];

	let fallback = Decision::Unavailable;

	// All required implementations available: primary route is used.
	let full = CoveragePlan::new(
		Policy::new(rules.clone(), fallback),

		&["native:file", "delegate", "native:file"],
	);

	assert_eq!(full.available(), &["delegate", "native:file"]);

	assert!(full.has_implementation("native:file"));

	assert!(!full.has_implementation("native:missing"));

	let native = full.classify("file:stat", Flags::REQUEST);

	assert_eq!(native.decision(), Decision::Native);

	assert_eq!(native.requested(), Decision::Native);

	assert!(!native.fell_back());

	assert_eq!(native.confidence(), Confidence::Certain);

	// Missing native implementation: falls through to Delegate.
	let no_native =
		CoveragePlan::new(Policy::new(rules.clone(), fallback), &["delegate"]);

	let delegated = no_native.classify("file:stat", Flags::REQUEST);

	assert_eq!(delegated.decision(), Decision::Delegate);

	assert_eq!(delegated.requested(), Decision::Native);

	assert!(delegated.fell_back());

	assert_eq!(delegated.reason(), "descriptor");

	assert!(delegated.is_covered());

	// Missing native and delegate: falls through to Unavailable.
	let none = CoveragePlan::new(Policy::new(rules.clone(), fallback), &[]);

	let unavailable = none.classify("file:stat", Flags::REQUEST);

	assert_eq!(unavailable.decision(), Decision::Unavailable);

	assert_eq!(unavailable.requested(), Decision::Native);

	assert!(unavailable.fell_back());

	assert!(unavailable.is_unavailable());

	// Exhausted chain with no declared fallback resolves to Unavailable.
	let native_only = none.classify("native-only", Flags::REQUEST);

	assert_eq!(native_only.decision(), Decision::Unavailable);

	assert_eq!(native_only.requested(), Decision::Native);

	assert!(native_only.fell_back());

	// DiscardAck and Unavailable need no implementation.
	assert_eq!(
		none.classify("telemetry:log", Flags::NOTIFICATION).decision(),

		Decision::DiscardAck
	);

	// A rule requiring NOTIFICATION does not apply to request-shaped calls.
	assert_eq!(
		none.classify("telemetry:log", Flags::REQUEST).decision(),

		Decision::Unavailable
	);

	// Policy fallback is availability-sensitive too.
	let delegate_missing =
		CoveragePlan::new(Policy::new(Vec::new(), Decision::Delegate), &[]);

	let fell_back = delegate_missing.classify("mystery", Flags::REQUEST);

	assert_eq!(fell_back.decision(), Decision::Unavailable);

	assert_eq!(fell_back.requested(), Decision::Delegate);

	assert!(fell_back.fell_back());

	let delegate_present = CoveragePlan::new(
		Policy::new(Vec::new(), Decision::Delegate),

		&["delegate"],
	);

	let direct = delegate_present.classify("mystery", Flags::REQUEST);

	assert_eq!(direct.decision(), Decision::Delegate);

	assert!(!direct.fell_back());

	// from_rules is equivalent to new(Policy::new(...)).
	let from_rules = CoveragePlan::from_rules(
		vec![Rule::exact("x", Decision::Generic, "generic")],

		Decision::Unavailable,

		&["generic"],
	);

	assert_eq!(
		from_rules.classify("x", Flags::EMPTY).decision(),

		Decision::Generic
	);

	assert_eq!(from_rules.policy().len(), 1);

	// A plan never claims an unavailable implementation's decision.
	let generic_missing = CoveragePlan::from_rules(
		vec![Rule::exact("x", Decision::Generic, "generic")],

		Decision::Unavailable,

		&[],
	);

	assert_eq!(
		generic_missing.classify("x", Flags::EMPTY).decision(),

		Decision::Unavailable
	);
}

#[test]
fn Report_Counts_Routes_And_Missing_Methods() {

	use Reactor::Coverage::{CoveragePlan, Decision, Flags, Policy, Rule};

	let plan = CoveragePlan::new(
		Policy::new(
			vec![
				Rule::exact("a", Decision::Native, "native").requires("native"),

				Rule::exact("b", Decision::Delegate, "delegate"),

				Rule::exact("c", Decision::DiscardAck, "discard"),

				Rule::exact("d", Decision::Alias("file"), "alias"),

				Rule::exact("e", Decision::Generic, "generic"),
			],

			Decision::Unavailable,
		),

		&["native", "delegate", "alias", "generic"],
	);

	let report = plan.report(&[
		("a", Flags::REQUEST),

		("b", Flags::REQUEST),

		("c", Flags::NOTIFICATION),

		("d", Flags::REQUEST),

		("e", Flags::REQUEST),

		("missing", Flags::REQUEST),

		("missing2", Flags::REQUEST),
	]);

	assert_eq!(report.total().Value(), 7);

	assert_eq!(report.covered().Value(), 5);

	assert_eq!(report.gap_count().Value(), 2);

	assert_eq!(
		report.missing(),

		&["missing".to_string(), "missing2".to_string()]
	);

	assert_eq!(report.count(Decision::Native).Value(), 1);

	assert_eq!(report.count(Decision::Delegate).Value(), 1);

	assert_eq!(report.count(Decision::DiscardAck).Value(), 1);

	assert_eq!(report.count(Decision::Alias("file")).Value(), 1);

	assert_eq!(report.count(Decision::Generic).Value(), 1);

	assert_eq!(report.count(Decision::Unavailable).Value(), 2);

	assert!(!report.is_complete());

	let counts = report.counts();

	assert_eq!(counts.native.Value(), 1);

	assert_eq!(counts.alias.Value(), 1);

	assert_eq!(counts.generic.Value(), 1);

	assert_eq!(counts.delegate.Value(), 1);

	assert_eq!(counts.discard_ack.Value(), 1);

	assert_eq!(counts.unavailable.Value(), 2);

	assert_eq!(counts.total().Value(), 7);

	assert_eq!(counts.covered().Value(), 5);

	assert_eq!(counts.missing(), 2);

	let complete = plan.report(&[("a", Flags::REQUEST)]);

	assert!(complete.is_complete());

	assert_eq!(complete.gap_count().Value(), 0);

	assert_eq!(complete.covered().Value(), 1);

	assert!(complete.missing().is_empty());

	assert!(plan.is_unavailable("missing", Flags::REQUEST));

	assert!(!plan.is_unavailable("a", Flags::REQUEST));
}

#[test]
fn GapRing_Is_Bounded_And_Counts() {

	use Reactor::Coverage::{Decision, GapRing};

	let ring = GapRing::new(2);

	assert_eq!(ring.capacity(), 2);

	assert_eq!(ring.len(), 0);

	assert!(ring.is_empty());

	assert_eq!(ring.total(), 0);

	assert_eq!(ring.evicted(), 0);

	assert_eq!(ring.record("a", Decision::Unavailable, "r1"), 1);

	assert_eq!(ring.record("b", Decision::Unavailable, "r2"), 1);

	assert_eq!(ring.record("b", Decision::Unavailable, "r2b"), 2);

	assert_eq!(ring.record("a", Decision::Unavailable, "r1"), 2);

	assert_eq!(ring.len(), 2);

	assert_eq!(ring.total(), 4);

	assert_eq!(ring.evicted(), 0);

	// Repeats update the count in place and keep oldest-first order.
	let entries = ring.entries();

	assert_eq!(entries.len(), 2);

	assert_eq!(entries[0].method(), "a");

	assert_eq!(entries[0].count(), 2);

	assert_eq!(entries[0].route(), Decision::Unavailable);

	assert_eq!(entries[1].method(), "b");

	assert_eq!(entries[1].count(), 2);

	assert_eq!(entries[1].reason(), "r2b");

	// Recording a new method at capacity evicts the oldest method.
	assert_eq!(ring.record("c", Decision::Delegate, "r3"), 1);

	assert_eq!(ring.len(), 2);

	assert_eq!(ring.total(), 5);

	assert_eq!(ring.evicted(), 1);

	assert_eq!(ring.dropped(), 1);

	assert_eq!(ring.count("a"), 0);

	assert_eq!(ring.count("b"), 2);

	assert_eq!(ring.count("c"), 1);

	assert_eq!(ring.route("a"), None);

	assert_eq!(ring.reason("a"), None);

	assert_eq!(ring.route("c"), Some(Decision::Delegate));

	assert_eq!(ring.reason("c"), Some("r3"));

	let entries = ring.entries();

	assert_eq!(
		entries.iter().map(|entry| entry.method()).collect::<Vec<_>>(),

		vec!["b", "c"]
	);

	assert_eq!(entries[1].route(), Decision::Delegate);

	// Re-recording an evicted method restarts its count at one.
	assert_eq!(ring.record("a", Decision::Unavailable, "r1"), 1);

	assert_eq!(ring.evicted(), 2);

	assert_eq!(ring.count("b"), 0);

	assert_eq!(ring.total(), 6);

	// Many unique methods never grow the ring beyond capacity.
	for index in 0..1000 {
		ring.record(&format!("m{}", index), Decision::Unavailable, "bulk");
	}

	assert_eq!(ring.len(), 2);

	assert!(ring.len() <= ring.capacity());

	assert_eq!(ring.entries().len(), 2);

	assert_eq!(ring.total(), 1006);

	assert_eq!(ring.evicted(), 1002);

	// clear drops retained entries but keeps cumulative totals.
	ring.clear();

	assert!(ring.is_empty());

	assert_eq!(ring.len(), 0);

	assert_eq!(ring.total(), 1006);

	assert_eq!(ring.evicted(), 1002);

	assert_eq!(ring.entries().len(), 0);

	assert_eq!(ring.count("a"), 0);

	// Clones are independent.
	let mut copy = ring.clone();

	copy.record("x", Decision::Unavailable, "clone");

	assert_eq!(ring.len(), 0);

	assert_eq!(copy.len(), 1);

	assert_eq!(copy.total(), 1007);

	// Entries compare by value.
	let snapshot = copy.entries();

	assert_eq!(snapshot[0], snapshot[0].clone());

	assert_eq!(snapshot[0].method(), "x");
}

#[test]
fn GapRing_Zero_Capacity_And_Concurrency() {

	use Reactor::Coverage::{Decision, GapRing};

	let zero = GapRing::new(0);

	assert_eq!(zero.capacity(), 0);

	assert_eq!(zero.record("a", Decision::Unavailable, "r"), 0);

	assert_eq!(zero.record("a", Decision::Unavailable, "r"), 0);

	assert_eq!(zero.len(), 0);

	assert!(zero.is_empty());

	assert_eq!(zero.total(), 2);

	assert_eq!(zero.evicted(), 2);

	assert!(zero.entries().is_empty());

	assert_eq!(zero.count("a"), 0);

	let ring = GapRing::new(8);

	std::thread::scope(|scope| {
		for worker in 0..4 {
			let ring = &ring;

			scope.spawn(move || {
				for index in 0..250 {
					ring.record(
						&format!("m{}", (worker * 7 + index) % 20),

						Decision::Unavailable,

						"concurrent",
					);
				}
			});
		}
	});

	assert_eq!(ring.total(), 1000);

	assert_eq!(ring.len(), 8);

	assert!(ring.len() <= ring.capacity());

	let entries = ring.entries();

	assert_eq!(entries.len(), 8);

	let retained:u64 = entries.iter().map(|entry| entry.count()).sum();

	assert!(retained >= 8);

	assert!(retained <= ring.total());

	assert!(retained + ring.evicted() <= ring.total());

	assert!(ring.evicted() > 0);
}

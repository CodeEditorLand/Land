//! # Reactor::Test::Round::Routing_Resolves_Semantics_And_Records: semantic route selection, health and ledger bounds

use Reactor::{
	Capability::{Capability, CapabilitySet},
	Routing::{
		Candidate,
		Contract,
		Endpoint,
		Fidelity,
		Health,
		Kind,
		Observation,
		Plan,
		Policy,
		ResultKind,
		Route,
		Router,
	},
};

fn Cap(ID:&'static str) -> Capability { Capability::new(ID) }

#[test]
fn Fn() {

	// Fidelity is ordered and only exact/equivalent count as parity.
	assert!(Fidelity::Exact > Fidelity::Equivalent);

	assert!(Fidelity::Equivalent > Fidelity::Degraded);

	assert!(Fidelity::Degraded > Fidelity::Unverified);

	assert!(Fidelity::Unverified > Fidelity::Incompatible);

	assert!(Fidelity::Exact.satisfies(Fidelity::Equivalent));

	assert!(!Fidelity::Unverified.satisfies(Fidelity::Equivalent));

	assert!(Fidelity::Equivalent.counts_as_parity());

	assert!(!Fidelity::Degraded.counts_as_parity());

	assert!(Kind::Notification.may_discard());

	assert!(Kind::Event.may_discard());

	assert!(!Kind::Request.may_discard());

	assert!(!Kind::Stream.may_discard());

	assert!(!Kind::Unknown.may_discard());

	// Request contracts are conservative; read-only requests are retry-safe.
	assert!(Contract::Request().cancellable);

	assert!(Contract::Request().mutating);

	assert!(!Contract::Request().retry_safe());

	assert!(Contract::ReadOnlyRequest().retry_safe());

	assert!(Contract::ReadOnlyRequest().cancellable);

	assert_eq!(Contract::Event().kind, Kind::Event);

	assert_eq!(Contract::Stream().kind, Kind::Stream);

	assert!(Contract::Event().ordered);

	assert!(Contract::Request().ordered(true).ordered);

	let Read = Endpoint::new(
		"file:read",

		"FileSystem",

		Contract::ReadOnlyRequest(),

		vec![
			Candidate::new(Route::Native, "native:read", Fidelity::Exact)
				.requiring(Cap("file.read")),

			Candidate::new(Route::Legacy, "legacy:read", Fidelity::Equivalent),

			Candidate::new(
				Route::Delegate,

				"delegate:read",

				Fidelity::Equivalent,
			)
			.requiring(Cap("ext.host")),

			Candidate::new(Route::DiscardAck, "discard:read", Fidelity::Exact),
		],
	);

	let Write = Endpoint::new(
		"file:write",

		"FileSystem",

		Contract::Request(),

		vec![
			Candidate::new(Route::Native, "native:write", Fidelity::Exact)
				.requiring(Cap("file.write")),

			Candidate::new(Route::Legacy, "legacy:write", Fidelity::Unverified),

			Candidate::new(
				Route::Delegate,

				"delegate:write",

				Fidelity::Equivalent,
			)
			.requiring(Cap("ext.host")),
		],
	)
	.requiring(Fidelity::Unverified);

	let Event = Endpoint::new(
		"event:changed",

		"Events",

		Contract::Event(),

		vec![
			Candidate::new(Route::Native, "native:event", Fidelity::Exact)
				.requiring(Cap("event.native")),

			Candidate::new(
				Route::DiscardAck,

				"discard:event",

				Fidelity::Degraded,
			),
		],
	)
	.requiring(Fidelity::Degraded);

	let Notification = Endpoint::new(
		"notification:changed",

		"Notifications",

		Contract::Notification(),

		vec![
			Candidate::new(Route::Native, "native:notify", Fidelity::Exact)
				.requiring(Cap("notify.native")),

			Candidate::new(
				Route::DiscardAck,

				"discard:notify",

				Fidelity::Degraded,
			),
		],
	)
	.requiring(Fidelity::Degraded);

	let RequestDiscardOnly = Endpoint::new(
		"request:discard-only",

		"Requests",

		Contract::Request(),

		vec![Candidate::new(
			Route::DiscardAck,

			"discard:request",

			Fidelity::Exact,
		)],
	);

	let Plan = Plan::new(vec![
		Endpoint::new(
			"stream:discard-only",

			"Streams",

			Contract::Stream(),

			vec![Candidate::new(
				Route::DiscardAck,

				"discard:stream",

				Fidelity::Exact,
			)],
		)
		.clone(),

		Write.clone(),

		Event.clone(),

		RequestDiscardOnly.clone(),

		Notification.clone(),

		Read.clone(),
	]);

	assert_eq!(Plan.len(), 6);

	assert!(Plan.find("file:read").is_some());

	assert!(Plan.find("absent").is_none());

	assert_eq!(Plan.endpoints()[0].name, "event:changed");

	let Available = CapabilitySet::from(
		&[Cap("file.read"), Cap("event.native"), Cap("ext.host")][..],
	);

	let Parity = Policy::Parity();

	let Compatible = Policy::Compatible();

	// Strict parity picks the exact native route.
	let ReadDecision = Plan.resolve("file:read", &Available, &Parity);

	assert_eq!(ReadDecision.route, Some(Route::Native));

	assert_eq!(ReadDecision.implementation, Some("native:read"));

	assert!(ReadDecision.is_parity());

	assert!(!ReadDecision.is_gap());

	// Missing native capability falls through to the declared equivalent route.
	let Empty = CapabilitySet::new();

	let Fallback = Plan.resolve("file:read", &Empty, &Parity);

	assert_eq!(Fallback.route, Some(Route::Legacy));

	assert_eq!(Fallback.implementation, Some("legacy:read"));

	// Strict parity rejects unverified routes; compatibility accepts them.
	let StrictWrite = Plan.resolve("file:write", &Available, &Parity);

	assert_eq!(StrictWrite.route, Some(Route::Delegate));

	assert_eq!(StrictWrite.fidelity, Fidelity::Equivalent);

	let CompatibleWrite = Plan.resolve("file:write", &Available, &Compatible);

	assert_eq!(CompatibleWrite.route, Some(Route::Legacy));

	assert_eq!(CompatibleWrite.fidelity, Fidelity::Unverified);

	assert!(!CompatibleWrite.is_parity());

	// Native event works; without it strict parity reports a gap and
	// compatibility may explicitly discard only the notification/event.
	assert_eq!(
		Plan.resolve("event:changed", &Available, &Parity).route,

		Some(Route::Native)
	);

	let StrictEvent = Plan.resolve("event:changed", &Empty, &Parity);

	assert!(StrictEvent.is_gap());

	assert_eq!(StrictEvent.reason, "NoAvailableCompatibleImplementation");

	let CompatibleEvent = Plan.resolve("event:changed", &Empty, &Compatible);

	assert_eq!(CompatibleEvent.route, Some(Route::DiscardAck));

	assert_eq!(CompatibleEvent.fidelity, Fidelity::Degraded);

	assert!(CompatibleEvent.is_gap() == false);

	assert!(!CompatibleEvent.is_parity());

	let StrictNotification =
		Plan.resolve("notification:changed", &Empty, &Parity);

	assert!(StrictNotification.is_gap());

	assert_eq!(
		StrictNotification.reason,

		"NoAvailableCompatibleImplementation"
	);

	assert_eq!(
		Plan.resolve("notification:changed", &Empty, &Compatible).route,

		Some(Route::DiscardAck)
	);

	// Requests and streams are never discarded, even with allow_discard.
	let RequestGap = Plan.resolve("request:discard-only", &Empty, &Compatible);

	assert!(RequestGap.is_gap());

	assert_eq!(RequestGap.reason, "DiscardNotAllowedForShape");

	assert!(Plan.resolve("stream:discard-only", &Empty, &Compatible).is_gap());

	let Unknown = Plan.resolve("unknown:method", &Available, &Compatible);

	assert!(Unknown.is_gap());

	assert_eq!(Unknown.reason, "UnlistedEndpoint");

	assert!(!Unknown.is_parity());

	// Declared plan reports separate fidelity tiers and list gaps sorted.
	let CompatibleReport = Plan.report(&Available, &Compatible);

	assert_eq!(CompatibleReport.total, 6);

	assert_eq!(CompatibleReport.exact, 2);

	assert_eq!(CompatibleReport.equivalent, 0);

	assert_eq!(CompatibleReport.degraded, 1);

	assert_eq!(CompatibleReport.unverified, 1);

	assert_eq!(CompatibleReport.gaps, 2);

	assert_eq!(CompatibleReport.parity(), 2);

	assert!(!CompatibleReport.is_complete());

	assert_eq!(
		CompatibleReport.gap_endpoints,

		vec!["request:discard-only", "stream:discard-only"]
	);

	let ParityReport = Plan.report(&Available, &Parity);

	assert_eq!(ParityReport.exact, 2);

	assert_eq!(ParityReport.equivalent, 1);

	assert_eq!(ParityReport.degraded, 0);

	assert_eq!(ParityReport.unverified, 0);

	assert_eq!(ParityReport.gaps, 3);

	assert_eq!(
		ParityReport.gap_endpoints,

		vec![
			"notification:changed",

			"request:discard-only",

			"stream:discard-only",
		]
	);

	// Direct health state opens at threshold and closes on success/reset.
	let mut State = Health::new(2);

	assert!(!State.is_open());

	State.record_failure();

	assert_eq!(State.failures(), 1);

	assert!(!State.is_open());

	State.record_failure();

	assert!(State.is_open());

	State.record_success();

	assert!(!State.is_open());

	assert_eq!(State.failures(), 0);

	assert_eq!(State.successes(), 1);

	State.record_failure();

	State.record_failure();

	assert!(State.is_open());

	State.reset();

	assert!(!State.is_open());

	assert_eq!(Health::new(0).threshold(), 1);

	// Router skips an open native circuit and selects the next equivalent.
	let RouterPlan = Plan::new(vec![Write.clone()]);

	let Router = Router::new(RouterPlan, 2, 2);

	let All = CapabilitySet::from(&[Cap("file.write"), Cap("ext.host")][..]);

	assert_eq!(
		Router.resolve("file:write", &All, &Parity).implementation,

		Some("native:write")
	);

	let FailNative = Observation::new(
		"file:write",

		Route::Native,

		"native:write",

		Fidelity::Exact,

		ResultKind::Failed,
	);

	Router.record(&FailNative);

	Router.record(&FailNative);

	assert!(Router.health("native:write").expect("health").is_open());

	let Demoted = Router.resolve("file:write", &All, &Parity);

	assert_eq!(Demoted.route, Some(Route::Delegate));

	assert_eq!(Demoted.implementation, Some("delegate:write"));

	let FailDelegate = Observation::new(
		"file:write",

		Route::Delegate,

		"delegate:write",

		Fidelity::Equivalent,

		ResultKind::Failed,
	);

	Router.record(&FailDelegate);

	Router.record(&FailDelegate);

	let AllOpen = Router.resolve("file:write", &All, &Parity);

	assert!(AllOpen.is_gap());

	assert_eq!(AllOpen.reason, "AllCompatibleRoutesCircuitOpen");

	// Compatibility can still use the unverified legacy route.
	let Legacy = Router.resolve("file:write", &All, &Compatible);

	assert_eq!(Legacy.route, Some(Route::Legacy));

	assert_eq!(Legacy.implementation, Some("legacy:write"));

	// Resetting health makes the native route selectable again.
	Router.reset_health("native:write");

	assert_eq!(
		Router.resolve("file:write", &All, &Parity).implementation,

		Some("native:write")
	);

	// Delivered observations close the circuit for their implementation.
	let Delivered = Observation::new(
		"file:write",

		Route::Native,

		"native:write",

		Fidelity::Exact,

		ResultKind::Delivered,
	);

	Router.record(&Delivered);

	assert!(!Router.health("native:write").expect("health").is_open());

	// The bounded ledger retains only the newest two distinct endpoints.
	let Bounded = Router::new(Plan::new(vec![Write.clone()]), 2, 2);

	Bounded.record(&Observation::new(
		"endpoint:a",

		Route::Native,

		"impl:a",

		Fidelity::Exact,

		ResultKind::Delivered,
	));

	Bounded.record(&Observation::new(
		"endpoint:b",

		Route::Native,

		"impl:b",

		Fidelity::Equivalent,

		ResultKind::Degraded,
	));

	Bounded.record(&Observation::new(
		"endpoint:b",

		Route::Native,

		"impl:b",

		Fidelity::Equivalent,

		ResultKind::Failed,
	));

	Bounded.record(&Observation::new(
		"endpoint:c",

		Route::Unavailable,

		"",

		Fidelity::Incompatible,

		ResultKind::Gap,
	));

	let Report = Bounded.report();

	assert_eq!(Bounded.ledger().capacity(), 2);

	assert_eq!(Report.total, 4);

	assert_eq!(Report.delivered, 1);

	assert_eq!(Report.degraded, 1);

	assert_eq!(Report.failed, 1);

	assert_eq!(Report.gaps, 1);

	assert_eq!(Report.evicted, 1);

	assert_eq!(Report.len(), 2);

	assert_eq!(Report.endpoints[0].0, "endpoint:b");

	assert_eq!(Report.endpoints[0].1.observations, 2);

	assert_eq!(Report.endpoints[0].1.failed, 1);

	assert_eq!(Report.endpoints[0].1.best_fidelity, Fidelity::Equivalent);

	assert_eq!(Report.endpoints[1].0, "endpoint:c");

	assert_eq!(Report.endpoints[1].1.gaps, 1);

	assert_eq!(Report.parity_endpoints(), 1);

	// A zero-capacity ledger retains nothing and counts every observation.
	let Zero = Router::new(Plan::default(), 2, 0);

	Zero.record(&Delivered);

	assert!(Zero.ledger().is_empty());

	assert_eq!(Zero.ledger().evicted(), 1);

	assert_eq!(Zero.ledger().total(), 1);
}

#[test]
fn Incompatible_Candidates_Are_Never_Selected_And_Reports_List_Every_Gap() {

	let Incompatible_Only = Endpoint::new(
		"endpoint:incompatible",

		"Tests",

		Contract::Request(),

		vec![
			Candidate::new(
				Route::Native,

				"native:incompatible",

				Fidelity::Incompatible,
			),

			Candidate::new(
				Route::Legacy,

				"legacy:incompatible",

				Fidelity::Incompatible,
			),
		],
	)
	.requiring(Fidelity::Incompatible);

	// Even an endpoint and policy that ask for `Incompatible` must not select an
	// incompatible candidate.
	let Lenient =
		Policy { minimum:Fidelity::Incompatible, allow_discard:false };

	let Available = CapabilitySet::new();

	let Plan = Plan::new(vec![Incompatible_Only.clone()]);

	let Decision = Plan.resolve("endpoint:incompatible", &Available, &Lenient);

	assert!(Decision.is_gap());

	assert_eq!(Decision.reason, "NoSemanticallyCompatibleRoute");

	assert_eq!(Decision.fidelity, Fidelity::Incompatible);

	let Report = Plan.report(&Available, &Lenient);

	assert_eq!((Report.total, Report.gaps), (1, 1));

	assert_eq!(Report.gap_endpoints, vec!["endpoint:incompatible"]);

	assert!(!Report.is_complete());

	// The router applies the same acceptance rule and returns the same gap.
	let Router = Router::new(Plan::new(vec![Incompatible_Only]), 2, 4);

	let Healthy = Router.resolve("endpoint:incompatible", &Available, &Lenient);

	assert!(Healthy.is_gap());

	assert_eq!(Healthy.reason, "NoSemanticallyCompatibleRoute");

	// A compatible fallback after an incompatible candidate is still chosen.
	let With_Fallback = Plan::new(vec![Endpoint::new(
		"endpoint:fallback",

		"Tests",

		Contract::ReadOnlyRequest(),

		vec![
			Candidate::new(Route::Native, "native:bad", Fidelity::Incompatible),

			Candidate::new(Route::Legacy, "legacy:ok", Fidelity::Equivalent),
		],
	)]);

	let Chosen = With_Fallback.resolve(
		"endpoint:fallback",

		&Available,

		&Policy::Parity(),
	);

	assert_eq!(Chosen.route, Some(Route::Legacy));

	assert_eq!(Chosen.implementation, Some("legacy:ok"));

	assert_eq!(Chosen.fidelity, Fidelity::Equivalent);

	assert!(Chosen.is_parity());

	let Report = With_Fallback.report(&Available, &Lenient);

	assert_eq!((Report.gaps, Report.gap_endpoints.len()), (0, 0));

	assert_eq!(Report.exact + Report.equivalent, 1);
}

/// Concurrent observations of one implementation lose no health update.
#[test]
fn Concurrent_Records_Keep_Every_Health_Update() {

	let Shared = Router::new(
		Plan::new(vec![Endpoint::new(
			"file:write",

			"FileSystem",

			Contract::Request(),

			vec![Candidate::new(
				Route::Native,

				"native:write",

				Fidelity::Exact,
			)],
		)]),

		64,

		0,
	);

	let Failed = Observation::new(
		"file:write",

		Route::Native,

		"native:write",

		Fidelity::Exact,

		ResultKind::Failed,
	);

	std::thread::scope(|Scope| {
		let mut Handles = Vec::new();

		for _ in 0..8 {
			Handles.push(Scope.spawn(|| {
				for _ in 0..8 {
					Shared.record(&Failed);
				}
			}));
		}

		for Handle in Handles {
			Handle.join().expect("worker");
		}
	});

	assert_eq!(Shared.health("native:write").expect("health").failures(), 64);
}

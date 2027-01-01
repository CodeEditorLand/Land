//! # Reactor::Test::Round::Conformance_Suites_Certify: verdicts, suite counting, certificate aggregation and earned fidelity

use Reactor::{
	Conformance::{Certificate, Check, OracleKind, Report, Suite, Verdict},
	Routing::Fidelity,
};

#[test]
fn Fn() {

	// Verdicts carry stable labels and detail only when non-passing.
	assert!(Verdict::Passed.is_passed());

	assert!(!Verdict::Passed.is_failed());

	assert!(!Verdict::Passed.is_unsupported());

	assert!(!Verdict::Passed.is_gap());

	assert_eq!(Verdict::Passed.as_str(), "Passed");

	assert_eq!(Verdict::Passed.detail(), None);

	let Failed = Verdict::Failed("expected 1 got 2".to_string());

	assert!(Failed.is_failed());

	assert!(!Failed.is_passed());

	assert!(!Failed.is_unsupported());

	assert!(!Failed.is_gap());

	assert_eq!(Failed.as_str(), "Failed");

	assert_eq!(Failed.detail(), Some("expected 1 got 2"));

	let Unsupported = Verdict::Unsupported("no oracle yet".to_string());

	assert!(Unsupported.is_unsupported());

	assert!(!Unsupported.is_passed());

	assert!(!Unsupported.is_failed());

	assert!(!Unsupported.is_gap());

	assert_eq!(Unsupported.as_str(), "Unsupported");

	assert_eq!(Unsupported.detail(), Some("no oracle yet"));

	let Gap = Verdict::Gap("no route".to_string());

	assert!(Gap.is_gap());

	assert!(!Gap.is_passed());

	assert!(!Gap.is_failed());

	assert!(!Gap.is_unsupported());

	assert_eq!(Gap.as_str(), "Gap");

	assert_eq!(Gap.detail(), Some("no route"));

	// Check constructors keep name, endpoint, family and verdict.
	let Passed = Check::Passed("read/binary", "file:read", "FileSystem");

	assert_eq!(Passed.name, "read/binary");

	assert_eq!(Passed.endpoint, "file:read");

	assert_eq!(Passed.family, "FileSystem");

	assert_eq!(Passed.verdict, Verdict::Passed);

	assert!(Passed.is_passed());

	assert!(!Passed.is_failed());

	assert!(!Passed.is_unsupported());

	assert!(!Passed.is_gap());

	assert_eq!(Passed.detail(), None);

	assert_eq!(
		Check::new("read/binary", "file:read", "FileSystem", Verdict::Passed),

		Passed
	);

	let Failed_Check = Check::Failed(
		"read/missing",

		"file:read",

		"FileSystem",

		"expected Err, got Ok",
	);

	assert!(Failed_Check.is_failed());

	assert_eq!(Failed_Check.detail(), Some("expected Err, got Ok"));

	assert_eq!(
		Failed_Check.verdict,

		Verdict::Failed("expected Err, got Ok".to_string())
	);

	let Unsupported_Check = Check::Unsupported(
		"stat/link",

		"file:stat",

		"FileSystem",

		"oracle absent",
	);

	assert!(Unsupported_Check.is_unsupported());

	assert_eq!(Unsupported_Check.detail(), Some("oracle absent"));

	let Gap_Check = Check::Gap(
		"write/route",

		"file:write",

		"FileSystem",

		"no implementation",
	);

	assert!(Gap_Check.is_gap());

	assert_eq!(Gap_Check.detail(), Some("no implementation"));

	// Oracle kinds: only behavioural suites can certify Exact.
	assert_eq!(OracleKind::Behavioural.as_str(), "Behavioural");

	assert_eq!(OracleKind::Structural.as_str(), "Structural");

	assert!(OracleKind::Behavioural.can_certify_exact());

	assert!(!OracleKind::Structural.can_certify_exact());

	// Empty suites never certify anything.
	let Empty_Suite = Suite::new("Empty", "FileSystem", Vec::new());

	assert!(Empty_Suite.is_empty());

	assert_eq!(Empty_Suite.len(), 0);

	assert_eq!(Empty_Suite.passed(), 0);

	assert_eq!(Empty_Suite.failed(), 0);

	assert_eq!(Empty_Suite.unsupported(), 0);

	assert_eq!(Empty_Suite.gaps(), 0);

	assert!(!Empty_Suite.is_exact());

	assert!(!Empty_Suite.certifies());

	assert!(Empty_Suite.checks().is_empty());

	// Suites are behavioural by default and count each verdict exactly once.
	let Mixed_Suite = Suite::new(
		"Mixed",

		"FileSystem",

		vec![
			Check::Passed("a", "file:a", "FileSystem"),

			Check::Failed("b", "file:b", "FileSystem", "mismatch"),

			Check::Unsupported("c", "file:c", "FileSystem", "no oracle"),

			Check::Gap("d", "file:d", "FileSystem", "no route"),
		],
	);

	assert_eq!(Mixed_Suite.oracle(), OracleKind::Behavioural);

	assert!(Mixed_Suite.is_behavioural());

	assert!(!Mixed_Suite.is_structural());

	assert_eq!(Mixed_Suite.len(), 4);

	assert!(!Mixed_Suite.is_empty());

	assert_eq!(Mixed_Suite.checks().len(), 4);

	assert_eq!(Mixed_Suite.passed(), 1);

	assert_eq!(Mixed_Suite.failed(), 1);

	assert_eq!(Mixed_Suite.unsupported(), 1);

	assert_eq!(Mixed_Suite.gaps(), 1);

	assert!(!Mixed_Suite.is_exact());

	assert!(!Mixed_Suite.certifies());

	// A non-empty all-passed suite is exact; marking it structural keeps
	// is_exact true but stops it from certifying behaviour.
	let Passing_Suite =
		Suite::new("Passing", "FileSystem", vec![Passed.clone()]);

	assert_eq!(Passing_Suite.passed(), 1);

	assert_eq!(Passing_Suite.len(), 1);

	assert!(Passing_Suite.is_exact());

	assert!(Passing_Suite.certifies());

	assert_eq!(Passing_Suite.oracle(), OracleKind::Behavioural);

	let Structural_Suite = Passing_Suite.clone().structural();

	assert_eq!(Structural_Suite.oracle(), OracleKind::Structural);

	assert!(Structural_Suite.is_structural());

	assert!(!Structural_Suite.is_behavioural());

	assert!(Structural_Suite.is_exact());

	assert!(!Structural_Suite.certifies());

	assert_eq!(Structural_Suite.oracle(), OracleKind::Structural);

	let Behavioural_Again = Structural_Suite
		.clone()
		.behavioural()
		.with_oracle(OracleKind::Behavioural);

	assert_eq!(Behavioural_Again.oracle(), OracleKind::Behavioural);

	assert!(Behavioural_Again.certifies());

	assert!(
		Structural_Suite
			.clone()
			.with_oracle(OracleKind::Structural)
			.is_structural()
	);

	// Empty report never certifies anything.
	let Empty = Report::default();

	assert!(Empty.is_empty());

	assert_eq!(Empty.suites().len(), 0);

	assert_eq!(Empty.total_checks(), 0);

	assert_eq!(Empty.passed(), 0);

	assert_eq!(Empty.failed(), 0);

	assert_eq!(Empty.unsupported(), 0);

	assert_eq!(Empty.gaps(), 0);

	assert!(!Empty.is_exact());

	assert_eq!(Empty.fidelity(), Fidelity::Unverified);

	assert!(Empty.certificates().is_empty());

	assert!(Empty.certificates_for_family("FileSystem").is_empty());

	assert_eq!(Empty.fidelity_for("file:read"), Fidelity::Unverified);

	assert!(Empty.suite("Passing").is_none());

	assert_eq!(Report::new(Vec::new()), Empty);

	// A report holding only an empty suite is not exact either.
	let Empty_Suite_Report = Report::new(vec![Empty_Suite.clone()]);

	assert!(!Empty_Suite_Report.is_empty());

	assert_eq!(Empty_Suite_Report.total_checks(), 0);

	assert!(!Empty_Suite_Report.is_exact());

	assert_eq!(Empty_Suite_Report.fidelity(), Fidelity::Unverified);

	assert!(Empty_Suite_Report.certificates().is_empty());

	assert_eq!(
		Empty_Suite_Report.fidelity_for("file:read"),

		Fidelity::Unverified
	);

	assert!(
		Empty_Suite_Report
			.suite("Empty")
			.expect("empty suite is still present")
			.is_empty()
	);

	// Clean report: behavioural FileSystem checks plus structural Routing
	// invariants all pass. The report earns Exact overall, descriptor-style
	// endpoints earn Exact across families, structural-only endpoints stay
	// Unverified.
	let Clean_Behavioural = Suite::new(
		"Behaviour::FileSystem",

		"FileSystem",

		vec![
			Check::Passed("read/binary", "file:read", "FileSystem"),

			Check::Passed("read/uri", "file:read", "FileSystem"),

			Check::Passed("stat/file", "file:stat", "FileSystem"),
		],
	);

	let Clean_Structural = Suite::new(
		"Structure::Routing",

		"Routing",

		vec![
			Check::Passed("file:read/strict", "file:read", "Routing"),

			Check::Passed("rpc:invoke/compatible", "rpc:invoke", "Routing"),

			Check::Passed("rpc:gap/explicit", "rpc:gap", "Routing"),
		],
	)
	.structural();

	let Clean =
		Report::new(vec![Clean_Structural.clone(), Clean_Behavioural.clone()]);

	assert!(!Clean.is_empty());

	assert_eq!(Clean.total_checks(), 6);

	assert_eq!(Clean.passed(), 6);

	assert_eq!(Clean.failed(), 0);

	assert_eq!(Clean.unsupported(), 0);

	assert_eq!(Clean.gaps(), 0);

	assert!(Clean.is_exact());

	assert_eq!(Clean.fidelity(), Fidelity::Exact);

	assert_eq!(Clean.suite("Behaviour::FileSystem").map(Suite::len), Some(3));

	assert_eq!(Clean.suite("Structure::Routing").map(Suite::len), Some(3));

	assert!(Clean.suite("Missing").is_none());

	let Clean_Certificates:Vec<Certificate> = Clean.certificates();

	assert_eq!(Clean_Certificates.len(), 5);

	assert_eq!(Clean_Certificates[0].endpoint, "file:read");

	assert_eq!(Clean_Certificates[0].family, "FileSystem");

	assert_eq!(Clean_Certificates[0].suite, "Behaviour::FileSystem");

	assert_eq!(Clean_Certificates[0].oracle, OracleKind::Behavioural);

	assert_eq!(Clean_Certificates[0].checks, 2);

	assert_eq!(Clean_Certificates[0].passed, 2);

	assert_eq!(Clean_Certificates[0].failed, 0);

	assert_eq!(Clean_Certificates[0].unsupported, 0);

	assert_eq!(Clean_Certificates[0].gaps, 0);

	assert_eq!(Clean_Certificates[0].len(), 2);

	assert!(!Clean_Certificates[0].is_empty());

	assert!(Clean_Certificates[0].is_exact());

	assert!(Clean_Certificates[0].is_behavioural());

	assert_eq!(Clean_Certificates[0].fidelity(), Fidelity::Exact);

	assert_eq!(Clean_Certificates[1].endpoint, "file:read");

	assert_eq!(Clean_Certificates[1].family, "Routing");

	assert_eq!(Clean_Certificates[1].suite, "Structure::Routing");

	assert_eq!(Clean_Certificates[1].oracle, OracleKind::Structural);

	assert_eq!(Clean_Certificates[1].checks, 1);

	assert_eq!(Clean_Certificates[1].passed, 1);

	assert!(!Clean_Certificates[1].is_behavioural());

	assert!(!Clean_Certificates[1].is_exact());

	assert_eq!(Clean_Certificates[1].fidelity(), Fidelity::Unverified);

	assert_eq!(Clean_Certificates[2].endpoint, "file:stat");

	assert_eq!(Clean_Certificates[2].family, "FileSystem");

	assert!(Clean_Certificates[2].is_exact());

	assert_eq!(Clean_Certificates[3].endpoint, "rpc:gap");

	assert_eq!(Clean_Certificates[3].family, "Routing");

	assert!(!Clean_Certificates[3].is_exact());

	assert_eq!(Clean_Certificates[3].fidelity(), Fidelity::Unverified);

	assert_eq!(Clean_Certificates[4].endpoint, "rpc:invoke");

	assert_eq!(Clean_Certificates[4].family, "Routing");

	assert!(!Clean_Certificates[4].is_exact());

	assert_eq!(Clean_Certificates[4].fidelity(), Fidelity::Unverified);

	// Behavioural coverage grants Exact across families; structural-only
	// coverage and unknown endpoints never do.
	assert_eq!(Clean.fidelity_for("file:read"), Fidelity::Exact);

	assert_eq!(Clean.fidelity_for("file:stat"), Fidelity::Exact);

	assert_eq!(Clean.fidelity_for("rpc:invoke"), Fidelity::Unverified);

	assert_eq!(Clean.fidelity_for("rpc:gap"), Fidelity::Unverified);

	assert_eq!(Clean.fidelity_for("absent:endpoint"), Fidelity::Unverified);

	let FileSystem_Certificates = Clean.certificates_for_family("FileSystem");

	assert_eq!(FileSystem_Certificates.len(), 2);

	assert!(
		FileSystem_Certificates
			.iter()
			.all(|certificate| certificate.family == "FileSystem")
	);

	assert!(
		FileSystem_Certificates
			.iter()
			.all(|certificate| certificate.is_exact())
	);

	let Routing_Certificates = Clean.certificates_for_family("Routing");

	assert_eq!(Routing_Certificates.len(), 3);

	assert!(
		Routing_Certificates
			.iter()
			.all(|certificate| certificate.family == "Routing")
	);

	assert!(
		Routing_Certificates.iter().all(|certificate| !certificate.is_exact())
	);

	assert!(Clean.certificates_for_family("Missing").is_empty());

	// Structural-only reports never grant Exact, even when every check
	// passed.
	let Structural_Only = Report::new(vec![
		Suite::new(
			"Structure::Routing",

			"Routing",

			vec![
				Check::Passed("file:read/strict", "file:read", "Routing"),

				Check::Passed("rpc:invoke/compatible", "rpc:invoke", "Routing"),
			],
		)
		.structural(),
	]);

	assert_eq!(Structural_Only.total_checks(), 2);

	assert_eq!(Structural_Only.passed(), 2);

	assert!(!Structural_Only.is_exact());

	assert_eq!(Structural_Only.fidelity(), Fidelity::Unverified);

	assert_eq!(Structural_Only.fidelity_for("file:read"), Fidelity::Unverified);

	assert_eq!(
		Structural_Only.fidelity_for("rpc:invoke"),

		Fidelity::Unverified
	);

	for Certificate in Structural_Only.certificates() {
		assert_eq!(Certificate.oracle, OracleKind::Structural);

		assert_eq!(Certificate.checks, 1);

		assert_eq!(Certificate.passed, 1);

		assert!(!Certificate.is_exact());

		assert_eq!(Certificate.fidelity(), Fidelity::Unverified);
	}

	// Every non-passing verdict prevents Exact for the endpoint and for the
	// report.
	let Blocking:Vec<(Verdict, &str)> = vec![
		(Verdict::Failed("expected 1 got 2".to_string()), "Failed"),

		(Verdict::Unsupported("no oracle".to_string()), "Unsupported"),

		(Verdict::Gap("no implementation".to_string()), "Gap"),
	];

	for (Verdict_Value, Label) in Blocking {
		let Blocked = Report::new(vec![Suite::new(
			"Behaviour::FileSystem",

			"FileSystem",

			vec![
				Check::Passed("ok", "file:x", "FileSystem"),

				Check::new(
					"blocked",

					"file:x",

					"FileSystem",

					Verdict_Value.clone(),
				),
			],
		)]);

		assert_eq!(Blocked.total_checks(), 2, "{Label}");

		assert_eq!(Blocked.passed(), 1, "{Label}");

		assert!(!Blocked.is_exact(), "{Label}");

		assert_eq!(Blocked.fidelity(), Fidelity::Unverified, "{Label}");

		match Label {
			"Failed" => assert_eq!(Blocked.failed(), 1),

			"Unsupported" => assert_eq!(Blocked.unsupported(), 1),

			"Gap" => assert_eq!(Blocked.gaps(), 1),

			_ => unreachable!(),
		}

		assert_eq!(
			Blocked.fidelity_for("file:x"),

			Fidelity::Unverified,

			"{Label}"
		);

		let Certificates = Blocked.certificates();

		assert_eq!(Certificates.len(), 1, "{Label}");

		assert_eq!(Certificates[0].endpoint, "file:x", "{Label}");

		assert_eq!(Certificates[0].family, "FileSystem", "{Label}");

		assert_eq!(Certificates[0].checks, 2, "{Label}");

		assert_eq!(Certificates[0].passed, 1, "{Label}");

		assert_eq!(Certificates[0].oracle, OracleKind::Behavioural, "{Label}");

		assert_eq!(Certificates[0].suite, "Behaviour::FileSystem", "{Label}");

		assert!(!Certificates[0].is_exact(), "{Label}");

		assert_eq!(Certificates[0].fidelity(), Fidelity::Unverified, "{Label}");
	}

	// A single non-passing check is enough to block its endpoint even when it
	// is the only check.
	for Verdict_Value in [
		Verdict::Failed("x".to_string()),

		Verdict::Unsupported("x".to_string()),

		Verdict::Gap("x".to_string()),
	] {
		let Solo = Report::new(vec![Suite::new(
			"Behaviour::FileSystem",

			"FileSystem",

			vec![Check::new("only", "file:solo", "FileSystem", Verdict_Value)],
		)]);

		assert_eq!(Solo.total_checks(), 1);

		assert_eq!(Solo.passed(), 0);

		assert!(!Solo.is_exact());

		assert_eq!(Solo.fidelity_for("file:solo"), Fidelity::Unverified);

		let Certificates = Solo.certificates();

		assert_eq!(Certificates.len(), 1);

		assert_eq!(Certificates[0].passed, 0);

		assert_eq!(Certificates[0].checks, 1);

		assert!(!Certificates[0].is_exact());
	}

	// A Passed in one suite plus a non-passing verdict in another suite for
	// the same endpoint still blocks Exact; suite names are aggregated.
	let Split = Report::new(vec![
		Suite::new(
			"Behaviour::B",

			"FileSystem",

			vec![Check::Unsupported(
				"read/missing-oracle",

				"file:y",

				"FileSystem",

				"oracle absent",
			)],
		),

		Suite::new(
			"Behaviour::A",

			"FileSystem",

			vec![Check::Passed("read/ok", "file:y", "FileSystem")],
		),
	]);

	assert_eq!(Split.total_checks(), 2);

	assert_eq!(Split.passed(), 1);

	assert_eq!(Split.unsupported(), 1);

	assert!(!Split.is_exact());

	assert_eq!(Split.fidelity_for("file:y"), Fidelity::Unverified);

	let Split_Certificates = Split.certificates();

	assert_eq!(Split_Certificates.len(), 1);

	assert_eq!(Split_Certificates[0].suite, "Behaviour::A, Behaviour::B");

	assert_eq!(Split_Certificates[0].checks, 2);

	assert_eq!(Split_Certificates[0].passed, 1);

	assert_eq!(Split_Certificates[0].unsupported, 1);

	assert_eq!(Split_Certificates[0].failed, 0);

	assert_eq!(Split_Certificates[0].gaps, 0);

	assert!(!Split_Certificates[0].is_exact());

	assert_eq!(Split_Certificates[0].fidelity(), Fidelity::Unverified);

	// A failing structural check for a endpoint blocks that endpoint's Exact
	// fidelity and the report's, even when its behavioural family passed.
	let Structural_Failure = Report::new(vec![
		Suite::new(
			"Behaviour::FileSystem",

			"FileSystem",

			vec![Check::Passed("file:z/ok", "file:z", "FileSystem")],
		),

		Suite::new(
			"Structure::Routing",

			"Routing",

			vec![Check::Failed(
				"file:z/route-drift",

				"file:z",

				"Routing",

				"expected Native got Legacy",
			)],
		)
		.structural(),
	]);

	assert_eq!(Structural_Failure.total_checks(), 2);

	assert_eq!(Structural_Failure.passed(), 1);

	assert_eq!(Structural_Failure.failed(), 1);

	assert!(!Structural_Failure.is_exact());

	assert_eq!(Structural_Failure.fidelity(), Fidelity::Unverified);

	assert_eq!(Structural_Failure.fidelity_for("file:z"), Fidelity::Unverified);

	let Failure_Certificates = Structural_Failure.certificates();

	assert_eq!(Failure_Certificates.len(), 2);

	assert_eq!(Failure_Certificates[0].endpoint, "file:z");

	assert_eq!(Failure_Certificates[0].family, "FileSystem");

	assert!(Failure_Certificates[0].is_exact());

	assert_eq!(Failure_Certificates[0].fidelity(), Fidelity::Exact);

	assert_eq!(Failure_Certificates[1].endpoint, "file:z");

	assert_eq!(Failure_Certificates[1].family, "Routing");

	assert_eq!(Failure_Certificates[1].failed, 1);

	assert!(!Failure_Certificates[1].is_exact());

	assert_eq!(Failure_Certificates[1].fidelity(), Fidelity::Unverified);

	// A passing structural check on the same endpoint does not block Exact.
	let Structural_Pass = Report::new(vec![
		Suite::new(
			"Behaviour::FileSystem",

			"FileSystem",

			vec![Check::Passed("file:z/ok", "file:z", "FileSystem")],
		),

		Suite::new(
			"Structure::Routing",

			"Routing",

			vec![Check::Passed("file:z/strict", "file:z", "Routing")],
		)
		.structural(),
	]);

	assert!(Structural_Pass.is_exact());

	assert_eq!(Structural_Pass.fidelity(), Fidelity::Exact);

	assert_eq!(Structural_Pass.fidelity_for("file:z"), Fidelity::Exact);

	// An empty suite anywhere blocks report-level Exact.
	let Empty_Mixed =
		Report::new(vec![Passing_Suite.clone(), Empty_Suite.clone()]);

	assert!(!Empty_Mixed.is_exact());

	assert_eq!(Empty_Mixed.fidelity(), Fidelity::Unverified);

	assert_eq!(Empty_Mixed.fidelity_for("file:read"), Fidelity::Exact);

	let Empty_Structural = Report::new(vec![
		Passing_Suite.clone(),

		Suite::new("Empty::Structure", "Routing", Vec::new()).structural(),
	]);

	assert!(!Empty_Structural.is_exact());

	assert_eq!(Empty_Structural.fidelity(), Fidelity::Unverified);

	assert_eq!(Empty_Structural.fidelity_for("file:read"), Fidelity::Exact);

	// Aggregation across suites in scrambled order: deterministic sorting by
	// (endpoint, family), correct oracle promotion and per-verdict counts.
	let Zeta = Suite::new(
		"Zeta",

		"Routing",

		vec![
			Check::Passed("c/ok", "s:c", "Routing"),

			Check::Passed("a/ok", "s:a", "Routing"),

			Check::Failed("b/bad", "s:b", "Routing", "expected X got Y"),
		],
	);

	let Alpha = Suite::new(
		"Alpha",

		"FileSystem",

		vec![
			Check::Passed("a/first", "s:a", "FileSystem"),

			Check::Unsupported("c/no-oracle", "s:c", "FileSystem", "no oracle"),

			Check::Passed("a/second", "s:a", "FileSystem"),
		],
	);

	let Mid = Suite::new(
		"Mid",

		"FileSystem",

		vec![Check::Passed("a/structural", "s:a", "FileSystem")],
	)
	.structural();

	let Scrambled = Report::new(vec![Zeta.clone(), Alpha.clone(), Mid.clone()]);

	assert_eq!(Scrambled.total_checks(), 7);

	assert_eq!(Scrambled.passed(), 5);

	assert_eq!(Scrambled.failed(), 1);

	assert_eq!(Scrambled.unsupported(), 1);

	assert_eq!(Scrambled.gaps(), 0);

	assert!(!Scrambled.is_exact());

	assert_eq!(Scrambled.fidelity(), Fidelity::Unverified);

	let Sorted_Certificates = Scrambled.certificates();

	assert_eq!(Sorted_Certificates.len(), 5);

	for Pair in Sorted_Certificates.windows(2) {
		assert!(
			(Pair[0].endpoint < Pair[1].endpoint
				|| (Pair[0].endpoint == Pair[1].endpoint
					&& Pair[0].family < Pair[1].family)),

			"certificates out of order: ({}, {}) then ({}, {})",

			Pair[0].endpoint,

			Pair[0].family,

			Pair[1].endpoint,

			Pair[1].family
		);
	}

	assert_eq!(Sorted_Certificates[0].endpoint, "s:a");

	assert_eq!(Sorted_Certificates[0].family, "FileSystem");

	assert_eq!(Sorted_Certificates[0].suite, "Alpha, Mid");

	assert_eq!(Sorted_Certificates[0].oracle, OracleKind::Behavioural);

	assert_eq!(Sorted_Certificates[0].checks, 3);

	assert_eq!(Sorted_Certificates[0].passed, 3);

	assert_eq!(Sorted_Certificates[0].failed, 0);

	assert_eq!(Sorted_Certificates[0].unsupported, 0);

	assert_eq!(Sorted_Certificates[0].gaps, 0);

	assert!(Sorted_Certificates[0].is_exact());

	assert_eq!(Sorted_Certificates[0].fidelity(), Fidelity::Exact);

	assert_eq!(Sorted_Certificates[1].endpoint, "s:a");

	assert_eq!(Sorted_Certificates[1].family, "Routing");

	assert_eq!(Sorted_Certificates[1].suite, "Zeta");

	assert_eq!(Sorted_Certificates[1].checks, 1);

	assert_eq!(Sorted_Certificates[1].passed, 1);

	assert!(Sorted_Certificates[1].is_exact());

	assert_eq!(Sorted_Certificates[2].endpoint, "s:b");

	assert_eq!(Sorted_Certificates[2].family, "Routing");

	assert_eq!(Sorted_Certificates[2].checks, 1);

	assert_eq!(Sorted_Certificates[2].passed, 0);

	assert_eq!(Sorted_Certificates[2].failed, 1);

	assert_eq!(Sorted_Certificates[2].unsupported, 0);

	assert_eq!(Sorted_Certificates[2].gaps, 0);

	assert!(!Sorted_Certificates[2].is_exact());

	assert_eq!(Sorted_Certificates[2].fidelity(), Fidelity::Unverified);

	assert_eq!(Sorted_Certificates[3].endpoint, "s:c");

	assert_eq!(Sorted_Certificates[3].family, "FileSystem");

	assert_eq!(Sorted_Certificates[3].checks, 1);

	assert_eq!(Sorted_Certificates[3].passed, 0);

	assert_eq!(Sorted_Certificates[3].unsupported, 1);

	assert!(!Sorted_Certificates[3].is_exact());

	assert_eq!(Sorted_Certificates[3].fidelity(), Fidelity::Unverified);

	assert_eq!(Sorted_Certificates[4].endpoint, "s:c");

	assert_eq!(Sorted_Certificates[4].family, "Routing");

	assert_eq!(Sorted_Certificates[4].suite, "Zeta");

	assert_eq!(Sorted_Certificates[4].checks, 1);

	assert_eq!(Sorted_Certificates[4].passed, 1);

	assert!(Sorted_Certificates[4].is_exact());

	assert_eq!(Scrambled.fidelity_for("s:a"), Fidelity::Exact);

	assert_eq!(Scrambled.fidelity_for("s:b"), Fidelity::Unverified);

	assert_eq!(Scrambled.fidelity_for("s:c"), Fidelity::Unverified);

	assert_eq!(Scrambled.fidelity_for("s:d"), Fidelity::Unverified);

	let FileSystem_Family = Scrambled.certificates_for_family("FileSystem");

	assert_eq!(FileSystem_Family.len(), 2);

	assert_eq!(FileSystem_Family[0].endpoint, "s:a");

	assert_eq!(FileSystem_Family[1].endpoint, "s:c");

	assert!(
		FileSystem_Family
			.iter()
			.all(|certificate| certificate.family == "FileSystem")
	);

	let Routing_Family = Scrambled.certificates_for_family("Routing");

	assert_eq!(Routing_Family.len(), 3);

	assert_eq!(Routing_Family[0].endpoint, "s:a");

	assert_eq!(Routing_Family[1].endpoint, "s:b");

	assert_eq!(Routing_Family[2].endpoint, "s:c");

	// Repeated calls are deterministic; suite order does not change the
	// certificates because suite names are sorted and counts are additive.
	assert_eq!(Scrambled.certificates(), Sorted_Certificates);

	assert_eq!(Scrambled.certificates(), Scrambled.certificates());

	let Reversed = Report::new(vec![Mid.clone(), Alpha.clone(), Zeta.clone()]);

	assert_eq!(Reversed.certificates(), Sorted_Certificates);

	assert_eq!(
		Reversed.certificates_for_family("FileSystem"),

		FileSystem_Family
	);

	assert_eq!(Reversed.fidelity_for("s:a"), Fidelity::Exact);

	assert_eq!(Reversed.fidelity_for("s:c"), Fidelity::Unverified);

	assert_eq!(Reversed.total_checks(), Scrambled.total_checks());

	assert_eq!(Reversed.passed(), Scrambled.passed());

	assert_eq!(Reversed.failed(), Scrambled.failed());

	assert_eq!(Reversed.unsupported(), Scrambled.unsupported());

	assert_eq!(Reversed.gaps(), Scrambled.gaps());

	// The report's suite lookup returns the stored suite, including its
	// oracle kind.
	let Found_Alpha = Scrambled.suite("Alpha").expect("Alpha suite");

	assert_eq!(Found_Alpha.family, "FileSystem");

	assert_eq!(Found_Alpha.len(), 3);

	assert_eq!(Found_Alpha.checks(), Alpha.checks());

	assert!(Found_Alpha.is_behavioural());

	assert!(Scrambled.suite("Mid").expect("Mid suite").is_structural());

	assert!(Scrambled.suite("Zeta").expect("Zeta suite").is_behavioural());

	assert!(Scrambled.suite("Gamma").is_none());

	// merge and extend append suites without upgrading verdicts.
	let Merged = Report::new(vec![Zeta.clone()])
		.merge(Report::new(vec![Alpha.clone(), Mid.clone()]));

	assert_eq!(Merged.certificates(), Sorted_Certificates);

	assert_eq!(Merged.total_checks(), 7);

	assert_eq!(Merged.passed(), 5);

	assert_eq!(Merged.failed(), 1);

	assert_eq!(Merged.unsupported(), 1);

	assert!(!Merged.is_exact());

	let mut Extended = Report::default();

	Extended.extend(vec![Zeta.clone()]);

	assert_eq!(Extended.total_checks(), 3);

	assert!(!Extended.is_exact());

	Extended.extend(vec![Alpha.clone(), Mid.clone()]);

	assert_eq!(Extended.certificates(), Sorted_Certificates);

	assert_eq!(Extended.total_checks(), 7);

	assert!(!Extended.is_exact());

	// Merging clean behavioural reports stays exact; merging in a structural
	// failure stops being exact.
	let Clean_Merged = Report::new(vec![Clean_Behavioural.clone()])
		.merge(Report::new(vec![Clean_Structural.clone()]));

	assert!(Clean_Merged.is_exact());

	assert_eq!(Clean_Merged.fidelity(), Fidelity::Exact);

	assert_eq!(Clean_Merged.certificates(), Clean.certificates());

	let Broken_Merge = Clean_Merged.merge(Report::new(vec![Suite::new(
		"Behaviour::Extra",

		"FileSystem",

		vec![Check::Gap(
			"extra/missing",

			"file:extra",

			"FileSystem",

			"no implementation",
		)],
	)]));

	assert_eq!(Broken_Merge.total_checks(), 7);

	assert_eq!(Broken_Merge.gaps(), 1);

	assert!(!Broken_Merge.is_exact());

	assert_eq!(Broken_Merge.fidelity_for("file:extra"), Fidelity::Unverified);

	assert_eq!(Broken_Merge.fidelity_for("file:read"), Fidelity::Exact);

	// Case-variant spellings of one (endpoint, family) certify one canonical
	// group: every check is summed so distinct routes stay counted, the
	// smallest raw spelling is the canonical endpoint and family, and lookups
	// match ASCII case-insensitively.
	let Case_Routing = Suite::new(
		"Routing::Policy",

		"Routing",

		vec![
			Check::Passed("upper/reveal", "Window.RevealRange", "Routing"),

			Check::Passed("lower/reveal", "window.revealRange", "Routing"),

			Check::Passed("mixed/reveal", "Window.RevealRange", "routing"),

			Check::Passed("upper/show", "Window.ShowTextDocument", "Routing"),

			Check::Passed("lower/show", "window.showTextDocument", "Routing"),

			Check::Passed("distinct/open", "Window.OpenUri", "Routing"),

			Check::Passed("upper/beh", "Window.Behavioural", "Routing"),
		],
	)
	.structural();

	let Case_Behavioural = Suite::new(
		"Behaviour::Certify",

		"Routing",

		vec![Check::Passed("lower/beh", "window.behavioural", "Routing")],
	);

	let Case_Report =
		Report::new(vec![Case_Behavioural.clone(), Case_Routing.clone()]);

	let Case_Certificates = Case_Report.certificates();

	assert_eq!(Case_Certificates.len(), 4);

	let Case_Rows:Vec<(&str, &str, usize, usize, OracleKind, &str)> =
		Case_Certificates
			.iter()
			.map(|Certificate| {
				(
					Certificate.endpoint.as_str(),

					Certificate.family.as_str(),

					Certificate.checks,

					Certificate.passed,

					Certificate.oracle,

					Certificate.suite.as_str(),
				)
			})
			.collect();

	assert_eq!(
		Case_Rows,

		vec![
			(
				"Window.Behavioural",

				"Routing",

				2,

				2,

				OracleKind::Behavioural,

				"Behaviour::Certify, Routing::Policy"
			),

			(
				"Window.OpenUri",

				"Routing",

				1,

				1,

				OracleKind::Structural,

				"Routing::Policy"
			),

			(
				"Window.RevealRange",

				"Routing",

				3,

				3,

				OracleKind::Structural,

				"Routing::Policy"
			),

			(
				"Window.ShowTextDocument",

				"Routing",

				2,

				2,

				OracleKind::Structural,

				"Routing::Policy"
			),
		]
	);

	assert!(Case_Certificates[0].is_exact());

	assert_eq!(Case_Certificates[0].fidelity(), Fidelity::Exact);

	assert_eq!(Case_Report.fidelity_for("window.behavioural"), Fidelity::Exact);

	assert_eq!(Case_Report.fidelity_for("WINDOW.BEHAVIOURAL"), Fidelity::Exact);

	assert_eq!(
		Case_Report.fidelity_for("window.revealRange"),

		Fidelity::Unverified
	);

	assert_eq!(Case_Report.certificates_for_family("routing").len(), 4);

	assert_eq!(
		Report::new(vec![Case_Routing, Case_Behavioural]).certificates(),

		Case_Certificates
	);
}

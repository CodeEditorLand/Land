//! # Hosted::Platform::Process::Test::Classify_Refuses_Self_And_Unverified_Or_Foreign_Shape: classify refuses self and unverified or foreign shapes

#[test]
fn Fn() {
	let Expected = Expected_Node();

	let mut Self_Process = Observed_Stale();

	Self_Process.PID = 100;

	assert_eq!(
		Classify(&Self_Process, &Expected, 100, true),
		Verdict::Self_Process
	);

	let Mutations: [(&str, fn(&mut Observed), Verdict); 7] = [
		("missing image", |Value| Value.Image = None, Verdict::Unverified),
		(
			"missing command line",
			|Value| Value.Command_Line = None,
			Verdict::Unverified,
		),
		(
			"missing creation time",
			|Value| Value.Created_At = None,
			Verdict::Unverified,
		),
		(
			"foreign image",
			|Value| {
				Value.Image =
					Some(String::from(r"C:\Windows\System32\svchost.exe"))
			},
			Verdict::Foreign_Image,
		),
		(
			"foreign command line",
			|Value| {
				Value.Command_Line = Some(String::from(
					"\"C:\\Program Files\\nodejs\\node.exe\" server.js",
				))
			},
			Verdict::Foreign_Command_Line,
		),
		(
			"newer than bound",
			|Value| Value.Created_At = Some(1_000_000),
			Verdict::Newer_Than_Bound,
		),
		(
			"later than bound",
			|Value| Value.Created_At = Some(1_000_001),
			Verdict::Newer_Than_Bound,
		),
	];

	for (Name, Mutate, Wanted) in Mutations {
		let mut Candidate = Observed_Stale();

		Mutate(&mut Candidate);

		assert_eq!(
			Classify(&Candidate, &Expected, 100, true),
			Wanted,
			"{Name}"
		);
	}

	let Empty = Expected {
		Image: String::new(),

		Command_Line_Fragments: Vec::new(),

		Created_Before: 1_000_000,
	};

	assert_eq!(
		Classify(&Observed_Stale(), &Empty, 100, true),
		Verdict::Unverified
	);
}

use crate::Platform::Process::Verify::Classify::Fn as Classify;
use crate::Platform::Process::Verify::Expected::Struct as Expected;
use crate::Platform::Process::Verify::Observed::Struct as Observed;
use crate::Platform::Process::Verify::Verdict::Enum as Verdict;

use super::Expected_Node::Fn as Expected_Node;
use super::Observed_Stale::Fn as Observed_Stale;

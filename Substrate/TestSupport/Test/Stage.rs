//! # TestSupport::Test::Stage: shared Hosted stage-cache marker fixtures
//!
//! ## Contract
//!
//! - `Marker_For::Fn`, `Marker_Count::Fn`, `Bumped_*::Fn` and `Probe_Why::Fn`
//!   read, count, bump and probe one recorded `Hosted::Stage::Cache` marker
//!   written through the shared manager without recording or evicting.
//!
//! ## Limits
//!
//! - Uses one scratch root under the OS temp directory and restores the two
//!   `LAND_SHARED_CACHE` / `LAND_REACTOR_BUILD` variables it isolates.

use Hosted::Stage::{
	Cache::{
		Digest_Outputs,
		Identity,
		Manager_Of,
		Marker,
		Output,
		Output_State,
	},
	Cache_Status,
	Emit,
	Record,
	Why_Rebuilt,
};

use TestSupport::Stage::{
	Bumped_Configuration,
	Bumped_Generator,
	Bumped_Input,
	Capture,
	Marker_Count,
	Marker_For,
	Probe_Why,
};

#[test]
fn Fn() {

	let Root = TestSupport::Scratch::Dir::Fn("test-support-stage", "marker");

	let _Environment = TestSupport::Environment::Cache::Fn(&Root, true);

	let Identity = Identity::New("test-stage", "slot", "generator-v1")
		.With_Input("input-digest")
		.With_Configuration("configuration-digest");

	assert_eq!(Marker_Count::Fn(&Root, "test-stage", "slot"), 0);

	assert!(Marker_For::Fn(&Root, "test-stage", "slot").is_none());

	let Outputs = vec![Output {
		At: Root.join("out.txt").display().to_string(),

		Digest: String::from("digest"),
	}];

	let Recorded = Marker::New(
		"Test.Stage",

		&Identity,

		&Digest_Outputs(&Outputs),

		Outputs,
	);

	Manager_Of(&Root)
		.Write(&Identity.Key().expect("valid identity"), &Recorded)
		.expect("write stage marker");

	assert_eq!(Marker_Count::Fn(&Root, "test-stage", "slot"), 1);

	let (Read_Identity, Read_Marker) =
		Marker_For::Fn(&Root, "test-stage", "slot").expect("recorded marker");

	assert_eq!(Read_Identity, Identity);

	assert_eq!(Read_Marker, Recorded);

	let Absent = Identity::New("test-stage", "absent", "generator-v1")
		.With_Input("input-digest")
		.With_Configuration("configuration-digest");

	let (Cold_Cache, Cold_Why) =
		Probe_Why::Fn(&Root, &Absent, |_| Output_State::Current);

	assert_eq!(Cold_Cache, Cache_Status::Miss);

	assert_eq!(Cold_Why, Why_Rebuilt::Cold);

	let (Hit_Cache, Hit_Why) =
		Probe_Why::Fn(&Root, &Identity, |_| Output_State::Current);

	assert_eq!(Hit_Cache, Cache_Status::Hit);

	assert_eq!(Hit_Why, Why_Rebuilt::Current);

	let Generator = Bumped_Generator::Fn(&Identity);

	assert_eq!(Generator.Generator, "generator-v1+next");

	assert_eq!(Generator.Input_Digest, Identity.Input_Digest);

	assert_eq!(Generator.Configuration_Digest, Identity.Configuration_Digest);

	let Configuration = Bumped_Configuration::Fn(&Identity);

	assert_eq!(Configuration.Configuration_Digest, "configuration-digest+next");

	assert_eq!(Configuration.Generator, Identity.Generator);

	let Input = Bumped_Input::Fn(&Identity);

	assert_eq!(Input.Input_Digest, "input-digest+next");

	assert_eq!(Input.Configuration_Digest, Identity.Configuration_Digest);

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn Capture() {

	let _Serial = TestSupport::Serial::Fn();

	let _Guard = Capture::Guard::Install();

	Capture::Clear::Fn();

	let First = Record {
		Stage: String::from("Test.Capture"),

		Owner: String::from("Test"),

		Timestamp_Millis: 0,

		Wall_Millis: 0,

		CPU_Millis: None,

		Peak_Memory_Bytes: None,

		Input_Digest: None,

		Output_Digest: None,

		Cache: Cache_Status::Hit,

		Why_Rebuilt: Why_Rebuilt::Current,

		Changed: false,

		Success: true,
	};

	let mut Second = First.clone();

	Second.Stage = String::from("Test.Capture.Later");

	Emit(First.clone());

	Emit(Second.clone());

	assert_eq!(Capture::Last::Fn("Test.Capture"), First);

	assert_eq!(Capture::Last::Fn("Test.Capture.Later"), Second);

	assert_eq!(Capture::All::Fn(), vec![First.clone(), Second.clone()]);

	Capture::Clear::Fn();

	assert!(
		std::panic::catch_unwind(|| Capture::Last::Fn("Test.Capture")).is_err()
	);
}

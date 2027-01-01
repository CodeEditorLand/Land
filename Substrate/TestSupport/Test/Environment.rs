//! # TestSupport::Test::Environment: shared environment, serial and scratch-write helpers
//!
//! ## Contract
//!
//! - `Environment::Set::Fn` sets or removes one variable and restores the exact
//!   prior value on drop.
//! - `Environment::Cache::Fn` sets `LAND_SHARED_CACHE` and `LAND_REACTOR_BUILD`
//!   for a scratch root and restores both on drop.
//! - `Serial::Fn` acquires the per-binary serialization mutex.
//! - `Scratch::Write::Fn` creates parent directories, writes the file and
//!   returns its path; `Scratch::Temp::Fn` returns a scratch directory guard
//!   removed on drop.
//!
//! ## Limits
//!
//! - Uses one scratch root under the OS temp directory and restores every
//!   environment variable it touches.

#[test]
fn Fn() {

	let _Serial = TestSupport::Serial::Fn();

	let Root =
		TestSupport::Scratch::Dir::Fn("test-support-environment", "guards");

	let At = TestSupport::Scratch::Write::Fn(&Root, "nested/one.txt", "alpha");

	assert_eq!(std::fs::read_to_string(&At).expect("read fixture"), "alpha");

	let Original = std::env::var_os("TEST_SUPPORT_PROBE");

	{
		let _Set = TestSupport::Environment::Set::Fn(
			"TEST_SUPPORT_PROBE",

			Some("value"),
		);

		assert_eq!(std::env::var("TEST_SUPPORT_PROBE").expect("set"), "value");
	}

	assert_eq!(std::env::var_os("TEST_SUPPORT_PROBE"), Original);

	{
		let _Unset =
			TestSupport::Environment::Set::Fn("TEST_SUPPORT_PROBE", None);

		assert!(std::env::var_os("TEST_SUPPORT_PROBE").is_none());
	}

	assert_eq!(std::env::var_os("TEST_SUPPORT_PROBE"), Original);

	let Original_Shared = std::env::var_os("LAND_SHARED_CACHE");

	let Original_Reactor = std::env::var_os("LAND_REACTOR_BUILD");

	{
		let _Enabled = TestSupport::Environment::Cache::Fn(&Root, true);

		assert_eq!(std::env::var("LAND_REACTOR_BUILD").expect("enabled"), "1");

		assert!(
			std::env::var("LAND_SHARED_CACHE")
				.expect("shared")
				.ends_with("build-reactor")
		);
	}

	assert_eq!(std::env::var_os("LAND_SHARED_CACHE"), Original_Shared);

	assert_eq!(std::env::var_os("LAND_REACTOR_BUILD"), Original_Reactor);

	{
		let _Disabled = TestSupport::Environment::Cache::Fn(&Root, false);

		assert_eq!(std::env::var("LAND_REACTOR_BUILD").expect("disabled"), "0");
	}

	assert_eq!(std::env::var_os("LAND_REACTOR_BUILD"), Original_Reactor);

	let Temp = TestSupport::Scratch::Temp::Fn(
		"test-support-environment",

		"temp-guard",
	);

	let Guarded = Temp.Root.clone();

	assert!(Guarded.is_dir());

	TestSupport::Scratch::Write::Fn(&Temp.Root, "one.txt", "alpha");

	drop(Temp);

	assert!(!Guarded.exists());

	TestSupport::Scratch::Clean::Fn(&Root);
}

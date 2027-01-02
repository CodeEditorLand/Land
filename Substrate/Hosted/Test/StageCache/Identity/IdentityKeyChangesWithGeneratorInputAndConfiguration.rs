//! # Hosted::Test::StageCache::Identity::IdentityKeyChangesWithGeneratorInputAndConfiguration: identity key changes with generator, input and configuration
//!
//! ## Contract
//!
//! - `Fn`: the key identity changes with generator/owner version, input digest
//!   and configuration digest; an incomplete identity is refused.

/// The cache key changes with generator, input and configuration, and an
/// incomplete identity is refused.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let Base = crate::Harness::IdentityOf::Fn(
		"generator/1",
		"input-a",
		"configuration-a",
	);

	assert!(Base.Valid());

	assert!(Base.Key().is_ok());

	assert_ne!(
		Base.Key().expect("base key"),
		crate::Harness::IdentityOf::Fn(
			"generator/2",
			"input-a",
			"configuration-a"
		)
		.Key()
		.expect("generator key")
	);

	assert_ne!(
		Base.Key().expect("base key"),
		crate::Harness::IdentityOf::Fn(
			"generator/1",
			"input-b",
			"configuration-a"
		)
		.Key()
		.expect("input key")
	);

	assert_ne!(
		Base.Key().expect("base key"),
		crate::Harness::IdentityOf::Fn(
			"generator/1",
			"input-a",
			"configuration-b"
		)
		.Key()
		.expect("configuration key")
	);

	assert!(
		Identity::New("test-stage", "slot", "generator/1")
			.With_Input("input-a")
			.Key()
			.is_err()
	);
}

use Hosted::Stage::Cache::Identity;

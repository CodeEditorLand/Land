//! Hosted::Test::StageCache::Identity::DigestOutputsIsOrderSensitiveAndMatchesRecordedMarker: canonical output digest order sensitivity and recorded marker
//!
//! ## Contract
//!
//! - `Fn`: the canonical output digest is deterministic, order-sensitive and
//!   matches `Hosted::Stage::Digest_Parts` over the recorded `At` and
//!   `Digest` rows.

/// The canonical output digest is deterministic, order-sensitive and matches
/// the recorded rows.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	let First = Output { At: String::from("a"), Digest: String::from("1") };

	let Second = Output { At: String::from("b"), Digest: String::from("2") };

	let Forward = vec![First.clone(), Second.clone()];

	let Reverse = vec![Second, First];

	assert_eq!(Digest_Outputs(&Forward), Digest_Outputs(&Forward));

	assert_ne!(Digest_Outputs(&Forward), Digest_Outputs(&Reverse));

	assert_eq!(Digest_Outputs(&[]), Digest_Outputs(&[]));

	assert_eq!(
		Digest_Outputs(&Forward),
		Hosted::Stage::Digest_Parts(&["a\t1", "b\t2"])
	);
}

use Hosted::Stage::Cache::{
	Digest_Outputs,
	Output,
};

//! # Kernel::Test::Identity::Sealed_Refuses_A_Mismatched_Digest: sealed
//!
//! ## Contract
//!
//! - `Sealed::Fn(<Subject>, <ID>, <Stored>, <Computed>)` refuses a digest
//!   mismatch naming the stored and computed digests.

#[test]
fn Fn() {

	assert!(Identity::Sealed::Fn("row", "id", "d", "d").is_ok());

	let Fault = Identity::Sealed::Fn("row", "id", "a", "b").unwrap_err();

	assert!(Fault.contains("digest `a` != computed `b`"), "got: {Fault}");
}

use Kernel::Identity;

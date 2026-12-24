//! # Kernel::Test::Refusal::Empty_Detail_Is_Reported: empty detail
//!
//! ## Contract
//!
//! - An empty detail renders as `<Kind>: ` and `Is_Empty()` is true.

use Kernel::Refusal::{
	Kind::Enum as Kind,
	Struct as Refusal,
};

#[test]
fn Fn() {
	let One = Refusal::New(Kind::Invalid, "");

	assert!(One.Is_Empty());

	assert_eq!(One.Text(), "invalid: ");
}

//! # Kernel::Test::Refusal::New_Keeps_Kind_And_Detail: construction
//!
//! ## Contract
//!
//! - `New(<Kind>, <Detail>)` keeps both the kind and the detail.

#[test]
fn Fn() {
	let One = Refusal::New(Kind::Conflict, "two writers");

	assert_eq!(One.Kind, Kind::Conflict);

	assert_eq!(One.Detail, "two writers");

	assert!(!One.Is_Empty());
}

use Kernel::Refusal::{
	KernelRefusal as Refusal,
	Kind::RefusalKindEnum as Kind,
};

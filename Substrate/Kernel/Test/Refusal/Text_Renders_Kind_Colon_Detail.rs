//! # Kernel::Test::Refusal::Text_Renders_Kind_Colon_Detail: text rendering
//!
//! ## Contract
//!
//! - `Text()` renders as `<Kind>: <Detail>`.

#[test]
fn Fn() {
	assert_eq!(
		Refusal::New(Kind::Missing, "store absent").Text(),
		"missing: store absent"
	);
}

use Kernel::Refusal::{
	KernelRefusal as Refusal,
	Kind::RefusalKindEnum as Kind,
};

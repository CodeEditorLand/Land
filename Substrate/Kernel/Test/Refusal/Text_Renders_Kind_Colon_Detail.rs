//! # Kernel::Test::Refusal::Text_Renders_Kind_Colon_Detail: text rendering
//!
//! ## Contract
//!
//! - `Text()` renders as `<Kind>: <Detail>`.

use Kernel::Refusal::{
	Kind::Enum as Kind,
	Struct as Refusal,
};

#[test]
fn Fn() {
	assert_eq!(
		Refusal::New(Kind::Missing, "store absent").Text(),
		"missing: store absent"
	);
}

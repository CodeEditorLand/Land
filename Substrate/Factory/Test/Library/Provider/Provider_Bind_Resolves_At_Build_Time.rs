//! # Factory::Test::Library::Provider::Provider_Bind_Resolves_At_Build_Time: bind resolution
//!
//! ## Contract
//!
//! - `T!(Bind("enabled"))` resolves through the provider to `true` and the call
//!   is removed.

#[test]
fn Fn() {

	let Out = Factory::Expand::WithProvider::Fn(
		r#"//! doc
use Factory::T;

fn f() -> bool {
	T!(Bind("enabled"))
}
"#,
		&[],

		"test.rs",

		&Flags,
	)
	.expect("expansion");

	assert!(!Out.contains("T!("), "{Out}");

	assert!(Out.contains("true"), "{Out}");
}

use crate::Support::Flags::Struct as Flags;

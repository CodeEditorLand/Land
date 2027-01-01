//! # Factory::Test::Library::Provider::Missing_Provider_Bind_Refuses_By_Key: missing bind
//!
//! ## Contract
//!
//! - A missing provider key MUST be refused naming the key.

#[test]
fn Fn() {

	let Why = Factory::Expand::WithProvider::Fn(
		r#"fn f() -> bool {
	T!(Bind("absent"))
}
"#,
		&[],

		"test.rs",

		&Flags,
	)
	.expect_err("missing bind must refuse");

	assert!(Why.contains("no provider value"), "{Why}");

	assert!(Why.contains("absent"), "{Why}");
}

use crate::Support::Flags::Struct as Flags;

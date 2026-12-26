//! # Factory::Test::Library::Declaration::Errors_Refuse_Duplicates: duplicate errors
//!
//! ## Contract
//!
//! - Duplicate error codes and duplicate error names MUST be refused as
//!   declared twice.

#[test]
fn Fn() {

	let Why = Declaration::Errors::Fn(r#"
		Declare! { Error First { Code: "Land.Maintain.One", Message: "first message" } }
		Declare! { Error Second { Code: "Land.Maintain.One", Message: "second message" } }
	"#)
		.expect_err("duplicate code refused");

	assert!(Why.contains("declared twice"), "{Why}");

	let Why = Declaration::Errors::Fn(r#"
		Declare! { Error Same { Code: "Land.Maintain.One", Message: "first message" } }
		Declare! { Error Same { Code: "Land.Maintain.Two", Message: "second message" } }
	"#)
		.expect_err("duplicate name refused");

	assert!(Why.contains("declared twice"), "{Why}");
}

use Factory::Declaration;

//! # Kernel::Test::Identity::One_Of_Refuses_An_Unknown_Value_By_Name: one of
//!
//! ## Contract
//!
//! - `OneOf::Fn(<Subject>, <ID>, <Field>, <Value>, <Allowed>)` refuses a value
//!   outside the allowed set naming `<Field>`.

#[test]
fn Fn() {

	assert!(Identity::OneOf::Fn("row", "id", "Kind", "x", &["x", "y"]).is_ok());

	let Fault =
		Identity::OneOf::Fn("row", "id", "Kind", "z", &["x", "y"]).unwrap_err();

	assert!(Fault.contains("unknown Kind"), "got: {Fault}");
}

use Kernel::Identity;

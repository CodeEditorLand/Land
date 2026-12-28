//! # Kernel::Test::Identity::Require_Refuses_A_Missing_Field_By_Name: require
//!
//! ## Contract
//!
//! - `Require::Fn(<Subject>, <Fields>)` refuses a missing or empty field naming
//!   that field.

#[test]
fn Fn() {

	let Fault =
		Identity::Require::Fn("row", &[("A", "1"), ("B", "")]).unwrap_err();

	assert!(Fault.contains("needs a B"), "got: {Fault}");

	assert!(Identity::Require::Fn("row", &[("A", "1")]).is_ok());
}

use Kernel::Identity;

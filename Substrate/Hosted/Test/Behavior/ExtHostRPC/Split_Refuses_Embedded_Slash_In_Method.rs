//! # Hosted::Test::Behavior::ExtHostRPC::Split_Refuses_Embedded_Slash_In_Method: surface split refusal
//!
//! ## Contract
//!
//! - `ExtHostRPC::Split` MUST refuse a method segment containing `/`.

/// `ExtHostRPC::Split` refuses a method segment containing `/`.
#[test]
fn Fn() {

	assert_eq!(
		ExtHostRPC::Split::Fn("ExtHostRPC/Main"),

		Some(("Main".to_string(), None))
	);

	assert_eq!(
		ExtHostRPC::Split::Fn("ExtHostRPC/Main/$foo"),

		Some(("Main".to_string(), Some("$foo".to_string())))
	);

	assert_eq!(ExtHostRPC::Split::Fn("ExtHostRPC/Main/$foo/extra"), None);

	assert_eq!(ExtHostRPC::Split::Fn("ExtHostRPC/Main/foo"), None);
}

use Hosted::ExtHostRPC;

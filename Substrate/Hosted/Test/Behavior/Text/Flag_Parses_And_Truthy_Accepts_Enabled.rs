//! # Hosted::Test::Behavior::Text::Flag_Parses_And_Truthy_Accepts_Enabled: flag parses and truthy accepts enabled

#[test]
fn Fn() {
	assert_eq!(Flag(" TRUE "), Some(true));

	assert_eq!(Flag("0"), Some(false));

	assert_eq!(Flag("maybe"), None);

	assert!(Truthy("Enabled"));

	assert!(Truthy(" on "));

	assert!(!Truthy("false"));

	assert!(!Truthy(""));
}

use Hosted::Text::{Flag::Parse as Flag, Truthy::Fn as Truthy};

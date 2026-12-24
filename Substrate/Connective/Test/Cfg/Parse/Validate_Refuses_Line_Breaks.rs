//! # Connective::Test::Cfg::Validate_Refuses_Line_Breaks

use Compositional::Cfg::Cfg::Struct as Cfg;

#[test]
fn Fn() {
	let mut Bad = Cfg::New();

	Bad.Flag("bad\nname");

	assert!(Bad.Validate().is_err());

	let mut Good = Cfg::New();

	Good.Flag("good");

	assert!(Good.Validate().is_ok());
}

//! # Connective::Test::Cfg::Remove_Drops_A_Flag

use Compositional::Cfg::Cfg::Struct as Cfg;

#[test]
fn Fn() {
	let mut Set = Cfg::From_Names(&["alpha", "beta"]);

	Set.Remove("alpha");

	assert!(!Set.Matches("alpha"));

	assert!(Set.Has("beta"));
}

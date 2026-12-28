//! # Connective::Test::Regime::Every_Declared_Token_Is_Known

#[test]
fn Fn() {

	for (Axis, Values) in Regime::Axes() {
		for Value in Values {
			assert!(Regime::Known(Axis, Value), "`{Axis}={Value}` is declared");
		}
	}

	assert_eq!(Regime::TierIPC::Node, "Node");

	assert!(Regime::TierIPC::Contains("NodeDeferred"));

	assert!(!Regime::TierIPC::Contains("Tauri"));
}

use Compositional::Regime;

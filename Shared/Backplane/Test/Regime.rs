//! Regime axis tokens: declared values, `Axes()`, `Known` and `Check`.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Backplane::Regime;

#[test]
fn Every_Declared_Token_Is_Known() {
	for (Axis, Values) in Regime::Axes() {
		for Value in Values {
			assert!(
				Regime::Known(Axis, Value),
				"`{Axis}={Value}` is declared"
			);
		}
	}

	assert_eq!(Regime::TierIPC::Node, "Node");
	assert!(Regime::TierIPC::Contains("NodeDeferred"));
	assert!(!Regime::TierIPC::Contains("Tauri"));
}

#[test]
fn Check_Accepts_Declared_And_Refuses_Unknown() {
	assert!(
		Regime::Check(&[
			String::from("TierIPC=Node"),
			String::from("TierSchemeAssets=FileSystem"),
		])
		.is_ok()
	);

	assert!(Regime::Check(&[String::from("TierIPC")]).is_err());

	assert!(Regime::Check(&[String::from("TierIPC=Tauri")]).is_err());

	assert!(Regime::Check(&[String::from("Nope=Node")]).is_err());
}

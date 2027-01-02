//! # Connective::Test::Regime::Check_Accepts_Declared_And_Refuses_Unknown: check accepts declared and refuses unknown

#[test]
fn Fn() {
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

use Compositional::Regime;

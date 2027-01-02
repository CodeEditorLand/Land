//! # Spatial::Test::Path::Fold_Case_Follows_Compile_Target: fold case follows compile target

#[test]
fn Fn() {
	#[cfg(target_os = "linux")]
	{
		assert_eq!(&*Fold_Case("Src/App.Rs"), "Src/App.Rs");

		assert!(matches!(
			Fold_Case("Src/App.Rs"),
			std::borrow::Cow::Borrowed(_)
		));
	}

	#[cfg(not(target_os = "linux"))]
	{
		assert_eq!(&*Fold_Case("Src/App.Rs"), "src/app.rs");

		assert!(matches!(Fold_Case("Src/App.Rs"), std::borrow::Cow::Owned(_)));
	}
}

use Spatial::Path::Fold_Case::Fn as Fold_Case;

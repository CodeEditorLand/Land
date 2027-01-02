//! # Spatial::Test::Path::Ignore_Case_Follows_Compile_Target: ignore case follows compile target

#[test]
fn Fn() {
	#[cfg(target_os = "linux")]
	assert!(!Ignore_Case);

	#[cfg(not(target_os = "linux"))]
	assert!(Ignore_Case);
}

use Spatial::Path::Ignore_Case::Const as Ignore_Case;

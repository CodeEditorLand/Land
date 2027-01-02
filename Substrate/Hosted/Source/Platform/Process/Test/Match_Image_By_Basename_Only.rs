//! # Hosted::Platform::Process::Test::Match_Image_By_Basename_Only: match image by basename only

#[test]
fn Fn() {
	assert!(Image_Matches(
		"node.exe",
		r"C:\Program Files\nodejs\node.exe",
		true
	));

	assert!(Image_Matches("/usr/bin/node", "node", false));

	assert!(Image_Matches("node.exe", "NODE.EXE", true));

	assert!(!Image_Matches("node.exe", "NODE.EXE", false));

	assert!(!Image_Matches("node.exe", "node", true));

	assert!(!Image_Matches("", "node.exe", true));

	assert!(!Image_Matches("node.exe", "", true));
}

use crate::Platform::Process::Verify::Image_Matches::Fn as Image_Matches;

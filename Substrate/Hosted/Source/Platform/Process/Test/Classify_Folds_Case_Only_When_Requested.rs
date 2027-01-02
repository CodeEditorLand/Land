//! # Hosted::Platform::Process::Test::Classify_Folds_Case_Only_When_Requested: classify folds case only when requested

#[test]
fn Fn() {
	let mut Upper = Observed_Stale();

	Upper.Image = Some(String::from(r"C:\NODEJS\NODE.EXE"));

	Upper.Command_Line =
		Some(String::from("\"C:\\nodejs\\NODE.EXE\" BOOTSTRAP-COCOON.JS"));

	assert_eq!(
		Classify(&Upper, &Expected_Node(), 100, true),
		Verdict::Stale
	);

	assert_eq!(
		Classify(&Upper, &Expected_Node(), 100, false),
		Verdict::Foreign_Image
	);
}

use crate::Platform::Process::Verify::Classify::Fn as Classify;
use crate::Platform::Process::Verify::Verdict::Enum as Verdict;

use super::Expected_Node::Fn as Expected_Node;
use super::Observed_Stale::Fn as Observed_Stale;

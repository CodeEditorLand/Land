//! # Hosted::Platform::Process::Test::Terminate_Windows_Tree_Without_A_Job: terminate Windows tree without a job

#[cfg(windows)]
#[test]
fn Fn() {
	let Marker = "tree-termination-marker";

	let mut Child = Windows_Script_Command(&Tree_Marker_Script(Marker));

	let PID = Child.id();

	let Descendants = Wait_For_Descendants(PID);

	assert!(
		!Descendants.is_empty(),
		"outer powershell should have a grandchild"
	);

	let Signalled = Terminate_Tree(PID, Duration::from_millis(50));

	assert!(
		Signalled >= 2,
		"expected root and grandchild, got {Signalled}"
	);

	assert!(Wait_Dead(PID), "root {PID} survived Terminate_Tree");

	for Grandchild in Descendants {
		assert!(
			Wait_Dead(Grandchild),
			"grandchild {Grandchild} survived Terminate_Tree"
		);
	}

	let _ = Child.wait();

	// PID 0 and self are refused.
	assert_eq!(Terminate_Tree(0, Duration::from_millis(10)), 0);

	assert_eq!(
		Terminate_Tree(std::process::id(), Duration::from_millis(10)),
		0
	);
}

use std::time::Duration;

use crate::Platform::Process::Native::Terminate_Tree::Fn as Terminate_Tree;

#[cfg(windows)]
use super::{
	Tree_Marker_Script::Fn as Tree_Marker_Script,
	Wait_Dead::Fn as Wait_Dead,
	Wait_For_Descendants::Fn as Wait_For_Descendants,
	Windows_Script_Command::Fn as Windows_Script_Command,
};

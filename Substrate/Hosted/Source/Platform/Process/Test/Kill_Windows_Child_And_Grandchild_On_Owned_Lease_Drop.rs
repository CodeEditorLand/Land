//! # Hosted::Platform::Process::Test::Kill_Windows_Child_And_Grandchild_On_Owned_Lease_Drop: kill Windows child and grandchild on owned lease drop

#[cfg(windows)]
#[test]
fn Fn() {
	let Marker = "owned-lease-marker";

	let mut Child = Windows_Script_Command(&Tree_Marker_Script(Marker));

	let PID = Child.id();

	let Lease =
		Lease::Attach(PID, Policy::Owned, Duration::from_millis(100))
			.expect("owned lease attaches");

	assert!(Lease.Is_Enforced());

	assert_eq!(Lease.PID(), PID);

	let Descendants = Wait_For_Descendants(PID);

	assert!(
		!Descendants.is_empty(),
		"outer powershell should have a grandchild"
	);

	drop(Lease);

	assert!(Wait_Dead(PID), "direct child {PID} survived lease drop");

	for Grandchild in Descendants {
		assert!(
			Wait_Dead(Grandchild),
			"grandchild {Grandchild} survived lease drop"
		);
	}

	let _ = Child.wait();
}

use std::time::Duration;

use crate::Platform::Process::Ownership::Lease::Struct as Lease;
use crate::Platform::Process::Ownership::Policy::Enum as Policy;

#[cfg(windows)]
use super::{
	Tree_Marker_Script::Fn as Tree_Marker_Script,
	Wait_Dead::Fn as Wait_Dead,
	Wait_For_Descendants::Fn as Wait_For_Descendants,
	Windows_Script_Command::Fn as Windows_Script_Command,
};

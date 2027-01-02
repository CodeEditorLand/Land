//! # Hosted::Platform::Process::Test::Select_Listener_PIDs_Filtering_Port_State_Zero_And_Duplicates: select listener PIDs filtering port, state, zero and duplicates

#[test]
fn Fn() {
	let Entries = [
		(50_052u16, 2u32, 70u32),
		(50_052, 2, 70),
		(50_052, 2, 60),
		(50_052, 1, 80),
		(50_052, 2, 0),
		(50_051, 2, 90),
	];

	assert_eq!(Select_Listener_PIDs(&Entries, 50_052), vec![60, 70]);

	assert!(Select_Listener_PIDs(&Entries, 1234).is_empty());
}

use crate::Platform::Process::Sweep::Select_Listener_PIDs::Fn as Select_Listener_PIDs;

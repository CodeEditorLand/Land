//! # Hosted::Platform::Process::Sweep::Select_Listener_PIDs: select the owning PIDs of LISTEN rows on a port

/// Selects the owning PIDs of LISTEN rows on `Port`.
pub fn Fn(Entries: &[(u16, u32, u32)], Port: u16) -> Vec<u32> {
	let mut PIDs = BBTreeSet::new();

	for &(Local_Port, State, PID) in Entries {
		if Local_Port == Port
			&& State == super::TCP_State_Listen::Const
			&& PID != 0
		{
			PIDs.insert(PID);
		}
	}

	PIDs.into_iter().collect()
}

use bbtree::unsync::BBTreeSet;

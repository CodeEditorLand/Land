//! # Hosted::Platform::Process::Native::Windows::Process_Rows: snapshot of (PID, Parent_PID) rows for every process on the machine

/// Snapshot of `(PID, Parent_PID)` rows for every process on the machine.
#[cfg(windows)]
pub(in crate::Platform::Process) fn Fn() -> Vec<(u32, u32)> {
	// SAFETY: CreateToolhelp32Snapshot returns an owned handle or
	// INVALID_HANDLE_VALUE.
	let Snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };

	if Snapshot as isize == -1 {
		return Vec::new();
	}

	// SAFETY: PROCESSENTRY32W is a plain-old-data struct; zero is a valid
	// starting state before dwSize is set.
	let mut Entry: Process_Entry = unsafe { std::mem::zeroed() };

	Entry.dwSize = std::mem::size_of::<Process_Entry>() as u32;

	let mut Rows = Vec::new();

	// SAFETY: Snapshot is valid and Entry is a writable PROCESSENTRY32W.
	let First = unsafe { Process32FirstW(Snapshot, &mut Entry) };

	if First != 0 {
		loop {
			Rows.push((Entry.th32ProcessID, Entry.th32ParentProcessID));

			// SAFETY: Snapshot and Entry remain valid across iterations.
			if unsafe { Process32NextW(Snapshot, &mut Entry) } == 0 {
				break;
			}
		}
	}

	super::Close_Handle::Fn(Snapshot as usize);

	Rows
}

use super::Constants::TH32CS_SNAPPROCESS::Const as TH32CS_SNAPPROCESS;
use super::Kernel32::{
	CreateToolhelp32Snapshot,
	Process32FirstW,
	Process32NextW,
};
use super::Types::Process_Entry::Struct as Process_Entry;

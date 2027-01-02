//! # Hosted::Platform::Process::Native::Windows::Command_Line: query the command line of an open process through ProcessCommandLineInformation (class 60)

/// Queries the command line of an open process through
/// `ProcessCommandLineInformation` (class 60).
#[cfg(windows)]
pub(super) fn Fn(Process: *mut std::ffi::c_void) -> Option<String> {
	let mut Buffer = vec![0u8; 4096];

	let mut Returned = 0u32;

	// SAFETY: Buffer is writable for its length; Returned is a valid out slot.
	let mut Status = unsafe {
		NtQueryInformationProcess(
			Process,
			PROCESS_COMMAND_LINE_INFORMATION,
			Buffer.as_mut_ptr().cast(),
			Buffer.len() as u32,
			&mut Returned,
		)
	};

	if Status == STATUS_INFO_LENGTH_MISMATCH
		|| Status == STATUS_BUFFER_TOO_SMALL
	{
		let Needed = Returned as usize;

		if Needed == 0 || Needed > 1_048_576 {
			return None;
		}

		Buffer = vec![0u8; Needed + std::mem::size_of::<Unicode_String>()];

		// SAFETY: the resized buffer is writable for its full length.
		Status = unsafe {
			NtQueryInformationProcess(
				Process,
				PROCESS_COMMAND_LINE_INFORMATION,
				Buffer.as_mut_ptr().cast(),
				Buffer.len() as u32,
				&mut Returned,
			)
		};
	}

	if Status < 0 {
		return None;
	}

	if Buffer.len() < std::mem::size_of::<Unicode_String>() {
		return None;
	}

	// SAFETY: the status is success, so the buffer starts with a valid
	// UNICODE_STRING whose Buffer points inside this same allocation.
	let Header = unsafe {
		std::ptr::read_unaligned(Buffer.as_ptr().cast::<Unicode_String>())
	};

	let Length = Header.Length as usize;

	if Length == 0 {
		return Some(String::new());
	}

	if Header.Buffer.is_null() || Length % 2 != 0 {
		return None;
	}

	let Start = Buffer.as_ptr() as usize;

	let End = Start.checked_add(Buffer.len())?;

	let At = Header.Buffer as usize;

	if At < Start || At.checked_add(Length)? > End {
		return None;
	}

	// SAFETY: the range was checked to lie inside the live buffer and is
	// aligned to u16 because it starts at a UNICODE_STRING buffer.
	let Wide = unsafe { std::slice::from_raw_parts(Header.Buffer, Length / 2) };

	Some(String::from_utf16_lossy(Wide))
}

use super::Constants::{
	PROCESS_COMMAND_LINE_INFORMATION::Const as PROCESS_COMMAND_LINE_INFORMATION,
	STATUS_BUFFER_TOO_SMALL::Const as STATUS_BUFFER_TOO_SMALL,
	STATUS_INFO_LENGTH_MISMATCH::Const as STATUS_INFO_LENGTH_MISMATCH,
};
use super::Ntdll::NtQueryInformationProcess;
use super::Types::Unicode_String::Struct as Unicode_String;

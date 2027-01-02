//! # Hosted::Platform::Process::Native::Windows::Image_Path: query the full executable path of an open process

/// Queries the full executable path of an open process.
#[cfg(windows)]
pub(super) fn Fn(Process: *mut std::ffi::c_void) -> Option<String> {
	let mut Buffer = vec![0u16; 32_768];

	let mut Size = Buffer.len() as u32;

	// SAFETY: Buffer is writable for Size UTF-16 code units.
	let Succeeded = unsafe {
		QueryFullProcessImageNameW(Process, 0, Buffer.as_mut_ptr(), &mut Size)
	};

	if Succeeded == 0 || Size == 0 {
		return None;
	}

	Some(String::from_utf16_lossy(&Buffer[..Size as usize]))
}

use super::Kernel32::QueryFullProcessImageNameW;

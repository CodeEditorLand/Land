//! # Hosted::Platform::Process::Native::Windows::Types::Unicode_String: the UNICODE_STRING layout from the Windows SDK

/// `UNICODE_STRING` layout from the Windows SDK.
#[cfg(windows)]
#[repr(C)]
pub(in crate::Platform::Process) struct Struct {
	pub(in crate::Platform::Process) Length: u16,

	pub(in crate::Platform::Process) MaximumLength: u16,

	pub(in crate::Platform::Process) Buffer: *mut u16,
}

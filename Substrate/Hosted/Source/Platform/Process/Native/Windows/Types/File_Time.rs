//! # Hosted::Platform::Process::Native::Windows::Types::File_Time: the FILETIME layout from the Windows SDK

/// `FILETIME` layout from the Windows SDK.
#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(in crate::Platform::Process) struct Struct {
	pub(in crate::Platform::Process) dwLowDateTime: u32,

	pub(in crate::Platform::Process) dwHighDateTime: u32,
}

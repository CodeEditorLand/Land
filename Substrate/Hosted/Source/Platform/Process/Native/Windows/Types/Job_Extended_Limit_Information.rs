//! # Hosted::Platform::Process::Native::Windows::Types::Job_Extended_Limit_Information: the JOBOBJECT_EXTENDED_LIMIT_INFORMATION layout from the Windows SDK

/// `JOBOBJECT_EXTENDED_LIMIT_INFORMATION` layout from the Windows SDK.
#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(in crate::Platform::Process) struct Struct {
	pub(in crate::Platform::Process) BasicLimitInformation:
		super::Job_Basic_Limit_Information::Struct,

	pub(in crate::Platform::Process) IOInfo: super::Job_IO_Counters::Struct,

	pub(in crate::Platform::Process) ProcessMemoryLimit: usize,

	pub(in crate::Platform::Process) JobMemoryLimit: usize,

	pub(in crate::Platform::Process) PeakProcessMemoryUsed: usize,

	pub(in crate::Platform::Process) PeakJobMemoryUsed: usize,
}

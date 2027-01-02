//! # Hosted::Platform::Process::Native::Windows::Types::Job_IO_Counters: the IO_COUNTERS layout from the Windows SDK

/// `IO_COUNTERS` layout from the Windows SDK.
#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(in crate::Platform::Process) struct Struct {
	pub(in crate::Platform::Process) ReadOperationCount: u64,

	pub(in crate::Platform::Process) WriteOperationCount: u64,

	pub(in crate::Platform::Process) OtherOperationCount: u64,

	pub(in crate::Platform::Process) ReadTransferCount: u64,

	pub(in crate::Platform::Process) WriteTransferCount: u64,

	pub(in crate::Platform::Process) OtherTransferCount: u64,
}

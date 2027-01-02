//! # Hosted::Platform::Process::Native::Windows::Types::Process_Entry: the PROCESSENTRY32W layout from the Windows SDK

/// `PROCESSENTRY32W` layout from the Windows SDK.
#[cfg(windows)]
#[repr(C)]
pub(in crate::Platform::Process) struct Struct {
	pub(in crate::Platform::Process) dwSize: u32,

	pub(in crate::Platform::Process) cntUsage: u32,

	pub(in crate::Platform::Process) th32ProcessID: u32,

	pub(in crate::Platform::Process) th32DefaultHeapID: usize,

	pub(in crate::Platform::Process) th32ModuleID: u32,

	pub(in crate::Platform::Process) cntThreads: u32,

	pub(in crate::Platform::Process) th32ParentProcessID: u32,

	pub(in crate::Platform::Process) pcPriClassBase: i32,

	pub(in crate::Platform::Process) dwFlags: u32,

	pub(in crate::Platform::Process) szExeFile: [u16; 260],
}

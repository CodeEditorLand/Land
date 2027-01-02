//! # Hosted::Platform::Process::Native::Windows::Types::Job_Basic_Limit_Information: the JOBOBJECT_BASIC_LIMIT_INFORMATION layout from the Windows SDK

/// `JOBOBJECT_BASIC_LIMIT_INFORMATION` layout from the Windows SDK.
#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(in crate::Platform::Process) struct Struct {
	pub(in crate::Platform::Process) PerProcessUserTimeLimit: i64,

	pub(in crate::Platform::Process) PerJobUserTimeLimit: i64,

	pub(in crate::Platform::Process) LimitFlags: u32,

	pub(in crate::Platform::Process) MinimumWorkingSetSize: usize,

	pub(in crate::Platform::Process) MaximumWorkingSetSize: usize,

	pub(in crate::Platform::Process) ActiveProcessLimit: u32,

	pub(in crate::Platform::Process) Affinity: usize,

	pub(in crate::Platform::Process) PriorityClass: u32,

	pub(in crate::Platform::Process) SchedulingClass: u32,
}

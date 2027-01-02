//! # Hosted::Platform::Process::Native::Windows::Types::Job_CPU_Rate_Control_Information: the JOBOBJECT_CPU_RATE_CONTROL_INFORMATION layout from the Windows SDK

/// `JOBOBJECT_CPU_RATE_CONTROL_INFORMATION` layout from the Windows SDK.
///
/// `ControlFlags` carries the rate-control flags and `CPURate` the hard cap in
/// hundredths of a percent; the union's other variants share the second `u32`.
#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(in crate::Platform::Process) struct Struct {
	pub(in crate::Platform::Process) ControlFlags: u32,

	pub(in crate::Platform::Process) CPURate: u32,
}

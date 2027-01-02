//! # Hosted::Platform::Process::Native::Windows::Constants::STATUS_INFO_LENGTH_MISMATCH: the NTSTATUS for a buffer too small for the requested information

/// `NTSTATUS` for a buffer that is too small for the requested information.
#[cfg(windows)]
pub(in crate::Platform::Process) const Const: i32 = 0xC000_0004u32 as i32;

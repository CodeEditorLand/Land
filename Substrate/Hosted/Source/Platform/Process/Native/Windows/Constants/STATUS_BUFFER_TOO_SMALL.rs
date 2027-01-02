//! # Hosted::Platform::Process::Native::Windows::Constants::STATUS_BUFFER_TOO_SMALL: the NTSTATUS for a buffer too small for the returned structure

/// `NTSTATUS` for a buffer too small for the returned structure.
#[cfg(windows)]
pub(in crate::Platform::Process) const Const: i32 = 0xC000_0023u32 as i32;

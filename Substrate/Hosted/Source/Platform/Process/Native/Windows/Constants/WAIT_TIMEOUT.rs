//! # Hosted::Platform::Process::Native::Windows::Constants::WAIT_TIMEOUT: the WaitForSingleObject timeout result

/// `WaitForSingleObject` result for an exited object.
#[cfg(windows)]
pub(in crate::Platform::Process) const Const: u32 = 0x0000_0102;

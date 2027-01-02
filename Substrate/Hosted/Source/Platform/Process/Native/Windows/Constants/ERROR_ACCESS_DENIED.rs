//! # Hosted::Platform::Process::Native::Windows::Constants::ERROR_ACCESS_DENIED: the ERROR_ACCESS_DENIED error

/// `ERROR_ACCESS_DENIED`, used as evidence a process exists when `OpenProcess`
/// refuses access.
#[cfg(windows)]
pub(in crate::Platform::Process) const Const: u32 = 5;

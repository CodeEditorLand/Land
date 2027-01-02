//! # Hosted::Platform::Process::Native::Windows::Constants::JOB_OBJECT_LIMIT_PROCESS_MEMORY: the JOB_OBJECT_LIMIT_PROCESS_MEMORY constant

/// `JOB_OBJECT_LIMIT_PROCESS_MEMORY`: the per-process committed-memory cap is active.
#[cfg(windows)]
pub(in crate::Platform::Process) const Const: u32 = 0x0000_0100;

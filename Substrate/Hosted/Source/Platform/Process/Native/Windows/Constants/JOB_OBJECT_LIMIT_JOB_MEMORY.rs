//! # Hosted::Platform::Process::Native::Windows::Constants::JOB_OBJECT_LIMIT_JOB_MEMORY: the JOB_OBJECT_LIMIT_JOB_MEMORY constant

/// `JOB_OBJECT_LIMIT_JOB_MEMORY`: the job-wide committed-memory cap is active.
#[cfg(windows)]
pub(in crate::Platform::Process) const Const: u32 = 0x0000_0200;

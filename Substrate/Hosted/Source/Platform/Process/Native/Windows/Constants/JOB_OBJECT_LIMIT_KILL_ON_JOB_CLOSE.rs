//! # Hosted::Platform::Process::Native::Windows::Constants::JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: the kill-on-job-close job limit flag

/// `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`: closing the last job handle kills
/// every process still associated with the job.
#[cfg(windows)]
pub(in crate::Platform::Process) const Const: u32 = 0x0000_2000;

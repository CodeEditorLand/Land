//! # Hosted::Platform::Process::Native::Windows::Constants::JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION: the JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION constant

/// `JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION`: terminate a process on an unhandled exception instead of showing a crash dialog.
#[cfg(windows)]
pub(in crate::Platform::Process) const Const: u32 = 0x0000_0400;

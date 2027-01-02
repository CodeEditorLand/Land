//! # Hosted::Platform::Process::Supervisor::Runtime::Limit::Max_Log_Line: maximum bytes kept for one unterminated log line

/// Maximum bytes kept for one unterminated log line before it is flushed.
pub(in crate::Platform::Process::Supervisor::Runtime) const Const: usize =
	1024 * 1024;

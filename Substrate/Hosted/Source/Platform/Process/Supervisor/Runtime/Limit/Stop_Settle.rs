//! # Hosted::Platform::Process::Supervisor::Runtime::Limit::Stop_Settle: per-child settlement bound used by Control::Stop_All

/// Per-child settlement bound used by `Control::Stop_All::Fn`.
pub(in crate::Platform::Process::Supervisor::Runtime) const Const: Duration =
	Duration::from_secs(5);

use std::time::Duration;

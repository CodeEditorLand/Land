//! # Hosted::Platform::Process::Supervisor::Runtime::State::Attempt_Control: one active attempt's cancellation control

/// One active attempt's cancellation control.
pub(in crate::Platform::Process::Supervisor::Runtime) struct Struct {
	/// Generation this control belongs to.
	pub(in crate::Platform::Process::Supervisor::Runtime) Generation: u32,

	/// Cancellation token of the running `Run::Await_Observed` call.
	pub(in crate::Platform::Process::Supervisor::Runtime) Cancellation:
		Cancellation,
}

use crate::Time::Scope::Scope as Cancellation;

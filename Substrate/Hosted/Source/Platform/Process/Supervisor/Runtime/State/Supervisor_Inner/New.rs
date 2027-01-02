//! # Hosted::Platform::Process::Supervisor::Runtime::State::Supervisor_Inner::New: idle supervisor state for one name

impl super::Struct {
	/// Idle supervisor state for `Name`.
	pub(in crate::Platform::Process::Supervisor::Runtime) fn New(
		Name: &str,
	) -> Self {
		Self {
			Name: Name.to_string(),

			State: Mutex::new(Supervisor_State::New(Name)),

			Sink: Mutex::new(None),

			Active: Mutex::new(None),

			Respawn: Mutex::new(None),

			Changed: Notify::new(),
		}
	}
}

use std::sync::Mutex;

use tokio::sync::Notify;

use crate::Platform::Process::Supervisor::Supervisor_State::Supervisor_State;

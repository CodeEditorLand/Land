//! # Hosted::Platform::Process::Supervisor::Runtime::State::Supervisor_Inner: shared state of one named supervisor

/// Shared state of one named supervisor.
pub(crate) struct Struct {
	/// Stable child identity.
	pub(in crate::Platform::Process::Supervisor::Runtime) Name: String,

	/// Typed state machine, guarded by a short-lived standard mutex.
	pub(in crate::Platform::Process::Supervisor::Runtime) State:
		Mutex<Supervisor_State>,

	/// Most recent correlated event sink.
	pub(in crate::Platform::Process::Supervisor::Runtime) Sink:
		Mutex<Option<Event_Sink>>,

	/// Cancellation control of the active generation.
	pub(in crate::Platform::Process::Supervisor::Runtime) Active:
		Mutex<Option<Attempt_Control>>,

	/// Sender to this name's respawn worker, when a `Respawn` closure is installed.
	pub(in crate::Platform::Process::Supervisor::Runtime) Respawn:
		Mutex<Option<tokio::sync::mpsc::UnboundedSender<std::time::Duration>>>,

	/// Wakes `Wait_Ready` and `Wait_Stopped` on every state transition.
	pub(in crate::Platform::Process::Supervisor::Runtime) Changed: Notify,
}

pub mod New;

use std::sync::Mutex;

use tokio::sync::Notify;

use crate::Platform::Process::Supervisor::{
	Supervisor_Event::Event_Sink,
	Runtime::State::Attempt_Control::Struct as Attempt_Control,
	Supervisor_State::Supervisor_State,
};

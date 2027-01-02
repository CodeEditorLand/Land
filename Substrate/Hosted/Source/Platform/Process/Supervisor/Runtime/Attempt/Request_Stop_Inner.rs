//! # Hosted::Platform::Process::Supervisor::Runtime::Attempt::Request_Stop_Inner: cancel the active attempt, release the named lease and call the tree fallback

/// Synchronously requests stop: cancels the active attempt, releases the
/// PID-scoped named lease and calls the tree fallback.
pub(in crate::Platform::Process::Supervisor::Runtime) fn Fn(Inner: &Arc<Supervisor_Inner>) {
	let (Effect, Cancel, Grace) = {
		let mut State = Lock(&Inner.State);

		let Grace = State.Stop_Grace;

		let Effect = State.Request_Stop();

		let Cancel = Lock(&Inner.Active)
			.as_ref()
			.map(|Attempt| Attempt.Cancellation.clone());

		(Effect, Cancel, Grace)
	};

	if let Stop_Effect::Cancel_Child { PID } = Effect {
		if let Some(Cancel) = Cancel {
			Cancel.Cancel();
		}

		if let Some(PID) = PID {
			let _ = Registry::Release_PID::Fn(&Inner.Name, PID);

			let _ = Terminate_Tree(PID, Grace);
		}
	}

	Inner.Changed.notify_waiters();
}

use std::sync::Arc;

use crate::Platform::Process::Native::Terminate_Tree::Fn as Terminate_Tree;
use crate::Platform::Process::Ownership::Registry;
use crate::Platform::Process::Supervisor::Stop_Effect;
use crate::Platform::Process::Supervisor::Runtime::State::Lock::Fn as Lock;
use crate::Platform::Process::Supervisor::Runtime::State::Supervisor_Inner::Struct as Supervisor_Inner;

//! # Hosted::Platform::Process::Supervisor::Runtime::Start: create or reuse the named supervisor and resolve after spawn

/// Starts one generation of `Specification` and resolves after spawn.
pub async fn Fn(
	Specification: ChildSpecification,
) -> Result<Handle, Start_Error> {
	let Inner = Entry(&Specification.Name);

	let Now = tokio::time::Instant::now();

	let (Generation, Adopt) = {
		let mut State = Lock(&Inner.State);

		match State.Phase {
			Phase::Starting | Phase::Ready => (State.Generation, true),

			Phase::Stopping => {
				return Err(Start_Error::Stopping {
					Name: Specification.Name.clone(),
				});
			},

			_ => {
				// The actor of a previous generation may still be settling
				// after a stop that timed out (for example a hard-kill path
				// that queued a reload while the old runner had not returned).
				// Never start a second actor for the same name while the
				// previous one still owns its cancellation slot.
				if Lock(&Inner.Active).is_some()
					|| (State.Restart_Suppressed && State.Restart_In_Progress)
				{
					return Err(Start_Error::Stopping {
						Name: Specification.Name.clone(),
					});
				}

				State.Begin_Attempt(&Specification, Now);

				(State.Generation, false)
			},
		}
	};

	if Adopt {
		return Ok(Handle { Inner });
	}

	*Lock(&Inner.Sink) = Some(Specification.Event_Sink.clone());

	let Cancel = Cancellation::New();

	*Lock(&Inner.Active) =
		Some(Attempt_Control { Generation, Cancellation: Cancel.clone() });

	let (Spawn_Tx, Spawn_Rx) = oneshot::channel::<Result<u32, Start_Error>>();

	let Spawn_Slot: Spawn_Slot = Arc::new(Mutex::new(Some(Spawn_Tx)));

	let Actor_Inner = Arc::clone(&Inner);

	let Actor_Specification = Specification.clone();

	let Actor_Cancel = Cancel.clone();

	tokio::spawn(async move {
		Run_Attempt(
			Actor_Inner,
			Actor_Specification,
			Actor_Cancel,
			Generation,
			Spawn_Slot,
		)
		.await;
	});

	match Spawn_Rx.await {
		Ok(Ok(_PID)) => Ok(Handle { Inner }),

		Ok(Err(Error)) => Err(Error),

		Err(_) => {
			Err(Start_Error::Unavailable {
				Message: String::from(
					"supervisor attempt ended before reporting spawn",
				),
			})
		},
	}
}

use std::sync::{Arc, Mutex};

use tokio::sync::oneshot;

use crate::Platform::Process::Supervisor::ChildSpecification;
use crate::Platform::Process::Supervisor::Phase;
use crate::Platform::Process::Supervisor::Runtime::Attempt::Run_Attempt::Fn as Run_Attempt;
use crate::Platform::Process::Supervisor::Runtime::Handle::Struct as Handle;
use crate::Platform::Process::Supervisor::Runtime::Start_Error::Enum as Start_Error;
use crate::Platform::Process::Supervisor::Runtime::State::Attempt_Control::Struct as Attempt_Control;
use crate::Platform::Process::Supervisor::Runtime::State::Entry::Fn as Entry;
use crate::Platform::Process::Supervisor::Runtime::State::Lock::Fn as Lock;
use crate::Platform::Process::Supervisor::Runtime::State::Spawn_Slot::Type as Spawn_Slot;
use crate::Process::Cancellation;

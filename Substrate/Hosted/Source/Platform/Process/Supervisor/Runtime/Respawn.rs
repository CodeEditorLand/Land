//! # Hosted::Platform::Process::Supervisor::Runtime::Respawn: per-name respawn worker
//!
//! ## Contract
//!
//! - `Install(Inner, Rebuild)` creates one channel per name, stores its sender on the
//!   supervisor shared state and starts one `Hosted::Execution::Spawn::Thread` worker;
//!   replacing an existing sender closes the old channel so the old worker exits after its
//!   current cycle. No per-launch thread growth.
//! - The worker sleeps the delivered backoff delay, asks `Begin_Restart(Name)`, emits
//!   `Respawn_Started`/`Respawn_Skipped`, runs `Rebuild` on a current-thread runtime, calls
//!   `End_Restart(Name, success)` and then emits `Respawn_Settled`.
//! - `Deliver(Inner, Delay)` sends one delay to the installed worker when present; an absent
//!   worker still leaves the `Restart_Scheduled` event emitted.
//!
//! ## Limits
//!
//! - One worker per name; a skipped respawn is consumed and not re-queued.

/// Sends one backoff delay to the installed respawn worker, if any.
pub(in crate::Platform::Process::Supervisor::Runtime) fn Deliver(
	Inner: &Supervisor_Inner,

	Delay: Duration,
) {
	let Sender = Lock(&Inner.Respawn).clone();

	if let Some(Sender) = Sender {
		let _ = Sender.send(Delay);
	}
}

/// Installs or replaces the per-name respawn worker.
pub(in crate::Platform::Process::Supervisor::Runtime) fn Install(
	Inner: &Arc<Supervisor_Inner>,

	Rebuild: Rebuild,
) {
	let (Sender, Receiver) = tokio::sync::mpsc::unbounded_channel::<Duration>();

	let Name = Inner.Name.clone();

	let Worker_Inner = Arc::clone(Inner);

	let Worker_Rebuild = Arc::clone(&Rebuild);

	let Thread_Name = format!("{Name}-respawn");

	let Spawned = crate::Execution::Spawn::Thread(&Thread_Name, 0, move || {
		let Ok(Runtime) = crate::Execution::Runtime::Current_Thread() else {
			return;
		};

		crate::Execution::Runtime::Block_On_Owned(&Runtime, async move {
			let mut Receiver = Receiver;

			while let Some(Delay) = Receiver.recv().await {
				tokio::time::sleep(Delay).await;

				let Sink = Lock(&Worker_Inner.Sink).clone();

				match crate::Platform::Process::Supervisor::Runtime::Control::Restart::Begin_Restart::Fn(&Name) {
					Restart_Begin::Suppressed => {
						if let Some(Sink) = Sink.clone() {
							Sink(Supervisor_Event::Respawn_Skipped {
								Name: Name.clone(),

								Reason: Respawn_Skip::Suppressed,
							});
						}
					},

					Restart_Begin::Running => {
						if let Some(Sink) = Sink.clone() {
							Sink(Supervisor_Event::Respawn_Skipped {
								Name: Name.clone(),

								Reason: Respawn_Skip::Running,
							});
						}
					},

					Restart_Begin::In_Progress => {
						if let Some(Sink) = Sink.clone() {
							Sink(Supervisor_Event::Respawn_Skipped {
								Name: Name.clone(),

								Reason: Respawn_Skip::In_Progress,
							});
						}
					},

					Restart_Begin::Started => {
						if let Some(Sink) = Sink.clone() {
							Sink(Supervisor_Event::Respawn_Started {
								Name: Name.clone(),

								Delay,
							});
						}

						let Result = (Worker_Rebuild)().await;

						let (Success, Message) = match Result {
							Ok(()) => (true, String::new()),

							Err(Error) => (false, Error),
						};

						End_Restart(&Name, Success);

						if let Some(Sink) = Sink.clone() {
							Sink(Supervisor_Event::Respawn_Settled {
								Name: Name.clone(),

								Success,

								Message,
							});
						}
					},
				}
			}
		});
	});

	if Spawned.is_ok() {
		*Lock(&Inner.Respawn) = Some(Sender);
	}
}

use std::sync::Arc;

use std::time::Duration;

use crate::Platform::Process::Supervisor::{
	Respawn::Rebuild,
	Respawn::Respawn_Skip,
	Restart_Policy::Restart_Begin,
	Runtime::Control::Restart::End_Restart::Fn as End_Restart,
	Runtime::State::{Lock::Fn as Lock, Supervisor_Inner::Struct as Supervisor_Inner},
	Supervisor_Event::Supervisor_Event,
};

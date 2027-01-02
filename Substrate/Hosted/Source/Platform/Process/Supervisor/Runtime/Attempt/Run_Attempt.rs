//! # Hosted::Platform::Process::Supervisor::Runtime::Attempt::Run_Attempt: run one generation with spawn observer, log pumps and settlement

/// Runs one generation: spawn observer, streamed log pumps and settlement.
pub(in crate::Platform::Process::Supervisor::Runtime) async fn Fn(
	Inner: Arc<Supervisor_Inner>,

	Specification: ChildSpecification,

	Cancel: Cancellation,

	Generation: u32,

	Spawn_Slot: Spawn_Slot,
) {
	let Name = Specification.Name.clone();

	let Sink = Specification.Event_Sink.clone();

	let (Stdout_Tx, Stdout_Rx) =
		mpsc::channel::<Vec<u8>>(Specification.Log_Capacity.max(1));

	let (Stderr_Tx, Stderr_Rx) =
		mpsc::channel::<Vec<u8>>(Specification.Log_Capacity.max(1));

	let mut Command = Specification.Command.clone();

	let Stdout_Inherited = matches!(&Command.Stdout, Output::Inherit);

	let Stderr_Inherited = matches!(&Command.Stderr, Output::Inherit);

	if !Stdout_Inherited {
		Command.Stdout = Output::Stream(Stdout_Tx);
	}

	if !Stderr_Inherited {
		Command.Stderr = Output::Stream(Stderr_Tx);
	}

	let Sequence = Arc::new(AtomicU64::new(0));

	let PID_Slot = Arc::new(AtomicU32::new(0));

	let Correlation = format!("{Name}#g{Generation}");

	let Stdout_Pump = if Stdout_Inherited {
		None
	} else {
		Some(tokio::spawn(Pump_Logs(
			Stdout_Rx,
			Log_Stream::Stdout,
			Sink.clone(),
			Name.clone(),
			Correlation.clone(),
			Generation,
			Arc::clone(&Sequence),
			Arc::clone(&PID_Slot),
		)))
	};

	let Stderr_Pump = if Stderr_Inherited {
		None
	} else {
		Some(tokio::spawn(Pump_Logs(
			Stderr_Rx,
			Log_Stream::Stderr,
			Sink.clone(),
			Name.clone(),
			Correlation.clone(),
			Generation,
			Arc::clone(&Sequence),
			Arc::clone(&PID_Slot),
		)))
	};

	let Observer_Inner = Arc::clone(&Inner);

	let Observer_Specification = Specification.clone();

	let Observer_Cancel = Cancel.clone();

	let Observer_Sink = Sink.clone();

	let Actor_Sink = Sink.clone();

	let Observer_Name = Name.clone();

	let Observer_Correlation = Correlation.clone();

	let Observer_Spawn_Slot = Arc::clone(&Spawn_Slot);

	let Observer_PID_Slot = Arc::clone(&PID_Slot);

	let Observer = move |PID: u32| {
		if PID == 0 {
			return;
		}

		Observer_PID_Slot.store(PID, Ordering::Relaxed);

		let Lease_Attached = match Lease::Attach(
			PID,
			Observer_Specification.Ownership,
			Observer_Specification.Lease_Grace,
		) {
			Ok(Held_Lease) => {
				let _ = Registry::Hold::Fn(&Observer_Name, Held_Lease);

				true
			},

			Err(Message) => {
				(Observer_Sink)(Supervisor_Event::Lease_Failed {
					Name: Observer_Name.clone(),

					PID,

					Message,
				});

				false
			},
		};

		let Now = tokio::time::Instant::now();

		let Immediate = matches!(
			&Observer_Specification.Readiness,
			Readiness_Probe::Immediate
		);

		{
			let mut State = Lock(&Observer_Inner.State);

			State.Note_Spawned(PID, Immediate, Now);
		}

		(Observer_Sink)(Supervisor_Event::Spawned {
			Name: Observer_Name.clone(),

			PID,

			Generation,

			Correlation: Observer_Correlation.clone(),

			Lease_Attached,
		});

		if let Some(Sender) = Lock(&Observer_Spawn_Slot).take() {
			let _ = Sender.send(Ok(PID));
		}

		if Immediate {
			(Observer_Sink)(Supervisor_Event::Ready {
				Name: Observer_Name.clone(),

				PID,

				Generation,
			});

			Observer_Inner.Changed.notify_waiters();
		} else {
			let Probe_Inner = Arc::clone(&Observer_Inner);

			let Probe_Specification = Observer_Specification.clone();

			let Probe_Cancel = Observer_Cancel.clone();

			let Probe_Sink = Observer_Sink.clone();

			tokio::spawn(async move {
				Probe_Readiness(
					Probe_Inner,
					Probe_Specification,
					Probe_Cancel,
					Probe_Sink,
					PID,
					Generation,
				)
				.await;
			});
		}
	};

	let Result = Run::Await_Observed(&Command, &Cancel, &Observer).await;

	drop(Command);

	if let Some(Pump) = Stdout_Pump {
		let _ = Pump.await;
	}

	if let Some(Pump) = Stderr_Pump {
		let _ = Pump.await;
	}

	let Now = tokio::time::Instant::now();

	let mut Spawn_Failure: Option<Start_Error> = None;

	match Result {
		Ok(Outcome) => {
			let (PID, Phase_Before, Readiness_Before) = {
				let State = Lock(&Inner.State);

				(State.PID, State.Phase, State.Readiness)
			};

			let Facts = Exit_Facts {
				PID: PID.unwrap_or(0),

				Status: Outcome.Status,

				ExitCode: Outcome.ExitCode,

				Success: Outcome.Success,

				Elapsed: Outcome.Elapsed,
			};

			if let Some(PID) = PID {
				let _ = Registry::Release_PID::Fn(&Name, PID);
			}

			let Stopped_Requested = matches!(Phase_Before, Phase::Stopping);

			let Readiness_Failed =
				matches!(Readiness_Before, Readiness_State::Failed);

			if Readiness_Failed {
				let _ = Lock(&Inner.State).Note_Stopped(Some(Facts));

				(Actor_Sink)(Supervisor_Event::Stopped {
					Name: Name.clone(),

					PID,

					Generation,
				});
			} else if Stopped_Requested {
				let _ = Lock(&Inner.State).Note_Stopped(Some(Facts));

				(Actor_Sink)(Supervisor_Event::Stopped {
					Name: Name.clone(),

					PID,

					Generation,
				});
			} else {
				(Actor_Sink)(Supervisor_Event::Exited {
					Name: Name.clone(),

					PID: PID.unwrap_or(0),

					Generation,

					Status: Outcome.Status,

					ExitCode: Outcome.ExitCode,

					Success: Outcome.Success,

					Elapsed: Outcome.Elapsed,
				});

				let Decision = {
					let mut State = Lock(&Inner.State);

					if matches!(State.Phase, Phase::Stopping)
						|| matches!(State.Readiness, Readiness_State::Failed)
					{
						State.Note_Stopped(Some(Facts));

						None
					} else {
						State.Clear_Child(Facts);

						Some(State.Decide_Restart(Now))
					}
				};

				match Decision {
					Some(Restart_Decision::Restart_After {
						Delay,
						Attempt,
					}) => {
						(Actor_Sink)(Supervisor_Event::Restart_Scheduled {
							Name: Name.clone(),

							Attempt,

							Delay,
						});
					},

					Some(Restart_Decision::Do_Not_Restart { Reason }) => {
						(Actor_Sink)(Supervisor_Event::Restart_Refused {
							Name: Name.clone(),

							Reason,
						});
					},

					None => {
						(Actor_Sink)(Supervisor_Event::Stopped {
							Name: Name.clone(),

							PID,

							Generation,
						});
					},
				}
			}
		},

		Err(Error) => {
			let (PID, Reported_Failure) = {
				let State = Lock(&Inner.State);

				let PID = State.PID;

				let Reported_Failure = if Lock(&Spawn_Slot).is_some() {
					let (Program, Message) = match &Error {
						Process_Error::Spawn { Program, Message } => {
							(Program.clone(), Message.clone())
						},

						Process_Error::Wait { Message } => {
							(
								Specification
									.Command
									.Program
									.display()
									.to_string(),
								Message.clone(),
							)
						},

						Process_Error::Runtime { Message } => {
							(
								Specification
									.Command
									.Program
									.display()
									.to_string(),
								Message.clone(),
							)
						},
					};

					Some(Start_Error::Spawn { Program, Message })
				} else {
					None
				};

				(PID, Reported_Failure)
			};

			Spawn_Failure = Reported_Failure;

			if let Some(PID) = PID {
				let _ = Registry::Release_PID::Fn(&Name, PID);
			}

			{
				let mut State = Lock(&Inner.State);

				State.PID = None;

				State.Phase = Phase::Failed;

				State.Last_Error = Some(Error.to_string());

				State.Restart_In_Progress = false;
			}

			(Actor_Sink)(Supervisor_Event::Failed {
				Name: Name.clone(),

				PID,

				Generation,

				Message: Error.to_string(),
			});
		},
	}

	{
		let mut Active = Lock(&Inner.Active);

		if Active.as_ref().map(|Attempt| Attempt.Generation) == Some(Generation)
		{
			*Active = None;
		}
	}

	Inner.Changed.notify_waiters();

	// Answer a failed `Start` only after the state has settled to `Failed`,
	// the active slot is released and waiters were notified, so an immediate
	// retry can never observe the dead attempt as still `Starting`.
	if let Some(Spawn_Error) = Spawn_Failure {
		if let Some(Sender) = Lock(&Spawn_Slot).take() {
			let _ = Sender.send(Err(Spawn_Error));
		}
	}
}

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;

use tokio::sync::mpsc;

use crate::Platform::Process::Ownership::Lease::Struct as Lease;
use crate::Platform::Process::Ownership::Registry;
use crate::Platform::Process::Supervisor::{
	ChildSpecification,
	Exit_Facts,
	Log_Stream,
	Phase,
	Readiness_Probe,
	Readiness_State,
	Restart_Decision,
	Supervisor_Event,
};
use crate::Platform::Process::Supervisor::Runtime::Attempt::Probe_Readiness::Fn as Probe_Readiness;
use crate::Platform::Process::Supervisor::Runtime::Attempt::Pump_Logs::Fn as Pump_Logs;
use crate::Platform::Process::Supervisor::Runtime::Start_Error::Enum as Start_Error;
use crate::Platform::Process::Supervisor::Runtime::State::Lock::Fn as Lock;
use crate::Platform::Process::Supervisor::Runtime::State::Spawn_Slot::Type as Spawn_Slot;
use crate::Platform::Process::Supervisor::Runtime::State::Supervisor_Inner::Struct as Supervisor_Inner;
use crate::Process::{Cancellation, Error as Process_Error, Output, Run};

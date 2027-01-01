//! # Reactor::Job::Session: the single owner of job broker state
//!
//! ## Contract
//!
//! - The session MUST own the in-flight table, generation, bounded ledger,
//!   counters, `Operations` handle, forwarding task handle, actor slot and
//!   `Latest` view; no other task mutates them.
//! - `handle` MUST be synchronous: it only mutates owned state, calls the
//!   non-blocking `Operations::try_submit_timeout`, spawns cancellation work,
//!   publishes a fresh snapshot and pushes events into the outbox.
//! - `Submit` MUST coalesce onto the live flight for its key before checking
//!   permits, refuse with `Overloaded`/`Closed` without invoking the factory
//!   when it cannot admit, and otherwise register a fresh flight with a
//!   cooperative token, the normalized timeout and the current generation.
//! - `Completed` MUST look up the flight by its generational `RequestKey`,
//!   reject unknown keys or mismatched generations as `Stale` without applying
//!   them, and otherwise settle the flight exactly once.
//! - `Cancel` / `CancelKey` / `CancelAll` MUST delegate to `Operations` on a
//!   spawned task and reply with its result; cancellation settles through the
//!   normal completion path.
//! - `Invalidate` MUST bump the generation, supersede every live flight with
//!   `Superseded` and publish; `Shutdown` MUST mark closed, bump the
//!   generation, supersede with `Shutdown`, drop the runtime, abort the
//!   forwarding task, release the stored self-handle and publish.
//!
//! ## Limits
//!
//! - One task owns the session; commands are drained FIFO in batches of at most
//!   64 by `Actor::spawn`. `supersede` spawns one cancellation task per
//!   superseded flight because `Operations::cancel` awaits completion-mailbox
//!   capacity; it never awaits inside `handle`.

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;
use tokio::{sync::oneshot, task::JoinHandle};

use super::{
	CancelToken_Impl::{CancelGuard, CancelToken},
	Command_Impl::{ActorSlot, Command, JobFactory, JobFuture, lock_slot},
	Counters_Impl::Counters,
	Event_Impl::{Event, RejectReason},
	Flight_Impl::Flight,
	JobError_Impl::JobError,
	Options_Impl::Options,
	Record_Impl::Record,
	RecordCause_Impl::RecordCause,
	RecordKind_Impl::RecordKind,
	Snapshot_Impl::Snapshot,
};
use crate::{
	Actor::{Outbox, Reactor as ReactorTrait},
	Completion,
	Latest,
	Operations,
	Outcome as OperationOutcome,
	RequestKey,
	Ring,
	SubmitError,
};

/// The single owner of job broker state.
pub(super) struct Session<K, T, E> {
	/// Normalized bounds and deadline.
	options: Options,

	/// Operation runtime while the session is alive.
	operations: Option<Operations<T, E>>,

	/// Forwarding proactor task aborted on shutdown.
	forward_task: Option<JoinHandle<()>>,

	/// Slot shared with the forwarding sink, holding the session's own handle.
	actor_slot: ActorSlot<K, T, E>,

	/// Latest published snapshot.
	view: Latest<Arc<Snapshot<K, E>>>,

	/// Live flights by logical key.
	in_flight: BBTreeMap<K, Flight<T, E>>,

	/// Current session generation.
	generation: u64,

	/// Bounded outcome ledger.
	ledger: Ring<Record<K, E>>,

	/// Cumulative lifecycle counters.
	counters: Counters,

	/// Whether shutdown was processed.
	closed: bool,
}

impl<K, T, E> Session<K, T, E>
where
	K: Clone + Ord + Send + Sync + 'static,
	T: Clone + Send + 'static,
	E: Clone + Send + Sync + 'static,
{
	/// Build a session over an already-spawned operation runtime.
	pub(super) fn new(
		options: Options,

		operations: Operations<T, E>,

		forward_task: JoinHandle<()>,

		actor_slot: ActorSlot<K, T, E>,

		view: Latest<Arc<Snapshot<K, E>>>,
	) -> Self {
		let ledger = Ring::new(options.ledger);

		Self {
			options,

			operations: Some(operations),

			forward_task: Some(forward_task),

			actor_slot,

			view,

			in_flight: BBTreeMap::new(),

			generation: 0,

			ledger,

			counters: Counters::default(),

			closed: false,
		}
	}

	/// Publish a fresh immutable snapshot after every state transition.
	fn publish(&self) {
		let snapshot = Snapshot {
			generation: self.generation,

			in_flight: self.in_flight.len(),

			closed: self.closed,

			max_in_flight: self.options.max_in_flight,

			counters: self.counters,

			ledger: self.ledger.iter().cloned().collect(),

			ledger_dropped: self.ledger.dropped(),

			runtime: self
				.operations
				.as_ref()
				.map(|operations| operations.metrics()),
		};

		self.view.publish(Arc::new(snapshot));
	}

	/// Append one row to the bounded outcome ledger.
	fn record(&mut self, record: Record<K, E>) {
		let _ = self.ledger.push(record);
	}

	/// Record a completion that no live flight or generation owns.
	fn stale_completion(
		&mut self,

		op: RequestKey,

		out: &mut Outbox<Event<K, E>>,
	) {
		self.counters.stale += Carrier::ContainerCount::One();

		self.record(Record {
			key: None,
			op: Some(op),
			generation: self.generation,
			kind: RecordKind::Stale,
			cause: RecordCause::Stale,
			error: None,
		});

		out.push(Event::Stale { op });

		self.publish();
	}

	/// Refuse one submission before admission and reply with its typed error.
	fn reject(
		&mut self,

		key: K,

		reason: RejectReason,

		reply: oneshot::Sender<Result<T, JobError<E>>>,

		out: &mut Outbox<Event<K, E>>,
	) {
		self.counters.rejected += Carrier::ContainerCount::One();

		if self.options.ledger_rejected {
			let cause = match reason {
				RejectReason::Overloaded => RecordCause::Overloaded,

				RejectReason::Closed => RecordCause::Closed,
			};

			self.record(Record {
				key: Some(key.clone()),
				op: None,
				generation: self.generation,
				kind: RecordKind::Rejected,
				cause,
				error: None,
			});
		}

		out.push(Event::Rejected { key, reason });

		self.publish();

		let error = match reason {
			RejectReason::Overloaded => JobError::Overloaded,

			RejectReason::Closed => JobError::Closed,
		};

		let _ = reply.send(Err(error));
	}

	/// Settle one admitted flight: counters, ledger, events, waiters and the
	/// published snapshot. The state transition is never skipped when a waiter
	/// has already gone away.
	fn settle(
		&mut self,

		key: K,

		flight: Flight<T, E>,

		outcome: OperationOutcome<T, E>,

		out: &mut Outbox<Event<K, E>>,
	) {
		let (kind, cause, error, reply) = match outcome {
			OperationOutcome::Completed(value) => {
				(RecordKind::Completed, RecordCause::Completed, None, Ok(value))
			},

			OperationOutcome::Failed(failure) => {
				(
					RecordKind::Failed,
					RecordCause::Failed,
					Some(failure.clone()),
					Err(JobError::Failed(failure)),
				)
			},

			OperationOutcome::Degraded(failure) => {
				(
					RecordKind::Failed,
					RecordCause::Failed,
					Some(failure.clone()),
					Err(JobError::Degraded(failure)),
				)
			},

			OperationOutcome::Cancelled => {
				(
					RecordKind::Cancelled,
					RecordCause::Cancelled,
					None,
					Err(JobError::Cancelled),
				)
			},

			OperationOutcome::TimedOut => {
				(
					RecordKind::TimedOut,
					RecordCause::TimedOut,
					None,
					Err(JobError::TimedOut),
				)
			},
		};

		match kind {
			RecordKind::Completed => {
				self.counters.completed += Carrier::ContainerCount::One()
			},

			RecordKind::Failed => {
				self.counters.failed += Carrier::ContainerCount::One()
			},

			RecordKind::Cancelled => {
				self.counters.cancelled += Carrier::ContainerCount::One()
			},

			RecordKind::TimedOut => {
				self.counters.timed_out += Carrier::ContainerCount::One()
			},

			_ => {},
		}

		self.record(Record {
			key: Some(key.clone()),
			op: Some(flight.op),
			generation: flight.generation,
			kind,
			cause,
			error: error.clone(),
		});

		out.push(Event::Settled { key, op: flight.op, kind, cause, error });

		for waiter in flight.waiters {
			let _ = waiter.send(reply.clone());
		}

		self.publish();
	}

	/// Admit one request or coalesce it onto the live flight for its key.
	fn submit(
		&mut self,

		key: K,

		job: JobFactory<T, E>,

		reply: oneshot::Sender<Result<T, JobError<E>>>,

		out: &mut Outbox<Event<K, E>>,
	) {
		if self.closed {
			self.reject(key, RejectReason::Closed, reply, out);

			return;
		}

		// Coalescing is checked before permits: a duplicate for a live key
		// never needs a second permit and never starts a second factory.
		if self.in_flight.contains_key(&key) {
			let op = {
				let flight = self
					.in_flight
					.get_mut(&key)
					.expect("checked live flight is present");

				flight.waiters.push(reply);

				flight.op
			};

			self.counters.coalesced += Carrier::ContainerCount::One();

			out.push(Event::Coalesced { key, op });

			self.publish();

			return;
		}

		let Some(operations) = self.operations.clone() else {
			self.reject(key, RejectReason::Closed, reply, out);

			return;
		};

		let token = CancelToken::new();

		let flight_token = token.clone();

		let guard_token = token.clone();

		// The guard cancels the token when the admitted future is dropped by
		// cancellation, timeout, supersession or runtime teardown.
		let future: JobFuture<T, E> = Box::pin(async move {
			let _guard = CancelGuard::new(guard_token);

			job(token).await
		});

		match operations.try_submit_timeout(future, self.options.timeout) {
			Ok(handle) => {
				let op = handle.key();

				// The session tracks settlement by RequestKey; detaching keeps
				// the operation running for the proactor without an armed
				// caller handle.
				handle.detach();

				self.in_flight.insert(
					key.clone(),
					Flight {
						op,
						generation: self.generation,
						token: flight_token,
						waiters: vec![reply],
					},
				);

				self.counters.submitted += Carrier::ContainerCount::One();

				out.push(Event::Started {
					key,
					op,
					generation: self.generation,
				});

				self.publish();
			},

			Err(SubmitError::Overloaded(_)) => {
				self.reject(key, RejectReason::Overloaded, reply, out);
			},

			Err(SubmitError::Closed(_)) => {
				self.reject(key, RejectReason::Closed, reply, out);
			},
		}
	}

	/// Supersede every live flight with `error`, recording `Invalidated` rows,
	/// signalling tokens, replying to waiters and spawning operation cancels.
	fn supersede(&mut self, error: JobError<E>, cause: RecordCause) -> usize {
		let flights: Vec<(K, Flight<T, E>)> =
			std::mem::take(&mut self.in_flight).into_iter().collect();

		let count = flights.len();

		let operations = self.operations.clone();

		for (key, flight) in flights {
			self.counters.invalidated += Carrier::ContainerCount::One();

			self.record(Record {
				key: Some(key),
				op: Some(flight.op),
				generation: flight.generation,
				kind: RecordKind::Invalidated,
				cause,
				error: None,
			});

			flight.token.cancel_with(match cause {
				RecordCause::Shutdown => Hosted::Time::Cancel_Reason::Shutdown,

				RecordCause::Superseded => {
					Hosted::Time::Cancel_Reason::Superseded
				},

				_ => Hosted::Time::Cancel_Reason::Requested,
			});

			for waiter in flight.waiters {
				let _ = waiter.send(Err(error.clone()));
			}

			if let Some(operations) = operations.clone() {
				let _ = Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						let _ = operations.cancel(flight.op).await;
					},
				);
			}
		}

		count
	}

	/// Spawn one `Operations::cancel(op)` and reply with whether it was live.
	fn spawn_cancel(&self, op: RequestKey, reply: oneshot::Sender<bool>) {
		let Some(operations) = self.operations.clone() else {
			let _ = reply.send(false);

			return;
		};

		if Hosted::Execution::Runtime::Available() {
			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					let won = operations.cancel(op).await;

					let _ = reply.send(won);
				},
			);
		} else {
			let _ = reply.send(false);
		}
	}

	/// Spawn `Operations::cancel_all()` and reply with the cancelled count.
	fn spawn_cancel_all(&self, reply: oneshot::Sender<usize>) {
		let Some(operations) = self.operations.clone() else {
			let _ = reply.send(0);

			return;
		};

		if Hosted::Execution::Runtime::Available() {
			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					let count = operations.cancel_all().await;

					let _ = reply.send(count);
				},
			);
		} else {
			let _ = reply.send(0);
		}
	}
}

impl<K, T, E> ReactorTrait for Session<K, T, E>
where
	K: Clone + Ord + Send + Sync + 'static,
	T: Clone + Send + 'static,
	E: Clone + Send + Sync + 'static,
{
	type Command = Command<K, T, E>;

	type Event = Event<K, E>;

	fn handle(
		&mut self,

		message: Command<K, T, E>,

		out: &mut Outbox<Event<K, E>>,
	) {
		match message {
			Command::Submit { key, reply, job } => {
				self.submit(key, job, reply, out);
			},

			Command::Completed(Completion { key: op, outcome }) => {
				let Some(key) =
					self.in_flight.iter().find_map(|(key, flight)| {
						(flight.op == op).then(|| key.clone())
					})
				else {
					self.stale_completion(op, out);

					return;
				};

				let Some(flight) = self.in_flight.remove(&key) else {
					self.stale_completion(op, out);

					return;
				};

				// Defensive generation check: a flight from an older generation
				// must never settle against the current one.
				if flight.generation != self.generation {
					for waiter in flight.waiters {
						let _ = waiter.send(Err(JobError::Superseded));
					}

					self.stale_completion(op, out);

					return;
				}

				self.settle(key, flight, outcome, out);
			},

			Command::Cancel { op, reply } => {
				self.spawn_cancel(op, reply);
			},

			Command::CancelKey { key, reply } => {
				let op = self.in_flight.get(&key).map(|flight| flight.op);

				match op {
					Some(op) => self.spawn_cancel(op, reply),

					None => {
						let _ = reply.send(false);
					},
				}
			},

			Command::CancelAll { reply } => {
				self.spawn_cancel_all(reply);
			},

			Command::Invalidate { reply } => {
				if self.closed {
					let _ = reply.send(Err(JobError::Closed));

					return;
				}

				self.generation += 1;

				let superseded = self
					.supersede(JobError::Superseded, RecordCause::Superseded);

				out.push(Event::Invalidated {
					generation: self.generation,
					superseded,
				});

				self.publish();

				let _ = reply.send(Ok(self.generation));
			},

			Command::Shutdown { reply } => {
				if !self.closed {
					self.closed = true;

					self.generation += 1;

					let cancelled = self
						.supersede(JobError::Shutdown, RecordCause::Shutdown);

					// Drop the runtime handle and abort the forwarding proactor
					// so no further completion reaches the closed session.
					self.operations.take();

					if let Some(task) = self.forward_task.take() {
						task.abort();
					}

					// Release the stored self-handle clone; the last external
					// handle already dropped before sending Shutdown.
					let own = lock_slot(&self.actor_slot).take();

					drop(own);

					out.push(Event::Shutdown { cancelled });

					self.publish();
				}

				let _ = reply.send(());
			},
		}
	}
}

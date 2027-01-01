//! # Reactor::Test::Round::Supervisor_Supervises_Children: JoinSet supervision
//!
//! ## Contract
//!
//! - `Supervisor::spawn` MUST track plain children, report `Completed`,
//!   `Panicked` and `Cancelled` terminal exits, and never restart plain
//!   children.
//! - `spawn_restartable` MUST restart a panicking child up to the policy bound,
//!   report the restarts spent, stop at exhaustion and never restart cancelled
//!   children.
//! - `abort`, `abort_all`, `shutdown(timeout)` and drop MUST cancel children;
//!   `shutdown` MUST return whether every child terminated within its timeout
//!   and MUST handle a huge timeout without panicking.
//! - `spawn_reactor` / `spawn_proactor` MUST supervise Actor runners and report
//!   their exit.
//!
//! ## Limits
//!
//! - Uses the current-thread Tokio test runtime and short real timeouts.
//!   Panicking children intentionally print through the default panic hook;
//!   assertions observe `JoinError`-derived outcomes and counters only.

use std::{
	sync::{
		Arc,
		atomic::{AtomicBool, AtomicU32, Ordering},
	},
	time::Duration,
};

use ::Reactor::{
	Actor::{Outbox, Proactor, ProactorHandle, Reactor, ReactorHandle},
	ChildID,
	ChildOutcome,
	RestartPolicy,
	Supervisor,
};

/// A child that always panics with a `u32` output type.
fn fail_child() -> u32 { panic!("supervised child failure") }

/// A reactor that echoes every command as an event.
struct Echo;

impl Reactor for Echo {
	type Command = u32;

	type Event = u32;

	fn handle(&mut self, command: u32, out: &mut Outbox<u32>) {
		out.push(command);
	}
}

/// A proactor that emits each completion plus one.
struct Forward;

impl Proactor for Forward {
	type Completion = u32;

	type Event = u32;

	fn completed(&mut self, completion: u32, out: &mut Outbox<u32>) {
		out.push(completion + 1);
	}
}

/// Sets a shared flag when dropped, proving an aborted child was dropped.
struct DropMarker(Arc<AtomicBool>);

impl Drop for DropMarker {
	fn drop(&mut self) { self.0.store(true, Ordering::SeqCst); }
}

#[tokio::test]
async fn Plain_Children_Complete_And_Abort_Reports_Cancelled() {
	let mut supervisor: Supervisor<u32> = Supervisor::new();

	assert!(supervisor.is_empty());

	assert_eq!(supervisor.len(), 0);

	assert_eq!(supervisor.restarts(), 0);

	let pending = supervisor.spawn(std::future::pending::<u32>());

	let quick = supervisor.spawn(async { 5u32 });

	assert_ne!(pending, quick);

	assert_eq!(pending.get() + 1, quick.get());

	assert_eq!(format!("{quick}"), quick.get().to_string());

	assert_eq!(supervisor.len(), 2);

	assert!(supervisor.contains(pending));

	assert!(supervisor.contains(quick));

	let exit = supervisor.join_next().await.expect("quick child exits");

	assert_eq!(exit.child, quick);

	assert_eq!(exit.outcome, ChildOutcome::Completed(5));

	assert_eq!(exit.restarts, 0);

	assert!(exit.outcome.is_completed());

	assert!(!supervisor.contains(quick));

	assert!(supervisor.abort(pending));

	let exit = supervisor.join_next().await.expect("aborted child exits");

	assert_eq!(exit.child, pending);

	assert_eq!(exit.outcome, ChildOutcome::Cancelled);

	assert!(exit.outcome.is_cancelled());

	assert_eq!(exit.restarts, 0);

	assert!(!supervisor.abort(pending));

	assert!(!supervisor.abort(quick));

	assert!(supervisor.is_empty());

	assert!(supervisor.join_next().await.is_none());
}

#[tokio::test]
async fn Panicking_Plain_Child_Reports_Panicked_Without_Restart() {
	let mut supervisor: Supervisor<u32> = Supervisor::new();

	let child = supervisor.spawn(async { fail_child() });

	let exit = supervisor.join_next().await.expect("panicking child exits");

	assert_eq!(exit.child, child);

	assert_eq!(exit.outcome, ChildOutcome::Panicked);

	assert!(exit.outcome.is_panicked());

	assert_eq!(exit.restarts, 0);

	assert_eq!(supervisor.restarts(), 0);

	assert!(supervisor.is_empty());
}

#[tokio::test]
async fn Try_Join_Next_And_Wait_All_Drain_Children() {
	let mut supervisor: Supervisor<u32> = Supervisor::new();

	assert!(supervisor.try_join_next().is_none());

	let a = supervisor.spawn(async { 1u32 });

	let b = supervisor.spawn(async { 2u32 });

	let c = supervisor.spawn(async { 3u32 });

	let mut exits = supervisor.wait_all().await;

	assert_eq!(exits.len(), 3);

	exits.sort_by_key(|exit| exit.child.get());

	assert_eq!(exits[0].child, a);

	assert_eq!(exits[0].outcome, ChildOutcome::Completed(1));

	assert_eq!(exits[1].child, b);

	assert_eq!(exits[1].outcome, ChildOutcome::Completed(2));

	assert_eq!(exits[2].child, c);

	assert_eq!(exits[2].outcome, ChildOutcome::Completed(3));

	assert!(supervisor.is_empty());

	assert!(supervisor.wait_all().await.is_empty());

	// Non-blocking join reports a finished child once the runtime has polled
	// it.
	let child = supervisor.spawn(async { 7u32 });

	let mut found = None;

	for _ in 0..200 {
		if let Some(exit) = supervisor.try_join_next() {
			found = Some(exit);

			break;
		}

		tokio::task::yield_now().await;
	}

	let exit = found.expect("finished child is observed by try_join_next");

	assert_eq!(exit.child, child);

	assert_eq!(exit.outcome, ChildOutcome::Completed(7));

	assert!(supervisor.try_join_next().is_none());

	assert!(supervisor.is_empty());
}

#[tokio::test]
async fn Restartable_Child_Restarts_After_Panics_Until_It_Completes() {
	let mut supervisor: Supervisor<u32> = Supervisor::new();

	let attempts = Arc::new(AtomicU32::new(0));

	let counter = attempts.clone();

	let child = supervisor.spawn_restartable(
		move || {
			let attempt = counter.fetch_add(1, Ordering::SeqCst);

			async move { if attempt < 2 { fail_child() } else { 42u32 } }
		},
		RestartPolicy::up_to(3),
	);

	let exit = supervisor.join_next().await.expect("child eventually exits");

	assert_eq!(exit.child, child);

	assert_eq!(exit.outcome, ChildOutcome::Completed(42));

	assert_eq!(exit.restarts, 2);

	assert_eq!(supervisor.restarts(), 2);

	assert_eq!(attempts.load(Ordering::SeqCst), 3);

	assert!(supervisor.is_empty());
}

#[tokio::test]
async fn Restart_Budget_Exhaustion_Reports_Panicked() {
	let mut supervisor: Supervisor<u32> = Supervisor::new();

	let attempts = Arc::new(AtomicU32::new(0));

	let counter = attempts.clone();

	let child = supervisor.spawn_restartable(
		move || {
			counter.fetch_add(1, Ordering::SeqCst);

			async { fail_child() }
		},
		RestartPolicy::up_to(2),
	);

	let exit = supervisor.join_next().await.expect("exhausted child exits");

	assert_eq!(exit.child, child);

	assert_eq!(exit.outcome, ChildOutcome::Panicked);

	assert_eq!(exit.restarts, 2);

	assert_eq!(supervisor.restarts(), 2);

	assert_eq!(attempts.load(Ordering::SeqCst), 3);

	assert!(supervisor.is_empty());
}

#[tokio::test]
async fn Panicking_Restart_Factory_Is_Reported_As_Panicked() {
	let mut supervisor: Supervisor<u32> = Supervisor::new();

	let calls = Arc::new(AtomicU32::new(0));

	let counter = calls.clone();

	let child = supervisor.spawn_restartable(
		move || -> std::pin::Pin<
			Box<dyn std::future::Future<Output = u32> + Send>,

		> {

			if counter.fetch_add(1, Ordering::SeqCst) == 0 {
				Box::pin(async { fail_child() })
			} else {
				panic!("restart factory panicked")
			}
		},

		RestartPolicy::up_to(3),
	);

	let exit = supervisor
		.join_next()
		.await
		.expect("factory panic is reported as an exit");

	assert_eq!(exit.child, child);

	assert_eq!(exit.outcome, ChildOutcome::Panicked);

	assert_eq!(exit.restarts, 1);

	assert_eq!(supervisor.restarts(), 1);

	assert_eq!(calls.load(Ordering::SeqCst), 2);

	assert!(supervisor.is_empty());
}

#[tokio::test]
async fn Restart_Policy_None_Makes_First_Panic_Terminal() {
	let mut supervisor: Supervisor<u32> = Supervisor::new();

	let attempts = Arc::new(AtomicU32::new(0));

	let counter = attempts.clone();

	let child = supervisor.spawn_restartable(
		move || {
			counter.fetch_add(1, Ordering::SeqCst);

			async { fail_child() }
		},
		RestartPolicy::none(),
	);

	let exit = supervisor.join_next().await.expect("child exits");

	assert_eq!(exit.child, child);

	assert_eq!(exit.outcome, ChildOutcome::Panicked);

	assert_eq!(exit.restarts, 0);

	assert_eq!(supervisor.restarts(), 0);

	assert_eq!(attempts.load(Ordering::SeqCst), 1);

	assert_eq!(RestartPolicy::default(), RestartPolicy::none());
}

#[tokio::test]
async fn Aborted_Restartable_Child_Is_Not_Restarted() {
	let mut supervisor: Supervisor<u32> = Supervisor::new();

	let attempts = Arc::new(AtomicU32::new(0));

	let counter = attempts.clone();

	let child = supervisor.spawn_restartable(
		move || {
			counter.fetch_add(1, Ordering::SeqCst);

			std::future::pending::<u32>()
		},
		RestartPolicy::up_to(5),
	);

	assert!(supervisor.abort(child));

	let exit = supervisor.join_next().await.expect("cancelled child exits");

	assert_eq!(exit.child, child);

	assert_eq!(exit.outcome, ChildOutcome::Cancelled);

	assert_eq!(exit.restarts, 0);

	assert_eq!(supervisor.restarts(), 0);

	assert_eq!(attempts.load(Ordering::SeqCst), 1);

	assert!(supervisor.is_empty());
}

#[tokio::test]
async fn Shutdown_Aborts_And_Awaits_All_Children() {
	let mut supervisor: Supervisor<u32> = Supervisor::new();

	let first = supervisor.spawn(std::future::pending::<u32>());

	let second = supervisor.spawn(std::future::pending::<u32>());

	assert!(supervisor.contains(first));

	assert!(supervisor.contains(second));

	assert!(supervisor.shutdown(Duration::from_secs(5)).await);

	assert!(supervisor.is_empty());

	assert!(!supervisor.contains(first));

	assert!(!supervisor.contains(second));

	// Shutting down an empty supervisor is immediately successful.
	assert!(supervisor.shutdown(Duration::from_secs(5)).await);

	assert!(supervisor.shutdown(Duration::ZERO).await);
}

#[tokio::test]
async fn Shutdown_Does_Not_Restart_Panicking_Children() {
	let mut supervisor: Supervisor<u32> = Supervisor::new();

	let attempts = Arc::new(AtomicU32::new(0));

	let counter = attempts.clone();

	supervisor.spawn_restartable(
		move || {
			counter.fetch_add(1, Ordering::SeqCst);

			async { fail_child() }
		},
		RestartPolicy::up_to(10),
	);

	assert!(supervisor.shutdown(Duration::from_secs(5)).await);

	assert_eq!(attempts.load(Ordering::SeqCst), 1);

	assert_eq!(supervisor.restarts(), 0);

	assert!(supervisor.is_empty());
}

#[tokio::test]
async fn Zero_Shutdown_Timeout_Reports_Unjoined_Children() {
	let mut supervisor: Supervisor<u32> = Supervisor::new();

	supervisor.spawn(std::future::pending::<u32>());

	assert!(!supervisor.shutdown(Duration::ZERO).await);

	assert!(supervisor.shutdown(Duration::from_secs(5)).await);

	assert!(supervisor.is_empty());
}

#[tokio::test]
async fn Huge_Shutdown_Timeout_Is_Treated_As_No_Deadline() {
	let mut supervisor: Supervisor<u32> = Supervisor::new();

	supervisor.spawn(std::future::pending::<u32>());

	assert!(supervisor.shutdown(Duration::MAX).await);

	assert!(supervisor.is_empty());
}

#[tokio::test]
async fn Dropping_Supervisor_Aborts_Its_Children() {
	let dropped = Arc::new(AtomicBool::new(false));

	let mut supervisor: Supervisor<()> = Supervisor::new();

	let marker = DropMarker(dropped.clone());

	supervisor.spawn(async move {
		let _marker = marker;

		std::future::pending::<()>().await;
	});

	assert_eq!(supervisor.len(), 1);

	drop(supervisor);

	for _ in 0..500 {
		if dropped.load(Ordering::SeqCst) {
			break;
		}

		tokio::task::yield_now().await;
	}

	assert!(dropped.load(Ordering::SeqCst));
}

#[tokio::test]
async fn Supervises_Reactor_And_Proactor_Tasks() {
	let mut supervisor: Supervisor<()> = Supervisor::new();

	let (events_tx, mut events_rx) = tokio::sync::mpsc::unbounded_channel();

	let (handle, child): (ReactorHandle<u32>, ChildID) = supervisor
		.spawn_reactor(Echo, 8, move |event: u32| {
			let _ = events_tx.send(event);
		});

	assert!(supervisor.contains(child));

	handle.send(7).await.unwrap();

	assert_eq!(events_rx.recv().await, Some(7));

	handle.close();

	drop(handle);

	let exit = supervisor.join_next().await.expect("reactor task exits");

	assert_eq!(exit.child, child);

	assert_eq!(exit.outcome, ChildOutcome::Completed(()));

	assert!(supervisor.is_empty());

	let (events_tx, mut events_rx) = tokio::sync::mpsc::unbounded_channel();

	let (handle, child): (ProactorHandle<u32>, ChildID) = supervisor
		.spawn_proactor(Forward, 8, move |event: u32| {
			let _ = events_tx.send(event);
		});

	assert!(supervisor.contains(child));

	handle.send(10).await.unwrap();

	assert_eq!(events_rx.recv().await, Some(11));

	handle.close();

	drop(handle);

	let exit = supervisor.join_next().await.expect("proactor task exits");

	assert_eq!(exit.child, child);

	assert_eq!(exit.outcome, ChildOutcome::Completed(()));

	assert!(supervisor.is_empty());

	// Aborting a supervised actor cancels its runner task.
	let (handle, child): (ReactorHandle<u32>, ChildID) =
		supervisor.spawn_reactor(Echo, 8, |_event: u32| {});

	assert!(supervisor.abort(child));

	let exit = supervisor.join_next().await.expect("aborted actor exits");

	assert_eq!(exit.child, child);

	assert_eq!(exit.outcome, ChildOutcome::Cancelled);

	assert!(handle.is_closed());

	drop(handle);
}

#[tokio::test]
async fn Debug_Reports_Supervisor_State() {
	let mut supervisor: Supervisor<u32> = Supervisor::new();

	let empty = format!("{supervisor:?}");

	assert!(empty.contains("Supervisor"));

	assert!(empty.contains("len: 0"));

	supervisor.spawn(std::future::pending::<u32>());

	let busy = format!("{supervisor:?}");

	assert!(busy.contains("len: 1"));

	assert!(busy.contains("restarts: 0"));

	supervisor.abort_all();

	assert!(supervisor.shutdown(Duration::from_secs(5)).await);
}

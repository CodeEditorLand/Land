//! # Hosted::Test::Debounce: coalescer and owned timer gates
//!
//! ## Contract
//!
//! - `Coalescer` MUST keep one latest value per key, slide the deadline on
//!   every accepted submission and return the latest value exactly once.
//! - `Coalescer` MUST reject stale generations without changing pending work,
//!   flush only aged entries in ascending key order and count every outcome.
//! - `Coalescer` MUST bound distinct keys, keep coalescing existing keys at
//!   capacity, drop new keys as `Full`, clamp zero capacity to one, drain on
//!   `Flush` while invalidating older ticks, and permanently reject work after
//!   `Dispose` while counting discarded entries.
//! - `Coalescer` MUST read deadlines from its injected `Hosted::Time::Clock::Clock`
//!   uptime so a `Manual_Clock` drives every deadline without sleeping and a
//!   wall-clock jump never moves a deadline.
//! - `Timer` MUST fire once with its generation, abort a previous timer on
//!   re-arm, stop firing after `Disarm`/`Dispose`, refuse to arm after
//!   `Dispose` and leave no task after drop.
//! - A timer-driven coalescer MUST flush one batch with the latest values and
//!   treat a duplicate tick with the same generation as stale.
//!
//! ## Limits
//!
//! - Coalescer cases use a `Manual_Clock` and never sleep; timer cases use
//!   short real delays and bounded receive timeouts.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

fn Key(Text: &str) -> String { Text.to_string() }

#[test]
fn Latest_Value_Wins_And_Sliding_Deadline_Extends() {
	let Clock = Clock_Of();

	let mut Pending = Coalescer::<String, u32>::With_Clock(
		Options::New(Duration::from_millis(100), 4),
		Clock.clone(),
	);

	assert_eq!(Pending.Submit(Key("a"), 1), Submit_Outcome::Accepted);

	Clock.Advance_Millis(60);

	assert_eq!(Pending.Submit(Key("a"), 2), Submit_Outcome::Coalesced);

	assert_eq!(Pending.Pending(), 1);

	assert_eq!(Pending.Delay(), Duration::from_millis(100));

	let Stats = Pending.Stats();

	assert_eq!((Stats.Accepted, Stats.Coalesced, Stats.Pending), (1, 1, 1));

	let Arm = Pending.Arm_After().expect("pending key arms");

	assert_eq!(Arm.Generation, 0);

	assert_eq!(Arm.Delay, Duration::from_millis(100));

	// The original deadline passed, but the latest value slid it to 160 ms.
	Clock.Advance_Millis(40);

	assert!(matches!(Pending.Tick(0), Tick_Outcome::Pending));

	let Stats = Pending.Stats();

	assert_eq!((Stats.Ticks, Stats.Idle_Ticks, Stats.Stale_Ticks), (1, 1, 0));

	let Arm = Pending.Arm_After().expect("still pending");

	assert_eq!(Arm.Generation, 1);

	assert_eq!(Arm.Delay, Duration::from_millis(60));

	Clock.Advance_Millis(60);

	match Pending.Tick(Arm.Generation) {
		Tick_Outcome::Ready { Entries } => {
			assert_eq!(Entries, vec![(Key("a"), 2)]);
		},

		Other => panic!("expected Ready, got {Other:?}"),
	}

	assert_eq!(Pending.Pending(), 0);

	assert!(Pending.Arm_After().is_none());

	let Stats = Pending.Stats();

	assert_eq!(
		(Stats.Ticks, Stats.Flushes, Stats.Flushed_Entries, Stats.Pending),
		(2, 1, 1, 0)
	);
}

#[test]
fn Stale_Generation_Ticks_Are_Rejected_And_Counted() {
	let Clock = Clock_Of();

	let mut Pending = Coalescer::<String, u32>::With_Clock(
		Options::New(Duration::from_millis(50), 4),
		Clock.clone(),
	);

	Pending.Submit(Key("a"), 1);

	assert!(matches!(Pending.Tick(5), Tick_Outcome::Stale));

	assert_eq!(Pending.Pending(), 1);

	assert_eq!(Pending.Generation(), 0);

	let Stats = Pending.Stats();

	assert_eq!((Stats.Ticks, Stats.Stale_Ticks, Stats.Flushes), (0, 1, 0));

	Clock.Advance_Millis(50);

	match Pending.Tick(0) {
		Tick_Outcome::Ready { Entries } => {
			assert_eq!(Entries, vec![(Key("a"), 1)])
		},

		Other => {
			panic!("expected Ready for the current generation, got {Other:?}")
		},
	}

	// The accepted tick consumed generation 0; a repeated tick is stale.
	assert!(matches!(Pending.Tick(0), Tick_Outcome::Stale));

	let Stats = Pending.Stats();

	assert_eq!((Stats.Ticks, Stats.Stale_Ticks, Stats.Flushes), (1, 2, 1));
}

#[test]
fn Capacity_Is_Bounded_And_Drops_Newest_Without_Evicting() {
	let Clock = Clock_Of();

	let mut Pending = Coalescer::<String, u32>::With_Clock(
		Options::New(Duration::from_millis(100), 2),
		Clock.clone(),
	);

	assert_eq!(Pending.Submit(Key("b"), 1), Submit_Outcome::Accepted);

	assert_eq!(Pending.Submit(Key("a"), 2), Submit_Outcome::Accepted);

	assert_eq!(Pending.Submit(Key("c"), 3), Submit_Outcome::Full);

	// An existing key still coalesces at capacity.
	assert_eq!(Pending.Submit(Key("b"), 4), Submit_Outcome::Coalesced);

	assert_eq!(Pending.Pending(), 2);

	let Stats = Pending.Stats();

	assert_eq!(
		(Stats.Accepted, Stats.Coalesced, Stats.Rejected_Full, Stats.Pending),
		(2, 1, 1, 2)
	);

	Clock.Advance_Millis(100);

	match Pending.Tick(0) {
		Tick_Outcome::Ready { Entries } => {
			assert_eq!(Entries, vec![(Key("a"), 2), (Key("b"), 4)]);
		},

		Other => panic!("expected ascending ready entries, got {Other:?}"),
	}
}

#[test]
fn Zero_Capacity_Clamps_To_One() {
	let Options = Options::New(Duration::from_millis(10), 0);

	assert_eq!(Options.Capacity, 1);

	let mut Pending = Coalescer::<String, u32>::With_Clock(Options, Clock_Of());

	assert_eq!(Pending.Submit(Key("a"), 1), Submit_Outcome::Accepted);

	assert_eq!(Pending.Submit(Key("b"), 2), Submit_Outcome::Full);
}

#[test]
fn Get_Reads_The_Pending_Value_Without_Consuming_Or_Sliding_It() {
	let Clock = Clock_Of();

	let mut Pending = Coalescer::<String, u32>::With_Clock(
		Options::New(Duration::from_millis(100), 4),
		Clock.clone(),
	);

	assert_eq!(Pending.Get(&Key("a")), None);

	Pending.Submit(Key("a"), 1);

	Pending.Submit(Key("a"), 2);

	assert_eq!(Pending.Get(&Key("a")), Some(&2));

	assert_eq!(Pending.Pending(), 1);

	let Arm = Pending.Arm_After().expect("pending key arms");

	assert_eq!(Arm.Delay, Duration::from_millis(100));

	Clock.Advance_Millis(100);

	match Pending.Tick(Arm.Generation) {
		Tick_Outcome::Ready { Entries } => {
			assert_eq!(Entries, vec![(Key("a"), 2)]);
		},

		Other => panic!("expected Ready, got {Other:?}"),
	}

	assert_eq!(Pending.Get(&Key("a")), None);
}

#[test]
fn Flush_Drains_In_Key_Order_And_Invalidates_Armed_Tick() {
	let mut Pending = Coalescer::<String, u32>::With_Clock(
		Options::New(Duration::from_millis(100), 4),
		Clock_Of(),
	);

	Pending.Submit(Key("b"), 1);

	Pending.Submit(Key("a"), 2);

	assert_eq!(Pending.Generation(), 0);

	assert_eq!(Pending.Flush(), vec![(Key("a"), 2), (Key("b"), 1)]);

	assert_eq!(Pending.Generation(), 1);

	assert_eq!(Pending.Pending(), 0);

	assert!(matches!(Pending.Tick(0), Tick_Outcome::Stale));

	// An empty manual flush does not count as a flush.
	assert!(Pending.Flush().is_empty());

	let Stats = Pending.Stats();

	assert_eq!(
		(Stats.Manual_Flushes, Stats.Flushed_Entries, Stats.Stale_Ticks),
		(1, 2, 1)
	);
}

#[test]
fn Dispose_Discards_Pending_And_Rejects_Later_Work() {
	let mut Pending = Coalescer::<String, u32>::With_Clock(
		Options::New(Duration::from_millis(100), 4),
		Clock_Of(),
	);

	Pending.Submit(Key("a"), 1);

	Pending.Submit(Key("b"), 2);

	let Generation = Pending.Generation();

	assert_eq!(Pending.Dispose(), Dispose_Outcome::Disposed { Discarded: 2 });

	assert_eq!(Pending.Dispose(), Dispose_Outcome::Already_Closed);

	assert!(Pending.Is_Closed());

	assert_eq!(Pending.Pending(), 0);

	assert!(Pending.Generation() > Generation);

	assert_eq!(Pending.Submit(Key("c"), 3), Submit_Outcome::Closed);

	assert!(matches!(Pending.Tick(Pending.Generation()), Tick_Outcome::Closed));

	assert!(Pending.Arm_After().is_none());

	assert!(Pending.Flush().is_empty());

	let Stats = Pending.Stats();

	assert_eq!(
		(
			Stats.Discarded_Entries,
			Stats.Rejected_Closed,
			Stats.Pending,
			Stats.Closed
		),
		(2, 1, 0, true)
	);
}

#[test]
fn Early_Tick_Only_Flushes_Aged_Entries() {
	let Clock = Clock_Of();

	let mut Pending = Coalescer::<String, u32>::With_Clock(
		Options::New(Duration::from_millis(100), 4),
		Clock.clone(),
	);

	Pending.Submit(Key("early"), 1);

	Clock.Advance_Millis(60);

	Pending.Submit(Key("late"), 2);

	Clock.Advance_Millis(40);

	match Pending.Tick(0) {
		Tick_Outcome::Ready { Entries } => {
			assert_eq!(Entries, vec![(Key("early"), 1)]);
		},

		Other => panic!("expected only the aged entry, got {Other:?}"),
	}

	let Arm = Pending.Arm_After().expect("late entry remains");

	assert_eq!(Arm.Generation, 1);

	assert_eq!(Arm.Delay, Duration::from_millis(60));

	Clock.Advance_Millis(60);

	match Pending.Tick(Arm.Generation) {
		Tick_Outcome::Ready { Entries } => {
			assert_eq!(Entries, vec![(Key("late"), 2)]);
		},

		Other => panic!("expected the late entry, got {Other:?}"),
	}

	let Stats = Pending.Stats();

	assert_eq!(
		(Stats.Flushes, Stats.Flushed_Entries, Stats.Pending),
		(2, 2, 0)
	);
}

#[test]
fn Wall_Jump_Does_Not_Move_Deadline_And_Submit_At_Requeues_Aged() {
	let Clock = Arc::new(Manual_Clock::New(1_700_000_000_000));

	let mut Pending = Coalescer::<String, u32>::With_Clock(
		Options::New(Duration::from_millis(100), 4),
		Clock.clone(),
	);

	Pending.Submit(Key("a"), 1);

	// A backward wall-clock jump must not move the monotonic deadline.
	Clock.Set_Wall_Millis(0);

	let Arm = Pending.Arm_After().expect("pending key arms");

	assert_eq!(Arm.Delay, Duration::from_millis(100));

	Clock.Advance_Millis(100);

	match Pending.Tick(0) {
		Tick_Outcome::Ready { Entries } => {
			assert_eq!(Entries, vec![(Key("a"), 1)]);
		},

		Other => panic!("expected Ready, got {Other:?}"),
	}

	// Restoring an aged entry measured one delay before now is due at once.
	assert_eq!(
		Pending.Submit_At(Key("a"), 7, Duration::from_millis(0)),
		Submit_Outcome::Accepted
	);

	let Arm = Pending.Arm_After().expect("aged entry arms immediately");

	assert_eq!(Arm.Delay, Duration::ZERO);

	match Pending.Tick(Arm.Generation) {
		Tick_Outcome::Ready { Entries } => {
			assert_eq!(Entries, vec![(Key("a"), 7)]);
		},

		Other => panic!("expected Ready, got {Other:?}"),
	}

	// Restoring at the current uptime waits one full delay again.
	assert_eq!(
		Pending.Submit_At(Key("b"), 8, Pending.Uptime()),
		Submit_Outcome::Accepted
	);

	let Arm = Pending.Arm_After().expect("restored entry arms");

	assert_eq!(Arm.Delay, Duration::from_millis(100));
}

#[tokio::test]
async fn Timer_Fires_With_Generation_And_Rearm_Aborts_Previous() {
	let (Sender, mut Receiver) = mpsc::channel::<u64>(4);

	let mut Timer = Timer::New();

	let First = Sender.clone();

	assert!(Timer.Arm(Duration::from_millis(40), 7, move |Generation| {
		let _ = First.try_send(Generation);
	}));

	assert!(Timer.Is_Armed());

	assert_eq!(Timer.Generation(), Some(7));

	let Second = Sender.clone();

	assert!(Timer.Arm(Duration::from_millis(30), 8, move |Generation| {
		let _ = Second.try_send(Generation);
	}));

	let Received =
		tokio::time::timeout(Duration::from_secs(2), Receiver.recv())
			.await
			.expect("timer fired in time")
			.expect("channel stayed open");

	assert_eq!(Received, 8);

	// Wait past the first timer's original delay: it was aborted on re-arm.
	tokio::time::sleep(Duration::from_millis(70)).await;

	assert!(Receiver.try_recv().is_err());

	assert!(!Timer.Is_Armed());
}

#[tokio::test]
async fn Timer_Disarm_And_Dispose_Prevent_Wakes() {
	let (Sender, mut Receiver) = mpsc::channel::<u64>(4);

	let mut Timer = Timer::New();

	let First = Sender.clone();

	assert!(Timer.Arm(Duration::from_millis(20), 1, move |Generation| {
		let _ = First.try_send(Generation);
	}));

	assert!(Timer.Disarm());

	assert!(!Timer.Disarm());

	assert_eq!(Timer.Generation(), None);

	tokio::time::sleep(Duration::from_millis(60)).await;

	assert!(Receiver.try_recv().is_err());

	let Second = Sender.clone();

	assert!(Timer.Arm(Duration::from_millis(20), 2, move |Generation| {
		let _ = Second.try_send(Generation);
	}));

	assert!(Timer.Dispose());

	assert!(Timer.Is_Disposed());

	tokio::time::sleep(Duration::from_millis(60)).await;

	assert!(Receiver.try_recv().is_err());

	let Third = Sender.clone();

	assert!(!Timer.Arm(Duration::from_millis(10), 3, move |Generation| {
		let _ = Third.try_send(Generation);
	}));
}

#[tokio::test]
async fn Dropped_Timer_Leaves_No_Wake() {
	let (Sender, mut Receiver) = mpsc::channel::<u64>(4);

	{
		let mut Timer = Timer::New();

		assert!(Timer.Arm(Duration::from_millis(20), 4, move |Generation| {
			let _ = Sender.try_send(Generation);
		}));
	}

	tokio::time::sleep(Duration::from_millis(60)).await;

	assert!(Receiver.try_recv().is_err());
}

#[tokio::test]
async fn Timer_Driven_Coalescer_Flushes_One_Batch_With_Latest_Values() {
	let (Tick_Sender, mut Tick_Receiver) = mpsc::channel::<u64>(8);

	let Clock = Clock_Of();

	let mut Pending = Coalescer::<String, u32>::With_Clock(
		Options::New(Duration::from_millis(30), 8),
		Clock.clone(),
	);

	let mut Timer = Timer::New();

	assert_eq!(Pending.Submit(Key("x"), 1), Submit_Outcome::Accepted);

	assert_eq!(Pending.Submit(Key("y"), 1), Submit_Outcome::Accepted);

	assert_eq!(Pending.Submit(Key("x"), 2), Submit_Outcome::Coalesced);

	let Arm = Pending.Arm_After().expect("work is pending");

	let Wake = Tick_Sender.clone();

	assert!(Timer.Arm(Arm.Delay, Arm.Generation, move |Generation| {
		let _ = Wake.try_send(Generation);
	}));

	let Generation =
		tokio::time::timeout(Duration::from_secs(2), Tick_Receiver.recv())
			.await
			.expect("timer tick arrived")
			.expect("tick channel stayed open");

	assert_eq!(Generation, 0);

	Clock.Advance_Millis(30);

	match Pending.Tick(Generation) {
		Tick_Outcome::Ready { Entries } => {
			assert_eq!(Entries, vec![(Key("x"), 2), (Key("y"), 1)]);
		},

		Other => panic!("expected one ready batch, got {Other:?}"),
	}

	assert!(Pending.Arm_After().is_none());

	assert!(matches!(Pending.Tick(Generation), Tick_Outcome::Stale));

	let Stats = Pending.Stats();

	assert_eq!(
		(Stats.Accepted, Stats.Coalesced, Stats.Flushes, Stats.Stale_Ticks),
		(2, 1, 1, 1)
	);
}

#[tokio::test]
async fn Flush_Before_Timer_Fire_Makes_The_Late_Tick_Stale() {
	let (Tick_Sender, mut Tick_Receiver) = mpsc::channel::<u64>(8);

	let mut Pending = Coalescer::<String, u32>::With_Clock(
		Options::New(Duration::from_millis(30), 8),
		Clock_Of(),
	);

	let mut Timer = Timer::New();

	Pending.Submit(Key("a"), 1);

	let Arm = Pending.Arm_After().expect("work is pending");

	let Wake = Tick_Sender.clone();

	assert!(Timer.Arm(Arm.Delay, Arm.Generation, move |Generation| {
		let _ = Wake.try_send(Generation);
	}));

	assert_eq!(Pending.Flush(), vec![(Key("a"), 1)]);

	let Generation =
		tokio::time::timeout(Duration::from_secs(2), Tick_Receiver.recv())
			.await
			.expect("timer tick arrived")
			.expect("tick channel stayed open");

	assert!(matches!(Pending.Tick(Generation), Tick_Outcome::Stale));

	let Stats = Pending.Stats();

	assert_eq!(
		(Stats.Manual_Flushes, Stats.Stale_Ticks, Stats.Flushes, Stats.Pending),
		(1, 1, 0, 0)
	);
}

use std::{sync::Arc, time::Duration};

use Hosted::{
	Debounce::{
		Coalescer::Coalescer,
		Dispose_Outcome::Dispose_Outcome,
		Options::Options,
		Submit_Outcome::Submit_Outcome,
		Tick_Outcome::Tick_Outcome,
		Timer::Timer,
	},
	Time::Manual_Clock::Manual_Clock,
};
use tokio::sync::mpsc;

fn Clock_Of() -> Arc<Manual_Clock> { Arc::new(Manual_Clock::New(0)) }

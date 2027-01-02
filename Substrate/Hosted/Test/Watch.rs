//! # Hosted::Test::Watch: the shared watch session and callback adapter gates
//!
//! ## Contract
//!
//! - `Ignore::Default` MUST skip build and metadata segments at separator
//!   boundaries and MUST NOT skip `.git/index`, `.git/HEAD` or user sources.
//! - `Session` MUST drop ignored paths before capacity, keep the latest kind
//!   per path with a sliding deadline, reject stale generations, drop newest at
//!   capacity and stop work after `Dispose`.
//! - `Adapter` MUST invoke its callback once per ready event in ascending path
//!   order, count deliveries and never invoke the callback after disposal.
//!
//! ## Limits
//!
//! - Cases use a `Manual_Clock` and never sleep.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

fn Event_Of(Path: &str, Kind: Kind) -> Event {
	Event { Path: std::path::PathBuf::from(Path), Kind }
}

fn Options_Of() -> Options { Options::New(Duration::from_millis(100), 4) }

fn Clock_Of() -> Arc<Manual_Clock> { Arc::new(Manual_Clock::New(0)) }

#[test]
fn Ignore_Skips_Default_Build_Segments_And_Keeps_Sources() {
	assert!(Ignore::Default(std::path::Path::new(
		"/repo/Target/debug/build/foo/out.o"
	)));

	assert!(Ignore::Default(std::path::Path::new(
		"/repo/node_modules/pkg/index.js"
	)));

	assert!(Ignore::Default(std::path::Path::new(
		"/repo/.git/objects/ab/cdef"
	)));

	assert!(!Ignore::Default(std::path::Path::new("/repo/.git/index")));

	assert!(!Ignore::Default(std::path::Path::new("/repo/.git/HEAD")));

	assert!(!Ignore::Default(std::path::Path::new(
		"/repo/Source/Application/Foo.ts"
	)));

	assert!(!Ignore::Default(std::path::Path::new("/repo/target-info/a.ts")));

	assert!(!Ignore::Fn(std::path::Path::new("/repo/target/a.ts"), &[]));
}

#[test]
fn Ignore_Matches_Leading_Segments_And_Owned_Segment_Lists() {
	// The ignored segment is the first component after the root/leading
	// separator: it must still match at that boundary.
	assert!(Ignore::Default(std::path::Path::new("/target/out.ts")));

	assert!(Ignore::Default(std::path::Path::new("target/out.ts")));

	assert!(Ignore::Default(std::path::Path::new(".git/objects/ab/cdef")));

	assert!(!Ignore::Default(std::path::Path::new("/target-info/out.ts")));

	assert!(!Ignore::Default(std::path::Path::new("target-info/out.ts")));

	// Owned segment lists (for example a process-environment override) share
	// the same boundary matcher without a parallel implementation.
	let Owned: Vec<String> =
		vec!["build".to_string(), ".git\\objects".to_string()];

	assert!(Ignore::Fn_Owned(
		std::path::Path::new("/repo/build/out.js"),
		&Owned
	));

	assert!(Ignore::Fn_Owned(
		std::path::Path::new("/repo/.git/objects/ab"),
		&Owned
	));

	assert!(!Ignore::Fn_Owned(
		std::path::Path::new("/repo/builder/out.js"),
		&Owned
	));

	assert!(!Ignore::Fn_Owned(
		std::path::Path::new("/repo/target/out.js"),
		&Owned
	));
}

#[test]
fn Ignored_Events_Do_Not_Consume_Capacity() {
	let mut Watched = Session::With_Clock(
		Options::New(Duration::from_millis(100), 1),
		Clock_Of(),
	);

	assert_eq!(
		Watched.Submit(Event_Of("/repo/node_modules/a.js", Kind::Modify)),
		Submit_Outcome::Ignored
	);

	assert_eq!(Watched.Filtered(), 1);

	assert_eq!(Watched.Pending(), 0);

	assert_eq!(
		Watched.Submit(Event_Of("/repo/Source/a.ts", Kind::Create)),
		Submit_Outcome::Accepted
	);

	assert_eq!(Watched.Pending(), 1);
}

#[test]
fn Latest_Kind_Wins_And_Sliding_Deadline_Extends() {
	let Clock = Clock_Of();

	let mut Watched = Session::With_Clock(Options_Of(), Clock.clone());

	assert_eq!(
		Watched.Submit(Event_Of("/repo/a.ts", Kind::Modify)),
		Submit_Outcome::Accepted
	);

	Clock.Advance_Millis(60);

	assert_eq!(
		Watched.Submit(Event_Of("/repo/a.ts", Kind::Remove)),
		Submit_Outcome::Coalesced
	);

	assert_eq!(Watched.Pending(), 1);

	let Arm = Watched.Arm_After().expect("pending path arms");

	assert_eq!(Arm.Delay, Duration::from_millis(100));

	Clock.Advance_Millis(40);

	assert_eq!(Watched.Tick(Arm.Generation), Tick_Outcome::Pending);

	let Arm = Watched.Arm_After().expect("still pending");

	assert_eq!(Arm.Delay, Duration::from_millis(60));

	Clock.Advance_Millis(60);

	assert_eq!(
		Watched.Tick(Arm.Generation),
		Tick_Outcome::Ready {
			Events: vec![Event_Of("/repo/a.ts", Kind::Remove)],
		}
	);

	assert_eq!(Watched.Pending(), 0);

	let Stats = Watched.Stats();

	assert_eq!((Stats.Accepted, Stats.Coalesced, Stats.Flushes), (1, 1, 1));
}

#[test]
fn Capacity_Drops_Newest_And_Keeps_Coalescing_Existing_Paths() {
	let Clock = Clock_Of();

	let mut Watched = Session::With_Clock(
		Options::New(Duration::from_millis(100), 2),
		Clock.clone(),
	);

	assert_eq!(
		Watched.Submit(Event_Of("/repo/b.ts", Kind::Create)),
		Submit_Outcome::Accepted
	);

	assert_eq!(
		Watched.Submit(Event_Of("/repo/a.ts", Kind::Create)),
		Submit_Outcome::Accepted
	);

	assert_eq!(
		Watched.Submit(Event_Of("/repo/c.ts", Kind::Create)),
		Submit_Outcome::Full
	);

	assert_eq!(
		Watched.Submit(Event_Of("/repo/b.ts", Kind::Modify)),
		Submit_Outcome::Coalesced
	);

	let Arm = Watched.Arm_After().expect("pending paths arm");

	Clock.Advance_Millis(100);

	assert_eq!(
		Watched.Tick(Arm.Generation),
		Tick_Outcome::Ready {
			Events: vec![
				Event_Of("/repo/a.ts", Kind::Create),
				Event_Of("/repo/b.ts", Kind::Modify),
			],
		}
	);

	assert_eq!(Watched.Stats().Rejected_Full, 1);
}

#[test]
fn Stale_Generation_Is_Rejected_Without_Touching_Pending_Work() {
	let Clock = Clock_Of();

	let mut Watched = Session::With_Clock(Options_Of(), Clock.clone());

	Watched.Submit(Event_Of("/repo/a.ts", Kind::Modify));

	assert_eq!(Watched.Tick(5), Tick_Outcome::Stale);

	assert_eq!(Watched.Pending(), 1);

	assert_eq!(Watched.Generation(), 0);

	let Arm = Watched.Arm_After().expect("still pending");

	Clock.Advance_Millis(100);

	assert!(matches!(Watched.Tick(Arm.Generation), Tick_Outcome::Ready { .. }));

	assert_eq!(Watched.Tick(Arm.Generation), Tick_Outcome::Stale);
}

#[test]
fn Adapter_Delivers_Ready_Events_Once_And_Flushes_In_Order() {
	let Delivered =
		std::rc::Rc::new(std::cell::RefCell::new(Vec::<Event>::new()));

	let Sink = Delivered.clone();

	let Clock = Clock_Of();

	let mut Watched =
		Adapter::With_Clock(Options_Of(), Clock.clone(), move |Each: Event| {
			Sink.borrow_mut().push(Each);
		});

	assert_eq!(
		Watched.Notify(Event_Of("/repo/b.ts", Kind::Create)),
		Submit_Outcome::Accepted
	);

	assert_eq!(
		Watched.Notify(Event_Of("/repo/a.ts", Kind::Create)),
		Submit_Outcome::Accepted
	);

	assert_eq!(
		Watched.Notify(Event_Of("/repo/a.ts", Kind::Modify)),
		Submit_Outcome::Coalesced
	);

	let Arm = Watched.Arm_After().expect("pending paths arm");

	Clock.Advance_Millis(100);

	assert!(matches!(
		Watched.Drain(Arm.Generation),
		Tick_Outcome::Ready { .. }
	));

	assert_eq!(
		*Delivered.borrow(),
		vec![
			Event_Of("/repo/a.ts", Kind::Modify),
			Event_Of("/repo/b.ts", Kind::Create),
		]
	);

	assert_eq!(Watched.Delivered(), 2);

	// A repeated tick with the consumed generation is stale and delivers
	// nothing.
	assert_eq!(Watched.Drain(Arm.Generation), Tick_Outcome::Stale);

	assert_eq!(Watched.Delivered(), 2);

	Watched.Notify(Event_Of("/repo/c.ts", Kind::Remove));

	assert_eq!(Watched.Flush(), 1);

	assert_eq!(Watched.Delivered(), 3);

	assert_eq!(
		Delivered.borrow().last().cloned(),
		Some(Event_Of("/repo/c.ts", Kind::Remove))
	);
}

#[test]
fn Adapter_Stops_Delivering_After_Session_Disposal() {
	let Delivered =
		std::rc::Rc::new(std::cell::RefCell::new(Vec::<Event>::new()));

	let Sink = Delivered.clone();

	let mut Watched =
		Adapter::With_Clock(Options_Of(), Clock_Of(), move |Each: Event| {
			Sink.borrow_mut().push(Each);
		});

	Watched.Notify(Event_Of("/repo/a.ts", Kind::Modify));

	assert_eq!(Watched.Dispose(), Dispose_Outcome::Disposed { Discarded: 1 });

	assert_eq!(Watched.Dispose(), Dispose_Outcome::Already_Closed);

	assert_eq!(
		Watched.Notify(Event_Of("/repo/b.ts", Kind::Create)),
		Submit_Outcome::Closed
	);

	assert_eq!(Watched.Drain(0), Tick_Outcome::Closed);

	assert_eq!(Watched.Flush(), 0);

	assert!(Delivered.borrow().is_empty());

	assert_eq!(Watched.Delivered(), 0);
}

#[test]
fn Kind_Round_Trips_Backend_Spellings() {
	assert_eq!(Kind::From_Str("created"), Some(Kind::Create));

	assert_eq!(Kind::From_Str("Changed"), Some(Kind::Modify));

	assert_eq!(Kind::From_Str("deleted"), Some(Kind::Remove));

	assert_eq!(Kind::From_Str("moved"), Some(Kind::Rename));

	assert_eq!(Kind::From_Str("chmod"), None);

	assert_eq!(Kind::Remove.As_Str(), "remove");

	// The coalescer outcome types stay re-exported by Debounce.
	assert_eq!(Coalescer_Outcome::Accepted, Coalescer_Outcome::Accepted);

	assert!(matches!(
		Coalescer_Tick::<String, u32>::Pending,
		Coalescer_Tick::Pending
	));
}

use std::{sync::Arc, time::Duration};

use Hosted::{
	Debounce::{
		Dispose_Outcome::Dispose_Outcome,
		Options::Options,
		Submit_Outcome::Submit_Outcome as Coalescer_Outcome,
		Tick_Outcome::Tick_Outcome as Coalescer_Tick,
	},
	Time::Manual_Clock::Manual_Clock,
	Watch::{
		Adapter::Adapter,
		Event::Event,
		Ignore,
		Kind::Kind,
		Session::Session,
		Submit_Outcome::Submit_Outcome,
		Tick_Outcome::Tick_Outcome,
	},
};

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
//! - Cases use explicit `Instant` values and never sleep.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::time::{Duration, Instant};

use Hosted::{
	Debounce::{
		Dispose_Outcome,
		Options,
		Submit_Outcome as Coalescer_Outcome,
		Tick_Outcome as Coalescer_Tick,
	},
	Watch::{
		Adapter,
		Event,
		Ignore,
		Kind,
		Session,
		Submit_Outcome,
		Tick_Outcome,
	},
};

fn Event_Of(Path:&str, Kind:Kind) -> Event {

	Event { Path:std::path::PathBuf::from(Path), Kind }
}

fn Options_Of() -> Options { Options::New(Duration::from_millis(100), 4) }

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
	let Owned:Vec<String> =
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

	let mut Watched = Session::New(Options::New(Duration::from_millis(100), 1));

	let Base = Instant::now();

	assert_eq!(
		Watched.Submit(Event_Of("/repo/node_modules/a.js", Kind::Modify), Base),

		Submit_Outcome::Ignored
	);

	assert_eq!(Watched.Filtered(), 1);

	assert_eq!(Watched.Pending(), 0);

	assert_eq!(
		Watched.Submit(Event_Of("/repo/Source/a.ts", Kind::Create), Base),

		Submit_Outcome::Accepted
	);

	assert_eq!(Watched.Pending(), 1);
}

#[test]
fn Latest_Kind_Wins_And_Sliding_Deadline_Extends() {

	let mut Watched = Session::New(Options_Of());

	let Base = Instant::now();

	assert_eq!(
		Watched.Submit(Event_Of("/repo/a.ts", Kind::Modify), Base),

		Submit_Outcome::Accepted
	);

	let Later = Base + Duration::from_millis(60);

	assert_eq!(
		Watched.Submit(Event_Of("/repo/a.ts", Kind::Remove), Later),

		Submit_Outcome::Coalesced
	);

	assert_eq!(Watched.Pending(), 1);

	let Arm = Watched.Arm_After(Later).expect("pending path arms");

	assert_eq!(Arm.Delay, Duration::from_millis(100));

	assert_eq!(
		Watched.Tick(Arm.Generation, Base + Duration::from_millis(100)),

		Tick_Outcome::Pending
	);

	let Arm = Watched
		.Arm_After(Base + Duration::from_millis(100))
		.expect("still pending");

	assert_eq!(Arm.Delay, Duration::from_millis(60));

	assert_eq!(
		Watched.Tick(Arm.Generation, Base + Duration::from_millis(160)),

		Tick_Outcome::Ready {
			Events:vec![Event_Of("/repo/a.ts", Kind::Remove)],
		}
	);

	assert_eq!(Watched.Pending(), 0);

	let Stats = Watched.Stats();

	assert_eq!((Stats.Accepted, Stats.Coalesced, Stats.Flushes), (1, 1, 1));
}

#[test]
fn Capacity_Drops_Newest_And_Keeps_Coalescing_Existing_Paths() {

	let mut Watched = Session::New(Options::New(Duration::from_millis(100), 2));

	let Base = Instant::now();

	assert_eq!(
		Watched.Submit(Event_Of("/repo/b.ts", Kind::Create), Base),

		Submit_Outcome::Accepted
	);

	assert_eq!(
		Watched.Submit(Event_Of("/repo/a.ts", Kind::Create), Base),

		Submit_Outcome::Accepted
	);

	assert_eq!(
		Watched.Submit(Event_Of("/repo/c.ts", Kind::Create), Base),

		Submit_Outcome::Full
	);

	assert_eq!(
		Watched.Submit(Event_Of("/repo/b.ts", Kind::Modify), Base),

		Submit_Outcome::Coalesced
	);

	let Arm = Watched.Arm_After(Base).expect("pending paths arm");

	assert_eq!(
		Watched.Tick(Arm.Generation, Base + Duration::from_millis(100)),

		Tick_Outcome::Ready {
			Events:vec![
				Event_Of("/repo/a.ts", Kind::Create),
				Event_Of("/repo/b.ts", Kind::Modify),
			],
		}
	);

	assert_eq!(Watched.Stats().Rejected_Full, 1);
}

#[test]
fn Stale_Generation_Is_Rejected_Without_Touching_Pending_Work() {

	let mut Watched = Session::New(Options_Of());

	let Base = Instant::now();

	Watched.Submit(Event_Of("/repo/a.ts", Kind::Modify), Base);

	assert_eq!(
		Watched.Tick(5, Base + Duration::from_millis(100)),

		Tick_Outcome::Stale
	);

	assert_eq!(Watched.Pending(), 1);

	assert_eq!(Watched.Generation(), 0);

	let Arm = Watched.Arm_After(Base).expect("still pending");

	assert!(matches!(
		Watched.Tick(Arm.Generation, Base + Duration::from_millis(100)),

		Tick_Outcome::Ready { .. }
	));

	assert_eq!(
		Watched.Tick(Arm.Generation, Base + Duration::from_millis(200)),

		Tick_Outcome::Stale
	);
}

#[test]
fn Adapter_Delivers_Ready_Events_Once_And_Flushes_In_Order() {

	let Delivered =
		std::rc::Rc::new(std::cell::RefCell::new(Vec::<Event>::new()));

	let Sink = Delivered.clone();

	let mut Watched = Adapter::New(Options_Of(), move |Each:Event| {
		Sink.borrow_mut().push(Each);
	});

	let Base = Instant::now();

	assert_eq!(
		Watched.Notify(Event_Of("/repo/b.ts", Kind::Create), Base),

		Submit_Outcome::Accepted
	);

	assert_eq!(
		Watched.Notify(Event_Of("/repo/a.ts", Kind::Create), Base),

		Submit_Outcome::Accepted
	);

	assert_eq!(
		Watched.Notify(Event_Of("/repo/a.ts", Kind::Modify), Base),

		Submit_Outcome::Coalesced
	);

	let Arm = Watched.Arm_After(Base).expect("pending paths arm");

	assert!(matches!(
		Watched.Drain(Arm.Generation, Base + Duration::from_millis(100)),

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
	assert_eq!(
		Watched.Drain(Arm.Generation, Base + Duration::from_millis(200)),

		Tick_Outcome::Stale
	);

	assert_eq!(Watched.Delivered(), 2);

	Watched.Notify(Event_Of("/repo/c.ts", Kind::Remove), Base);

	assert_eq!(Watched.Flush(Base), 1);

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

	let mut Watched = Adapter::New(Options_Of(), move |Each:Event| {
		Sink.borrow_mut().push(Each);
	});

	let Base = Instant::now();

	Watched.Notify(Event_Of("/repo/a.ts", Kind::Modify), Base);

	assert_eq!(Watched.Dispose(), Dispose_Outcome::Disposed { Discarded:1 });

	assert_eq!(Watched.Dispose(), Dispose_Outcome::Already_Closed);

	assert_eq!(
		Watched.Notify(Event_Of("/repo/b.ts", Kind::Create), Base),

		Submit_Outcome::Closed
	);

	assert_eq!(
		Watched.Drain(0, Base + Duration::from_millis(200)),

		Tick_Outcome::Closed
	);

	assert_eq!(Watched.Flush(Base), 0);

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

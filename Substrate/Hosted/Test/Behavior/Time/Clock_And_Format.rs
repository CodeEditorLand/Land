//! # Hosted::Test::Behavior::Time::Clock_And_Format: manual and system clocks, UTC and offset formatting, and cancellable sleep behave canonically

#[test]
fn Fn() {
	let Manual = Manual_Clock::New(1_700_000_000_000);

	let Clock: &dyn Clock = &Manual;

	assert_eq!(Clock.Wall_Millis(), 1_700_000_000_000);

	assert_eq!(Clock.Wall_Seconds(), 1_700_000_000);

	assert_eq!(Clock.Wall_Nanos(), 1_700_000_000_000_000_000);

	assert_eq!(Clock.Uptime(), Duration::ZERO);

	Manual.Advance(Duration::from_millis(250));

	assert_eq!(Clock.Wall_Millis(), 1_700_000_000_250);

	assert_eq!(Clock.Uptime(), Duration::from_millis(250));

	assert_eq!(Clock.Uptime_Millis(), 250);

	// A backward wall-clock jump must not shorten a monotonic deadline.
	Manual.Set_Wall_Millis(1_000);

	assert_eq!(Clock.Wall_Millis(), 1_000);

	assert_eq!(Clock.Uptime(), Duration::from_millis(250));

	let Deadline = Duration::from_millis(500);

	assert_eq!(Clock.Remaining(Deadline), Duration::from_millis(250));

	assert!(!Clock.Expired(Deadline));

	Manual.Advance_Millis(250);

	assert_eq!(Clock.Remaining(Deadline), Duration::ZERO);

	assert!(Clock.Expired(Deadline));

	// The system clock is real, monotonic on uptime and has an epoch wall
	// reading.
	let System = System_Clock::New();

	let Before = System.Uptime();

	std::thread::sleep(Duration::from_millis(2));

	assert!(System.Wall_Millis() > 0);

	assert!(System.Uptime() >= Before);

	// The monotonic instant owner never moves backwards.
	let First = System_Clock::Instant_Now();

	let Second = System_Clock::Instant_Now();

	assert!(Second >= First);

	// Canonical UTC and fixed-offset local formatting.
	assert_eq!(Format::UTC_Millis(0), "1970-01-01T00:00:00.000Z");

	assert_eq!(
		Format::UTC_Millis(1_700_000_000_000),
		"2023-11-14T22:13:20.000Z"
	);

	assert_eq!(
		Format::Local_Millis(1_700_000_000_000, 120),
		"2023-11-15T00:13:20.000+02:00"
	);

	assert_eq!(
		Format::Local_Millis(1_700_000_000_000, -300),
		"2023-11-14T17:13:20.000-05:00"
	);

	assert_eq!(Format::Local_Millis(0, 0), "1970-01-01T00:00:00.000+00:00");

	assert_eq!(Format::Local_Millis(0, -60), "1969-12-31T23:00:00.000-01:00");

	assert_eq!(
		Format::UTC_Millis(1_709_164_800_000),
		"2024-02-29T00:00:00.000Z"
	);

	assert_eq!(Format::Offset_Text(330), "+05:30");

	assert_eq!(Format::Offset_Text(-300), "-05:00");
}

#[tokio::test]
async fn Sleep_Resolves_Elapsed_Or_Cancelled() {
	let Open = Cancellation::New();

	assert_eq!(
		Sleep(Duration::from_millis(5), &Open).await,
		Sleep_Outcome::Elapsed
	);

	let Already = Cancellation::New();

	Already.Cancel();

	assert!(Already.Is_Cancelled());

	assert_eq!(
		Sleep(Duration::from_secs(60), &Already).await,
		Sleep_Outcome::Cancelled
	);

	let During = Cancellation::New();

	let Signal = During.clone();

	let Cancel_Task = tokio::spawn(async move {
		tokio::time::sleep(Duration::from_millis(10)).await;

		Signal.Cancel();
	});

	let Outcome = tokio::time::timeout(
		Duration::from_secs(2),
		Sleep(Duration::from_secs(60), &During),
	)
	.await
	.expect("cancellation interrupted the sleep");

	assert_eq!(Outcome, Sleep_Outcome::Cancelled);

	Cancel_Task.await.expect("cancel task completed");

	// Child cancellation is independent in both directions.
	let Parent = Cancellation::New();

	let Child = Parent.Child();

	Child.Cancel();

	assert!(Child.Is_Cancelled());

	assert!(!Parent.Is_Cancelled());

	let Second_Child = Parent.Child();

	Parent.Cancel();

	assert!(Second_Child.Is_Cancelled());
}

use std::time::Duration;

use Hosted::Time::{
	Scope::Scope as Cancellation,
	Clock::Clock,
	Format,
	Manual_Clock::Manual_Clock,
	Sleep::Fn as Sleep,
	Sleep::Outcome as Sleep_Outcome,
	System_Clock::System_Clock,
};

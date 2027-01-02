//! # Hosted::Test::Behavior::Time::Scope_Tree: `Cancel_Propagates_To_Descendants_With_Reason`: cancelling a parent cancels every descendant with the same typed reason; the first reason wins
//!
//! ## Contract
//!
//! - `Cancel_Propagates_To_Descendants_With_Reason`: cancelling a parent
//!   cancels every descendant with the same typed reason; cancelling a child
//!   leaves parent, siblings and other trees untouched; a child born after
//!   cancellation is born cancelled with the parent's reason; the first reason
//!   wins.
//! - `Deadline_Uses_Injected_Clock_And_Expires_The_Subtree`: a monotonic
//!   deadline is measured on the injected `Manual_Clock` uptime (a backward
//!   wall jump changes nothing), is inherited by children created later, and
//!   expiry is observed through `Check`/`Is_Cancelled`/`Reason` by cancelling
//!   the owning node with `Deadline` and propagating to the whole subtree.
//! - `Cleanup_Guards_Run_Lifo_Exactly_Once`: cleanup guards run once in LIFO
//!   order on cancellation, `Disarm` drops one without running, `Run` runs one
//!   now, dropping an armed guard runs it now, and a guard registered on an
//!   already-cancelled scope runs immediately.
//! - `Wait_Returns_Typed_Reason_And_No_Late_Reply`: `Wait` resolves with the
//!   typed reason; a cleanup closes the reply channel on cancellation so no
//!   late reply can be delivered afterwards.
//! - `Snapshot_Reports_Tree_State`: observation snapshot reports cancellation,
//!   reason, live children, cleanup count and depth.
//!
//! ## Limits
//!
//! - Static-only during the build hold: these tests are authored, not run.
//! - Deadlines use `Manual_Clock` synchronously; `Wait` uses the Tokio timer
//!   for remaining real duration, so deadline tests drive expiry through
//!   `Check`/`Is_Cancelled` after `Advance`.

#[test]
fn Cancel_Propagates_To_Descendants_With_Reason() {
	let Root = Scope::New();

	let Child = Root.Child();

	let Grandchild = Child.Child();

	let Sibling = Root.Child();

	let Other = Scope::New();

	let OtherChild = Other.Child();

	assert!(!Root.Is_Cancelled());

	assert_eq!(Root.Depth(), 0);

	assert_eq!(Child.Depth(), 1);

	assert_eq!(Grandchild.Depth(), 2);

	assert_eq!(Root.Children_Count(), 2);

	// Cancelling a child never touches its parent, sibling or another tree.
	assert!(Child.Cancel_With(Cancel_Reason::Superseded));

	assert_eq!(Child.Reason(), Some(Cancel_Reason::Superseded));

	assert_eq!(Grandchild.Reason(), Some(Cancel_Reason::Superseded));

	assert!(!Root.Is_Cancelled());

	assert!(!Sibling.Is_Cancelled());

	assert!(!Other.Is_Cancelled());

	assert!(!OtherChild.Is_Cancelled());

	// A second cancellation is a no-op and cannot refine the reason.
	assert!(!Child.Cancel_With(Cancel_Reason::External));

	assert_eq!(Child.Reason(), Some(Cancel_Reason::Superseded));

	// Parent cancellation reaches every descendant with its reason; a node
	// already cancelled keeps its first reason.
	assert!(Root.Cancel_With(Cancel_Reason::Shutdown));

	assert_eq!(Root.Reason(), Some(Cancel_Reason::Shutdown));

	assert_eq!(Sibling.Reason(), Some(Cancel_Reason::Shutdown));

	assert_eq!(Child.Reason(), Some(Cancel_Reason::Superseded));

	assert_eq!(Grandchild.Reason(), Some(Cancel_Reason::Superseded));

	assert!(!Other.Is_Cancelled());

	assert!(!OtherChild.Is_Cancelled());

	// A child born after cancellation is born cancelled with the parent's
	// reason.
	let Late = Root.Child();

	assert_eq!(Late.Reason(), Some(Cancel_Reason::Shutdown));

	assert_eq!(Late.Depth(), 1);
}

#[test]
fn Deadline_Uses_Injected_Clock_And_Expires_The_Subtree() {
	let Manual = Arc::new(Manual_Clock::New(1_000));

	let Root = Scope::With_Clock(Manual.clone())
		.With_Deadline(Duration::from_millis(100));

	let Child = Root.Child();

	let Grandchild = Child.Child();

	let Sibling = Root.Child();

	assert_eq!(Root.Remaining(), Some(Duration::from_millis(100)));

	assert_eq!(Child.Remaining(), Some(Duration::from_millis(100)));

	Manual.Advance(Duration::from_millis(40));

	assert_eq!(Grandchild.Remaining(), Some(Duration::from_millis(60)));

	assert!(!Child.Is_Cancelled());

	// A backward wall-clock jump must not move the monotonic deadline.
	Manual.Set_Wall_Millis(1);

	assert_eq!(Child.Remaining(), Some(Duration::from_millis(60)));

	assert!(!Root.Is_Cancelled());

	Manual.Advance(Duration::from_millis(60));

	// Checking a descendant expires the owning node and propagates.
	assert_eq!(Grandchild.Check(), Some(Cancel_Reason::Deadline));

	assert_eq!(Root.Reason(), Some(Cancel_Reason::Deadline));

	assert_eq!(Child.Reason(), Some(Cancel_Reason::Deadline));

	assert_eq!(Sibling.Reason(), Some(Cancel_Reason::Deadline));

	assert_eq!(Grandchild.Remaining(), Some(Duration::ZERO));
}

#[test]
fn Tightest_Deadline_Wins_And_Is_Inherited_After_Child_Creation() {
	let Manual = Arc::new(Manual_Clock::New(0));

	let Root = Scope::With_Clock(Manual.clone());

	let Child = Root.Child();

	let Grandchild = Child.Child();

	let Sibling = Root.Child();

	// A deadline set after the children exist is still inherited.
	Root.Set_Deadline(Duration::from_millis(50));

	assert_eq!(Child.Remaining(), Some(Duration::from_millis(50)));

	// The child's tighter deadline owns expiry for the child subtree only.
	Child.Set_Deadline(Duration::from_millis(10));

	assert_eq!(Child.Remaining(), Some(Duration::from_millis(10)));

	assert_eq!(Grandchild.Remaining(), Some(Duration::from_millis(10)));

	assert_eq!(Sibling.Remaining(), Some(Duration::from_millis(50)));

	Manual.Advance(Duration::from_millis(10));

	assert_eq!(Grandchild.Check(), Some(Cancel_Reason::Deadline));

	assert_eq!(Child.Reason(), Some(Cancel_Reason::Deadline));

	assert!(!Root.Is_Cancelled());

	assert!(!Sibling.Is_Cancelled());

	Manual.Advance(Duration::from_millis(40));

	assert_eq!(Sibling.Check(), Some(Cancel_Reason::Deadline));

	assert_eq!(Root.Reason(), Some(Cancel_Reason::Deadline));
}

#[test]
fn Cleanup_Guards_Run_Lifo_Exactly_Once() {
	let Events: Arc<Mutex<Vec<&'static str>>> =
		Arc::new(Mutex::new(Vec::new()));

	let Scope = Scope::New();

	let First = {
		let Events = Arc::clone(&Events);

		Scope.Defer(move || Events.lock().unwrap().push("first"))
	};

	let Second = {
		let Events = Arc::clone(&Events);

		Scope.Defer(move || Events.lock().unwrap().push("second"))
	};

	let Disarmed = {
		let Events = Arc::clone(&Events);

		Scope.Defer(move || Events.lock().unwrap().push("disarmed"))
	};

	assert_eq!(Scope.Cleanup_Count(), 3);

	assert!(Disarmed.Disarm());

	assert_eq!(Scope.Cleanup_Count(), 2);

	assert!(Scope.Cancel());

	assert!(!Scope.Cancel());

	assert_eq!(&*Events.lock().unwrap(), &["second", "first"]);

	// Dropping guards after cancellation must not run cleanups again.
	drop(First);

	drop(Second);

	assert_eq!(&*Events.lock().unwrap(), &["second", "first"]);

	assert_eq!(Scope.Cleanup_Count(), 0);
}

#[test]
fn Cleanup_Guard_Runs_Now_And_After_Cancel_Defer_Runs_Immediately() {
	let Ran = Arc::new(AtomicUsize::new(0));

	let Scope = Scope::New();

	let Count = Arc::clone(&Ran);

	let Guard = Scope.Defer(move || {
		Count.fetch_add(1, Ordering::SeqCst);
	});

	assert!(Guard.Is_Armed());

	assert!(Guard.Run());

	assert_eq!(Ran.load(Ordering::SeqCst), 1);

	assert_eq!(Scope.Cleanup_Count(), 0);

	// Dropping an armed guard runs the cleanup immediately.
	let Count = Arc::clone(&Ran);

	{
		let _Guard = Scope.Defer(move || {
			Count.fetch_add(1, Ordering::SeqCst);
		});
	}

	assert_eq!(Ran.load(Ordering::SeqCst), 2);

	// Defer after cancellation runs immediately and returns a disarmed guard.
	Scope.Cancel();

	let Count = Arc::clone(&Ran);

	let Late = Scope.Defer(move || {
		Count.fetch_add(1, Ordering::SeqCst);
	});

	assert!(!Late.Is_Armed());

	assert_eq!(Ran.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn Wait_Returns_Typed_Reason_And_No_Late_Reply() {
	let Root = Scope::New();

	let Child = Root.Child();

	let Waiter = Child.clone();

	let Waiting = tokio::spawn(async move { Waiter.Wait().await });

	// The owner's cleanup closes the reply channel on cancellation.
	let (Reply, Reply_Receiver) = tokio::sync::oneshot::channel::<u32>();

	let Reply_Slot = Arc::new(Mutex::new(Some(Reply)));

	let Cleanup_Slot = Arc::clone(&Reply_Slot);

	let _Guard = Root.Defer(move || {
		let _ = Cleanup_Slot.lock().unwrap().take();
	});

	Root.Cancel_With(Cancel_Reason::Superseded);

	assert_eq!(Waiting.await.unwrap(), Cancel_Reason::Superseded);

	assert!(Child.Is_Cancelled());

	// The cleanup dropped the reply sender, so no late reply can be delivered.
	assert!(Reply_Slot.lock().unwrap().is_none());

	assert!(Reply_Receiver.await.is_err());
}

#[tokio::test]
async fn Cancelled_Wakes_On_Cancel_With() {
	let Scope = Scope::New();

	let Child = Scope.Child();

	let Signal = Child.clone();

	let Cancel_Task = tokio::spawn(async move {
		tokio::time::sleep(Duration::from_millis(10)).await;

		Signal.Cancel_With(Cancel_Reason::External);
	});

	let Reason = tokio::time::timeout(Duration::from_secs(2), Child.Wait())
		.await
		.expect("cancellation interrupted the wait");

	assert_eq!(Reason, Cancel_Reason::External);

	Cancel_Task.await.expect("cancel task completed");

	assert_eq!(Scope.Reason(), None);
}

#[test]
fn Snapshot_Reports_Tree_State() {
	let Scope = Scope::New();

	let _Child = Scope.Child();

	let _Guard = Scope.Defer(|| {});

	let Before = Scope.Snapshot();

	assert!(!Before.Cancelled);

	assert_eq!(Before.Reason, None);

	assert_eq!(Before.Children, 1);

	assert_eq!(Before.Cleanups, 1);

	assert_eq!(Before.Depth, 0);

	Scope.Dispose();

	let After = Scope.Snapshot();

	assert!(After.Cancelled);

	assert_eq!(After.Reason, Some(Cancel_Reason::Disposed));

	assert_eq!(After.Children, 1);

	assert_eq!(After.Cleanups, 0);
}

use std::{
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicUsize, Ordering},
	},
	time::Duration,
};

use Hosted::Time::{Scope::Reason as Cancel_Reason, Manual_Clock::Manual_Clock, Scope::Scope};

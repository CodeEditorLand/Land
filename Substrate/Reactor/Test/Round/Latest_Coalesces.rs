//! # Reactor::Test::Round::Latest_Coalesces: newest-value delivery
//!
//! ## Contract
//!
//! - `Latest::new(initial)` MUST hold `initial` and `borrow` MUST read it.
//! - `publish` MUST succeed with no receivers and MUST coalesce intermediate
//!   values for a slow receiver.
//! - `subscribe` MUST return a watch receiver that observes the newest value.
//! - `Latest<T>` MUST be cloneable so producer and reader share one cell.
//!
//! ## Limits
//!
//! - Only the newest value is observable; intermediate publishes are lost by
//!   design.

use Reactor::Latest;

#[tokio::test]
async fn Coalesces_Intermediate_Values() {

	let latest = Latest::new(0u32);

	let mut receiver = latest.subscribe();

	let producer = latest.clone();

	assert_eq!(*latest.borrow(), 0);

	assert_eq!(*receiver.borrow(), 0);

	// Publishing with no receivers is not an error, and a late subscriber sees
	// the current value.
	let lone = Latest::new(5u32);

	lone.publish(6);

	assert_eq!(*lone.borrow(), 6);

	let mut late = lone.subscribe();

	assert_eq!(*late.borrow(), 6);

	// Three publishes coalesce into the newest value for a slow receiver.
	producer.publish(1);

	producer.publish(2);

	producer.publish(3);

	receiver.changed().await.unwrap();

	assert_eq!(*receiver.borrow(), 3);

	assert!(!receiver.has_changed().unwrap());

	// A second subscriber also sees only the newest value.
	let mut second = latest.subscribe();

	assert_eq!(*second.borrow(), 3);

	latest.publish(4);

	second.changed().await.unwrap();

	assert_eq!(*second.borrow(), 4);

	receiver.changed().await.unwrap();

	assert_eq!(*receiver.borrow(), 4);

	assert_eq!(*producer.borrow(), 4);

	// Clone shares the same cell.
	let clone = latest.clone();

	clone.publish(5);

	assert_eq!(*latest.borrow(), 5);

	assert!(format!("{:?}", latest).contains("Latest"));
}

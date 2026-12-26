//! # Reactor::Test::Round::Port_Bounds_And_Closure: bounded sends and closing
//!
//! ## Contract
//!
//! - `bounded(capacity)` MUST yield a port whose `max_capacity()` is the bound
//!   (raised to one for zero) and a matching receiver.
//! - `try_send` MUST refuse a full buffer with `Full(value)` and `send` MUST
//!   wait for capacity.
//! - `close` MUST make this port and its clones refuse further sends with
//!   `Closed(value)` while queued values still drain.
//!
//! ## Limits
//!
//! - Uses the current-thread Tokio test runtime; no real-time timing.

use Reactor::{Port, bounded};

use tokio::sync::mpsc::error::{SendError, TrySendError};

#[tokio::test]
async fn Bounded_Try_Send_Full_And_Async_Send() {

	let (port, mut receiver) = bounded::<u32>(2);

	assert_eq!(port.max_capacity(), 2);

	assert_eq!(port.capacity(), 2);

	assert!(!port.is_closed());

	assert!(format!("{:?}", port).contains("Port"));

	assert!(port.try_send(1).is_ok());

	assert_eq!(port.capacity(), 1);

	let clone = port.clone();

	assert!(clone.try_send(2).is_ok());

	assert_eq!(port.capacity(), 0);

	assert!(matches!(port.try_send(3), Err(TrySendError::Full(3))));

	// Async send waits for capacity, then enqueues in FIFO order.
	let sender = tokio::spawn(async move {
		port.send(3).await.unwrap();

		port.send(4).await.unwrap();

		port
	});

	assert_eq!(receiver.recv().await, Some(1));

	assert_eq!(receiver.recv().await, Some(2));

	assert_eq!(receiver.recv().await, Some(3));

	assert_eq!(receiver.recv().await, Some(4));

	let port:Port<u32> = sender.await.unwrap();

	drop(receiver);

	assert!(port.is_closed());

	assert!(matches!(port.try_send(5), Err(TrySendError::Closed(5))));

	assert!(matches!(port.send(6).await, Err(SendError(6))));
}

#[tokio::test]
async fn Close_Refuses_Further_Sends_From_All_Clones() {

	let (port, mut receiver) = bounded::<&str>(4);

	let clone = port.clone();

	assert!(port.try_send("queued").is_ok());

	port.close();

	assert!(port.is_closed());

	assert!(clone.is_closed());

	assert!(matches!(
		clone.try_send("late"),

		Err(TrySendError::Closed("late"))
	));

	assert!(matches!(clone.send("later").await, Err(SendError("later"))));

	// Queued values still drain, and the receiver ends once all ports drop.
	assert_eq!(receiver.recv().await, Some("queued"));

	drop(port);

	drop(clone);

	assert_eq!(receiver.recv().await, None);
}

#[tokio::test]
async fn Zero_Capacity_Is_Raised_To_One() {

	let (port, mut receiver) = bounded::<u8>(0);

	assert_eq!(port.max_capacity(), 1);

	assert!(port.try_send(7).is_ok());

	assert!(matches!(port.try_send(8), Err(TrySendError::Full(8))));

	assert_eq!(receiver.recv().await, Some(7));
}

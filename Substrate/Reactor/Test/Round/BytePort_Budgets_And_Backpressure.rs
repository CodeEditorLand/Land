//! # Reactor::Test::Round::BytePort_Budgets_And_Backpressure: byte-budgeted ports
//!
//! ## Contract
//!
//! - `byte_bounded` MUST enforce both the item-count bound and the shared byte
//!   budget; `try_send` and `send` MUST return the refused value in the error.
//! - Receiving MUST release exactly the value's cost; a cancelled `send` MUST
//!   return any reservation it acquired.
//! - Closing the port, closing the receiver and dropping the receiver MUST all
//!   refuse further sends with `Closed` and wake blocked senders.
//! - Absurd capacities MUST be clamped instead of panicking.
//!
//! ## Limits
//!
//! - Uses the current-thread Tokio test runtime with short real timeouts to
//!   cancel pending sends; assertions rely on deterministic permit accounting
//!   rather than scheduling delays.

use std::time::Duration;

use ::Reactor::{
	BytePort,
	BytePortReceiver,
	ByteSendError,
	ByteTrySendError,
	byte_bounded,
};

#[tokio::test]
async fn Byte_Port_Enforces_Count_And_Byte_Budget() {
	let (port, mut receiver):(BytePort<Vec<u8>>, BytePortReceiver<Vec<u8>>) =
		byte_bounded(4, 8, |value:&Vec<u8>| value.len());

	assert_eq!(port.max_capacity(), 4);

	assert_eq!(port.max_bytes(), 8);

	assert_eq!(port.remaining_bytes(), 8);

	assert_eq!(port.capacity(), 4);

	assert_eq!(port.cost_of(&vec![1, 2]), 2);

	assert!(!port.is_closed());

	assert!(format!("{port:?}").contains("BytePort"));

	assert!(format!("{receiver:?}").contains("BytePortReceiver"));

	assert!(port.try_send(vec![1, 2, 3]).is_ok());

	assert_eq!(port.remaining_bytes(), 5);

	assert_eq!(port.capacity(), 3);

	assert!(port.try_send(vec![4, 5, 6]).is_ok());

	assert_eq!(port.remaining_bytes(), 2);

	// Three bytes exceed the remaining budget: refused with the value back.
	match port.try_send(vec![7, 8, 9]) {
		Err(ByteTrySendError::Full(value)) => {
			assert_eq!(value, vec![7, 8, 9]);

			assert!(value.len() == 3);
		},

		other => panic!("expected Full, got {other:?}"),
	}

	assert_eq!(port.remaining_bytes(), 2);

	assert_eq!(port.capacity(), 2);

	// A zero-cost value still fits while the budget is not exhausted.
	let (zero_port, mut zero_receiver):(
		BytePort<Vec<u8>>,
		BytePortReceiver<Vec<u8>>,
	) = byte_bounded(1, 4, |value:&Vec<u8>| value.len());

	assert!(zero_port.try_send(Vec::new()).is_ok());

	assert_eq!(zero_port.remaining_bytes(), 4);

	assert!(matches!(
		zero_port.try_send(Vec::new()),

		Err(ByteTrySendError::Full(value)) if value.is_empty()
	));

	assert_eq!(zero_receiver.recv().await, Some(Vec::new()));

	// Receiving releases exactly the queued value's cost.
	assert_eq!(receiver.recv().await, Some(vec![1, 2, 3]));

	assert_eq!(port.remaining_bytes(), 5);

	assert_eq!(port.capacity(), 3);

	assert_eq!(receiver.try_recv().unwrap(), vec![4, 5, 6]);

	assert_eq!(port.remaining_bytes(), 8);

	assert!(receiver.try_recv().is_err());
}

#[tokio::test]
async fn Zero_Byte_Budget_Only_Admits_Zero_Cost_Values() {
	let (port, mut receiver):(BytePort<Vec<u8>>, BytePortReceiver<Vec<u8>>) =
		byte_bounded(2, 0, |value:&Vec<u8>| value.len());

	assert_eq!(port.max_bytes(), 0);

	assert_eq!(port.remaining_bytes(), 0);

	assert!(matches!(
		port.try_send(vec![1]),

		Err(ByteTrySendError::TooLarge(value)) if value == vec![1]
	));

	assert!(matches!(
		port.send(vec![1]).await,

		Err(ByteSendError::TooLarge(value)) if value == vec![1]
	));

	assert!(port.try_send(Vec::new()).is_ok());

	assert_eq!(receiver.recv().await, Some(Vec::new()));

	port.close();

	drop(receiver);

	assert!(port.is_closed());
}

#[tokio::test]
async fn Async_Send_Waits_For_Bytes_Then_Delivers() {
	let (port, mut receiver):(BytePort<Vec<u8>>, BytePortReceiver<Vec<u8>>) =
		byte_bounded(4, 4, |value:&Vec<u8>| value.len());

	assert!(port.try_send(vec![1, 2, 3, 4]).is_ok());

	assert_eq!(port.remaining_bytes(), 0);

	let sender = {
		let port = port.clone();

		tokio::spawn(async move { port.send(vec![5, 6]).await })
	};

	tokio::task::yield_now().await;

	assert!(!sender.is_finished());

	assert_eq!(port.remaining_bytes(), 0);

	assert_eq!(receiver.recv().await, Some(vec![1, 2, 3, 4]));

	let result = tokio::time::timeout(Duration::from_secs(5), sender)
		.await
		.expect("sender completes after bytes are released")
		.unwrap();

	assert!(result.is_ok());

	assert_eq!(receiver.recv().await, Some(vec![5, 6]));

	assert_eq!(port.remaining_bytes(), 4);

	assert_eq!(port.capacity(), 4);
}

#[tokio::test]
async fn Cancelled_Send_Returns_Its_Reservation_And_Does_Not_Enqueue() {
	let (port, mut receiver):(BytePort<u32>, BytePortReceiver<u32>) =
		byte_bounded(1, 4, |_value:&u32| 2);

	// Fill the only item slot; two bytes remain for one more value.
	assert!(port.try_send(1).is_ok());

	assert_eq!(port.remaining_bytes(), 2);

	// `send(2)` reserves the remaining two bytes and then waits for the item
	// slot; dropping the future must return those bytes.
	let timed =
		tokio::time::timeout(Duration::from_millis(20), port.send(2)).await;

	assert!(timed.is_err());

	assert_eq!(port.remaining_bytes(), 2);

	assert_eq!(port.capacity(), 0);

	assert_eq!(receiver.recv().await, Some(1));

	assert_eq!(port.remaining_bytes(), 4);

	// Nothing was enqueued by the cancelled send.
	assert!(receiver.try_recv().is_err());

	assert!(port.try_send(3).is_ok());

	assert_eq!(receiver.recv().await, Some(3));

	assert_eq!(port.remaining_bytes(), 4);
}

#[tokio::test]
async fn Oversized_Items_And_Closure_Are_Rejected_With_Value() {
	let (port, mut receiver):(BytePort<Vec<u8>>, BytePortReceiver<Vec<u8>>) =
		byte_bounded(4, 3, |value:&Vec<u8>| value.len());

	match port.try_send(vec![1, 2, 3, 4]) {
		Err(ByteTrySendError::TooLarge(value)) => {
			assert_eq!(value, vec![1, 2, 3, 4]);

			assert!(ByteTrySendError::TooLarge(value).is_too_large());
		},

		other => panic!("expected TooLarge, got {other:?}"),
	}

	match port.send(vec![1, 2, 3, 4]).await {
		Err(ByteSendError::TooLarge(value)) => {
			assert_eq!(value, vec![1, 2, 3, 4]);

			assert!(ByteSendError::TooLarge(value).is_too_large());
		},

		other => panic!("expected TooLarge, got {other:?}"),
	}

	assert_eq!(port.remaining_bytes(), 3);

	assert!(port.try_send(vec![1, 2]).is_ok());

	let clone = port.clone();

	assert_eq!(clone.remaining_bytes(), 1);

	port.close();

	assert!(port.is_closed());

	assert!(clone.is_closed());

	match clone.try_send(vec![9]) {
		Err(ByteTrySendError::Closed(value)) => {
			assert_eq!(value, vec![9]);

			assert!(ByteTrySendError::Closed(value).is_closed());
		},

		other => panic!("expected Closed, got {other:?}"),
	}

	match clone.send(vec![9]).await {
		Err(ByteSendError::Closed(value)) => {
			assert_eq!(value, vec![9]);

			assert!(ByteSendError::Closed(value).is_closed());
		},

		other => panic!("expected Closed, got {other:?}"),
	}

	// Queued values still drain and the receiver ends after every clone drops.
	assert_eq!(receiver.recv().await, Some(vec![1, 2]));

	assert_eq!(port.remaining_bytes(), 3);

	drop(port);

	drop(clone);

	assert_eq!(receiver.recv().await, None);
}

#[tokio::test]
async fn Dropping_Receiver_Wakes_A_Blocked_Sender_With_Closed() {
	let (port, receiver):(BytePort<u32>, BytePortReceiver<u32>) =
		byte_bounded(1, 2, |_value:&u32| 2);

	assert!(port.try_send(1).is_ok());

	assert_eq!(port.remaining_bytes(), 0);

	let waiting = {
		let port = port.clone();

		tokio::spawn(async move { port.send(2).await })
	};

	tokio::task::yield_now().await;

	assert!(!waiting.is_finished());

	drop(receiver);

	let result = tokio::time::timeout(Duration::from_secs(5), waiting)
		.await
		.expect("blocked sender wakes when the receiver drops")
		.unwrap();

	match result {
		Err(ByteSendError::Closed(value)) => assert_eq!(value, 2),

		other => panic!("expected Closed, got {other:?}"),
	}

	assert!(port.is_closed());

	assert!(matches!(port.try_send(3), Err(ByteTrySendError::Closed(3))));
}

#[tokio::test]
async fn Receiver_Close_Refuses_Sends_And_Drains_Queued_Values() {
	let (port, mut receiver):(BytePort<u32>, BytePortReceiver<u32>) =
		byte_bounded(2, 4, |_value:&u32| 1);

	assert!(port.try_send(7).is_ok());

	assert_eq!(receiver.len(), 1);

	assert!(!receiver.is_empty());

	assert!(!receiver.is_closed());

	assert_eq!(receiver.max_capacity(), 2);

	receiver.close();

	assert!(receiver.is_closed());

	assert!(port.is_closed());

	assert!(matches!(port.try_send(8), Err(ByteTrySendError::Closed(8))));

	assert_eq!(receiver.recv().await, Some(7));

	assert_eq!(receiver.recv().await, None);

	assert!(receiver.is_empty());
}

#[tokio::test]
async fn Absurd_Port_Capacities_Are_Clamped_Not_A_Panic() {
	let expected_capacity = tokio::sync::Semaphore::MAX_PERMITS;

	let expected_bytes = expected_capacity.min(u32::MAX as usize);

	let (port, _receiver) = ::Reactor::bounded::<u8>(usize::MAX);

	assert_eq!(port.max_capacity(), expected_capacity);

	let (byte_port, _byte_receiver):(BytePort<u8>, BytePortReceiver<u8>) =
		byte_bounded(usize::MAX, usize::MAX, |_value:&u8| 1);

	assert_eq!(byte_port.max_capacity(), expected_capacity);

	assert_eq!(byte_port.max_bytes(), expected_bytes);
}

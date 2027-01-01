//! # Reactor::Test::Round::Ring_Bounds_And_Order: bounded FIFO and retry-front behavior
//!
//! ## Contract
//!
//! - `Ring::new(capacity)` MUST keep values oldest-first and report the fixed
//!   capacity.
//! - `push` MUST evict the oldest value when full and count it in `dropped`.
//! - `push_front` MUST prepend and evict the newest value when full.
//! - A zero-capacity ring MUST retain nothing and count every push as dropped.
//! - `clear` MUST empty the ring and leave the cumulative `dropped` count.
//!
//! ## Limits
//!
//! - Fixed capacities only; no async behavior is covered.

#[test]
fn Fn() {

	let mut ring = Ring::new(3);

	assert_eq!(ring.capacity(), 3);

	assert_eq!(ring.len(), 0);

	assert!(ring.is_empty());

	assert_eq!(ring.dropped(), 0);

	assert!(ring.iter().next().is_none());

	assert_eq!(ring.push(1), None);

	assert_eq!(ring.push(2), None);

	assert_eq!(ring.push(3), None);

	assert_eq!(ring.iter().copied().collect::<Vec<_>>(), vec![1, 2, 3]);

	assert_eq!(ring.len(), 3);

	assert!(!ring.is_empty());

	assert_eq!(ring.dropped(), 0);

	// Full: push evicts and returns the oldest value.
	assert_eq!(ring.push(4), Some(1));

	assert_eq!(ring.iter().copied().collect::<Vec<_>>(), vec![2, 3, 4]);

	assert_eq!(ring.len(), 3);

	assert_eq!(ring.dropped(), 1);

	// Full: push_front evicts and returns the newest value, then prepends.
	assert_eq!(ring.push_front(0), Some(4));

	assert_eq!(ring.iter().copied().collect::<Vec<_>>(), vec![0, 2, 3]);

	assert_eq!(ring.dropped(), 2);

	assert_eq!(ring.pop_front(), Some(0));

	assert_eq!(ring.iter().copied().collect::<Vec<_>>(), vec![2, 3]);

	// Room again: push_front prepends without evicting.
	assert_eq!(ring.push_front(9), None);

	assert_eq!(ring.iter().copied().collect::<Vec<_>>(), vec![9, 2, 3]);

	assert_eq!(ring.len(), 3);

	assert_eq!(ring.dropped(), 2);

	assert_eq!(ring.pop_front(), Some(9));

	assert_eq!(ring.pop_front(), Some(2));

	assert_eq!(ring.pop_front(), Some(3));

	assert_eq!(ring.pop_front(), None);

	assert!(ring.is_empty());

	// clear empties retained values and keeps the cumulative dropped count.
	assert_eq!(ring.push(10), None);

	assert_eq!(ring.push(11), None);

	ring.clear();

	assert_eq!(ring.len(), 0);

	assert!(ring.is_empty());

	assert_eq!(ring.dropped(), 2);

	assert_eq!(ring.iter().count(), 0);

	// Clone and Debug are available for T: Clone + Debug.
	let mut copy = ring.clone();

	assert_eq!(copy.push(5), None);

	assert_eq!(copy.iter().copied().collect::<Vec<_>>(), vec![5]);

	assert!(format!("{:?}", copy).contains("Ring"));
}

#[test]
fn Zero_Capacity_Retains_Nothing() {

	let mut ring = Ring::<u32>::new(0);

	assert_eq!(ring.capacity(), 0);

	assert_eq!(ring.len(), 0);

	assert!(ring.is_empty());

	assert_eq!(ring.push(5), Some(5));

	assert_eq!(ring.dropped(), 1);

	assert_eq!(ring.push_front(6), Some(6));

	assert_eq!(ring.dropped(), 2);

	assert_eq!(ring.len(), 0);

	assert!(ring.is_empty());

	assert_eq!(ring.pop_front(), None);

	assert_eq!(ring.iter().next(), None);

	ring.clear();

	assert_eq!(ring.len(), 0);

	assert_eq!(ring.dropped(), 2);
}

use Reactor::Ring;

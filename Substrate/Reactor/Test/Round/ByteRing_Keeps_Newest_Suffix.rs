//! # Reactor::Test::Round::ByteRing_Keeps_Newest_Suffix: wrap, suffix and byte drops
//!
//! ## Contract
//!
//! - `ByteRing::new(capacity)` MUST retain the newest `capacity` bytes.
//! - `push_slice` MUST drop bytes from the front on overflow and count each
//!   dropped byte in `dropped_bytes`.
//! - Input larger than capacity MUST leave the exact suffix of length
//!   `capacity` and count every earlier byte as dropped.
//! - `clear` MUST empty retained bytes and keep the cumulative count.
//!
//! ## Limits
//!
//! - Byte-at-a-time and whole-slice inputs only.

#[test]
fn Fn() {

	let mut ring = ByteRing::new(5);

	assert_eq!(ring.capacity(), 5);

	assert_eq!(ring.len(), 0);

	assert!(ring.is_empty());

	assert_eq!(ring.dropped_bytes(), 0);

	assert!(ring.to_vec().is_empty());

	ring.push_slice(b"abc");

	assert_eq!(ring.to_vec(), b"abc".to_vec());

	assert_eq!(ring.len(), 3);

	assert!(!ring.is_empty());

	assert_eq!(ring.dropped_bytes(), 0);

	// Wrap: appending four bytes to three retained drops "ab" from the front.
	ring.push_slice(b"defg");

	assert_eq!(ring.to_vec(), b"cdefg".to_vec());

	assert_eq!(ring.len(), 5);

	assert_eq!(ring.dropped_bytes(), 2);

	ring.clear();

	assert_eq!(ring.len(), 0);

	assert!(ring.is_empty());

	assert!(ring.to_vec().is_empty());

	assert_eq!(ring.dropped_bytes(), 2);

	// Input larger than capacity retains the exact suffix and counts the rest.
	let mut large = ByteRing::new(4);

	large.push_slice(b"0123456789");

	assert_eq!(large.to_vec(), b"6789".to_vec());

	assert_eq!(large.len(), 4);

	assert_eq!(large.dropped_bytes(), 6);

	// Input equal to capacity drops nothing.
	let mut exact = ByteRing::new(4);

	exact.push_slice(b"abcd");

	assert_eq!(exact.to_vec(), b"abcd".to_vec());

	assert_eq!(exact.dropped_bytes(), 0);

	// Clone and Debug.
	let copy = exact.clone();

	assert_eq!(copy.to_vec(), b"abcd".to_vec());

	assert!(format!("{:?}", copy).contains("ByteRing"));
}

#[test]
fn Zero_Capacity_Counts_Every_Byte() {

	let mut ring = ByteRing::new(0);

	ring.push_slice(b"xyz");

	assert_eq!(ring.len(), 0);

	assert!(ring.is_empty());

	assert!(ring.to_vec().is_empty());

	assert_eq!(ring.dropped_bytes(), 3);

	ring.clear();

	assert_eq!(ring.dropped_bytes(), 3);
}

use Reactor::ByteRing;

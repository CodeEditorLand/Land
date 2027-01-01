//! # Reactor::Test::Round::RequestSlab_Rejects_Stale_Keys: generational key safety
//!
//! ## Contract
//!
//! - `insert` MUST return a fresh key; `remove` MUST invalidate it.
//! - A stale key MUST never alias a newer value in a reused slot.
//! - `clear` MUST invalidate every outstanding key.
//! - `get_mut` MUST allow updating a live value in place.
//!
//! ## Limits
//!
//! - Single-threaded slab operations only.

use Reactor::{RequestKey, RequestSlab};

#[test]
fn Fn() {
	let mut slab: RequestSlab<String> = RequestSlab::new();

	assert!(slab.is_empty());

	assert_eq!(slab.len(), 0);

	let first = slab.insert("first".to_string());

	let second = slab.insert("second".to_string());

	let third = slab.insert("third".to_string());

	assert_eq!(slab.len(), 3);

	assert!(!slab.is_empty());

	assert!(slab.contains_key(first));

	assert_eq!(slab.get(first).map(String::as_str), Some("first"));

	assert_eq!(slab.get(second).map(String::as_str), Some("second"));

	// Removal invalidates the key.
	assert_eq!(slab.remove(second), Some("second".to_string()));

	assert_eq!(slab.remove(second), None);

	assert_eq!(slab.len(), 2);

	assert!(!slab.contains_key(second));

	assert_eq!(slab.get(second), None);

	assert_eq!(slab.get_mut(second), None);

	// Reusing the freed slot gives a fresh key; the stale key never aliases
	// the newer value.
	let replacement = slab.insert("replacement".to_string());

	assert_ne!(replacement, second);

	assert_eq!(slab.get(replacement).map(String::as_str), Some("replacement"));

	assert_eq!(slab.get(second), None);

	assert_eq!(slab.remove(second), None);

	assert_eq!(slab.len(), 3);

	// get_mut updates a live value in place.
	*slab.get_mut(third).unwrap() = "changed".to_string();
	assert_eq!(slab.get(third).map(String::as_str), Some("changed"));

	// Repeated insert/remove cycles never revive an older key.
	let mut stale: Vec<RequestKey> = Vec::new();

	for round in 0..8 {
		let key = slab.insert(format!("round-{round}"));

		stale.push(key);

		assert_eq!(slab.remove(key), Some(format!("round-{round}")));
	}

	for key in &stale {
		assert!(!slab.contains_key(*key));

		assert_eq!(slab.get(*key), None);
	}

	assert_eq!(slab.len(), 3);

	// clear empties the slab and invalidates every outstanding key.
	slab.clear();

	assert!(slab.is_empty());

	assert_eq!(slab.len(), 0);

	for key in [first, third, replacement] {
		assert!(!slab.contains_key(key));

		assert_eq!(slab.get(key), None);
	}

	// Default builds an empty slab.
	let mut default: RequestSlab<u8> = RequestSlab::default();

	let key = default.insert(9);

	assert_eq!(default.get(key), Some(&9));

	assert!(format!("{:?}", default).contains("RequestSlab"));
}

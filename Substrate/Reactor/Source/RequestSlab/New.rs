//! # Reactor::RequestSlab::New: build an empty generational slab
//!
//! ## Contract
//!
//! - `new() -> Self` MUST build an empty slab with no live keys.
//!
//! ## Limits
//!
//! - The slab grows on demand; it has no fixed capacity.

impl<T> super::RequestSlab<T> {
	/// Build an empty slab.
	pub fn new() -> Self { Self { entries: slotmap::SlotMap::with_key() } }
}

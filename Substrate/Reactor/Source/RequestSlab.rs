//! # Reactor::RequestSlab: a generational slab of typed request values
//!
//! ## Contract
//!
//! - `insert(value) -> RequestKey` MUST store `value` and return a key that
//!   addresses it.
//! - `remove(key) -> Option<T>` MUST remove and return the value, or `None`
//!   when the key is stale.
//! - `get`, `get_mut` and `contains_key` MUST reject stale keys after removal
//!   or slot reuse.
//! - A stale key MUST never alias a value inserted into the same slot later.
//! - `clear` MUST remove every value and invalidate every outstanding key.
//!
//! ## Limits
//!
//! - In-process only; keys are generational and carry no ordering guarantee.

#[path = "RequestSlab/Clear.rs"]
pub mod Clear;

#[path = "RequestSlab/Contains_Key.rs"]
pub mod Contains_Key;

#[path = "RequestSlab/Get.rs"]
pub mod Get;

#[path = "RequestSlab/Get_Mut.rs"]
pub mod Get_Mut;

#[path = "RequestSlab/Insert.rs"]
pub mod Insert;

#[path = "RequestSlab/Is_Empty.rs"]
pub mod Is_Empty;

#[path = "RequestSlab/Len.rs"]
pub mod Len;

#[path = "RequestSlab/New.rs"]
pub mod New;

#[path = "RequestSlab/Remove.rs"]
pub mod Remove;

slotmap::new_key_type! {
	/// A generational key into a `RequestSlab`.
	pub struct RequestKey;
}

/// A generational slab of typed request values.
#[derive(Debug, Clone)]
pub struct RequestSlab<T> {

	/// The underlying generational slot map.
	entries: slotmap::SlotMap<RequestKey, T>,
}

impl<T> Default for RequestSlab<T> {

	fn default() -> Self { Self::new() }
}

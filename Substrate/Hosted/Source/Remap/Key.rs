//! # Hosted::Remap::Key: the key contract for remap descriptors
//!
//! ## Contract
//!
//! - `Key` is a marker bound: a key is cloneable, equality and order
//!   comparable, hashable, and safe to share across threads.
//! - The blanket implementation covers every type that satisfies those bounds;
//!   descriptors and entries do not define a second key trait.
//!
//! ## Limits
//!
//! - No serialization, validation, or domain meaning is implied.

/// A key accepted by every remap descriptor and entry.
pub trait Key: Clone + Eq + Ord + Hash + Send + Sync {}

impl<T> Key for T where T: Clone + Eq + Ord + Hash + Send + Sync {}

use std::hash::Hash;

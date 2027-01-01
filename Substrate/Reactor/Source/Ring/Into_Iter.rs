//! # Reactor::Ring::Into_Iter: consume or borrow a ring in oldest-first order
//!
//! ## Contract
//!
//! - `IntoIterator for Ring<T>` MUST yield owned retained values oldest-first
//!   and leave nothing behind.
//! - `IntoIterator for &Ring<T>` MUST yield borrowed retained values
//!   oldest-first without consuming the ring.
//!
//! ## Limits
//!
//! - Owned iteration drops the ring's storage; borrowed iteration mirrors
//!   `iter()`.

impl<T> IntoIterator for super::Ring<T> {

	type Item = T;

	type IntoIter = std::collections::vec_deque::IntoIter<T>;

	fn into_iter(self) -> Self::IntoIter { self.entries.into_iter() }
}

impl<'a, T> IntoIterator for &'a super::Ring<T> {

	type Item = &'a T;

	type IntoIter = std::collections::vec_deque::Iter<'a, T>;

	fn into_iter(self) -> Self::IntoIter { self.entries.iter() }
}

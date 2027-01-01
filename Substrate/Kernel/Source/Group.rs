//! # Kernel::Group: a counted group of values
//!
//! ## Contract
//!
//! - `Struct(<Item>)`: a counted group; `Count::Fn` MUST return the number of
//!   items, `IsEmpty::Fn` MUST be true iff `Count` is 0.
//! - `New::Fn(<Item>)` / `Empty::Fn()` / `FromSlice::Fn(<Item>)`: build a
//!   group; `MUST` preserve insertion order.
//! - `Push::Fn(<Item>)`: append one item; `Count` increases by one.
//! - `At::Fn(<Index>)`: `Some(<Item>)` when `<Index> < Count`, else `None`.
//! - `Iter::Fn()`: visit items in insertion order.
//! - `Contains::Fn(<Item>)`: true iff an equal item is present (`T:
//!   PartialEq`).
//!
//! ## Limits
//!
//! - Owned `Vec<T>` storage; static declaration groups use slices and `.len()`
//!   in const context instead.
//! - No sorting, deduplication or hashing; callers own order and identity.
//! - Plural names are not a type: a group is `Group<T>`, not `<T>s`.
//!
//! Schema index: this file holds `Group::KernelGroup` and declares its
//! children.

pub mod At;

pub mod Contains;

pub mod Count;

pub mod Empty;

pub mod FromSlice;

pub mod IsEmpty;

pub mod Iter;

pub mod New;

pub mod Push;

/// A counted group of values in insertion order.
pub struct KernelGroup<T> {
	Item: Vec<T>,
}

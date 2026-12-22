//! # Kernel::Group: a counted group of values
//!
//! ## Contract
//!
//! - `Group(<Item>)`: a counted group; `Count` MUST return the number of items,
//!   `Is_Empty` MUST be true iff `Count` is 0.
//! - `New(<Item>)` / `Empty()` / `From_Slice(<Item>)`: build a group; `MUST`
//!   preserve insertion order.
//! - `Push(<Item>)`: append one item; `Count` increases by one.
//! - `At(<Index>)`: `Some(<Item>)` when `<Index> < Count`, else `None`.
//! - `Iter()`: visit items in insertion order.
//! - `Contains(<Item>)`: true iff an equal item is present (`T: PartialEq`).
//!
//! ## Limits
//!
//! - Owned `Vec<T>` storage; static declaration groups use slices and `.len()`
//!   in const context instead.
//! - No sorting, deduplication or hashing; callers own order and identity.
//! - Plural names are not a type: a group is `Group<T>`, not `<T>s`.

/// A counted group of values in insertion order.
pub struct Group<T> {

	Item:Vec<T>,
}

impl<T> Group<T> {

	/// Build a group from its items.
	pub fn New(Item:Vec<T>) -> Self { Self { Item } }

	/// An empty group.
	pub fn Empty() -> Self { Self { Item:Vec::new() } }

	/// Build a group by cloning a slice.
	pub fn From_Slice(Item:&[T]) -> Self
	where
		T: Clone, {
		Self { Item:Item.to_vec() }
	}

	/// Append one item.
	pub fn Push(&mut self, One:T) { self.Item.push(One); }

	/// How many items the group holds.
	pub fn Count(&self) -> usize { self.Item.len() }

	/// Whether the group holds no items.
	pub fn Is_Empty(&self) -> bool { self.Item.is_empty() }

	/// The item at `Index`, or `None` when out of range.
	pub fn At(&self, Index:usize) -> Option<&T> { self.Item.get(Index) }

	/// Visit the items in insertion order.
	pub fn Iter(&self) -> std::slice::Iter<'_, T> { self.Item.iter() }
}

impl<T:PartialEq> Group<T> {

	/// Whether an equal item is present.
	pub fn Contains(&self, One:&T) -> bool { self.Item.contains(One) }
}

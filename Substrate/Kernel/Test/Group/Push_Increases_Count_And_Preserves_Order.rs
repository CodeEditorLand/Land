//! # Kernel::Test::Group::Push_Increases_Count_And_Preserves_Order: push
//!
//! ## Contract
//!
//! - `Push` increases the count and preserves insertion order; `At` returns
//!   `None` past the end; `Iter` yields items in insertion order.

#[test]
fn Fn() {
	let mut Item: Group<u32> = Group::Empty();

	Item.Push(2);

	Item.Push(1);

	assert_eq!(Item.Count(), 2);

	assert_eq!(Item.At(0), Some(&2));

	assert_eq!(Item.At(1), Some(&1));

	assert_eq!(Item.At(2), None);

	assert_eq!(Item.Iter().copied().collect::<Vec<_>>(), vec![2, 1]);
}

use Kernel::Group::KernelGroup as Group;

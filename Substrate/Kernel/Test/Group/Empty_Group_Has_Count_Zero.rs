//! # Kernel::Test::Group::Empty_Group_Has_Count_Zero: empty group
//!
//! ## Contract
//!
//! - `Empty()` has `Count()` 0, `Is_Empty()` true and `At(0)` `None`.

#[test]
fn Fn() {

	let Item:Group<u32> = Group::Empty();

	assert_eq!(Item.Count(), 0);

	assert!(Item.Is_Empty());

	assert_eq!(Item.At(0), None);
}

use Kernel::Group::KernelGroup as Group;

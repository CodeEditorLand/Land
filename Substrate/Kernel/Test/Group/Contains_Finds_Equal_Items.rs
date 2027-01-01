//! # Kernel::Test::Group::Contains_Finds_Equal_Items: contains
//!
//! ## Contract
//!
//! - `From_Slice(<Slice>)` contains every item and `Contains` matches by
//!   equality.

#[test]
fn Fn() {

	let Item = Group::From_Slice(&["a", "b"]);

	assert!(Item.Contains(&"a"));

	assert!(!Item.Contains(&"c"));
}

use Kernel::Group::KernelGroup as Group;

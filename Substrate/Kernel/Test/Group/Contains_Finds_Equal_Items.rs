//! # Kernel::Test::Group::Contains_Finds_Equal_Items: contains
//!
//! ## Contract
//!
//! - `From_Slice(<Slice>)` contains every item and `Contains` matches by
//!   equality.

use Kernel::Group::Struct as Group;

#[test]
fn Fn() {
	let Item = Group::From_Slice(&["a", "b"]);

	assert!(Item.Contains(&"a"));

	assert!(!Item.Contains(&"c"));
}

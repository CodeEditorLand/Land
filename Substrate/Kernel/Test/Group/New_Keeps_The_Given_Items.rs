//! # Kernel::Test::Group::New_Keeps_The_Given_Items: constructor
//!
//! ## Contract
//!
//! - `New(<Items>)` keeps the given items.

#[test]
fn Fn() {

	let Item = Group::New(vec![String::from("x")]);

	assert_eq!(Item.Count(), 1);

	assert!(!Item.Is_Empty());
}

use Kernel::Group::KernelGroup as Group;

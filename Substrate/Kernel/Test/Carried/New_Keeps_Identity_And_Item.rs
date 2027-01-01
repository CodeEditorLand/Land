//! # Kernel::Test::Carried::New_Keeps_Identity_And_Item: pair construction
//!
//! ## Contract
//!
//! - `Carried::New(<Identity>, <Item>)` keeps both fields unchanged.

#[test]
fn Fn() {

	let One = Carried::New(String::from("id"), 2u32);

	assert_eq!(One.Identity, "id");

	assert_eq!(One.Item, 2);
}

use Kernel::Carried::KernelCarried as Carried;

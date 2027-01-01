//! # Kernel::Test::Carried::Into_Parts_Returns_Both: into parts
//!
//! ## Contract
//!
//! - `Into_Parts()` returns `(Identity, Item)`.

#[test]
fn Fn() {

	let One = Carried::New(7u32, String::from("value"));

	let (Identity, Item) = One.Into_Parts();

	assert_eq!(Identity, 7);

	assert_eq!(Item, "value");
}

use Kernel::Carried::KernelCarried as Carried;

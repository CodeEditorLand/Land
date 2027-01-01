//! # Kernel::Test::Carried::Map_Preserves_The_Identity: mapping
//!
//! ## Contract
//!
//! - `Map(<Fn>)` applies `<Fn>` to the item and preserves the identity.

#[test]
fn Fn() {

	let One = Carried::New(String::from("id"), 2u32);

	let Doubled = One.Map(|Each| Each * 2);

	assert_eq!(Doubled.Identity, "id");

	assert_eq!(Doubled.Item, 4);
}

use Kernel::Carried::KernelCarried as Carried;

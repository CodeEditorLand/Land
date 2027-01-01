//! # Kernel::Test::Carried::Reidentify_Updates_The_Identity_From_The_Item: reidentify
//!
//! ## Contract
//!
//! - `Reidentify(<Fn>)` sets the identity to `<Fn>(&Item)`, keeps the item and
//!   the result passes `Verify(<Fn>)`.

#[test]
fn Fn() {

	let One = Carried::New(2u32, 3u32);

	let Fresh = One.Reidentify(|Each| *Each * 2);

	assert_eq!(Fresh.Identity, 6);

	assert_eq!(Fresh.Item, 3);

	assert!(Fresh.Verify(|Each| *Each * 2));
}

use Kernel::Carried::KernelCarried as Carried;

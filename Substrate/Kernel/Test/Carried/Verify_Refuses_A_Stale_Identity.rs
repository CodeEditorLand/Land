//! # Kernel::Test::Carried::Verify_Refuses_A_Stale_Identity: verify
//!
//! ## Contract
//!
//! - `Verify(<Fn>)` is true only when `<Fn>(&Item)` equals the stored identity.

#[test]
fn Fn() {

	let One = Carried::New(2u32, 2u32);

	assert!(One.Verify(|Each| *Each));

	assert!(!One.Verify(|Each| *Each + 1));
}

use Kernel::Carried::KernelCarried as Carried;

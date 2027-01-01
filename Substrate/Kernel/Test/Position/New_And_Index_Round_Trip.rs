//! # Kernel::Test::Position::New_And_Index_Round_Trip: index round-trip
//!
//! ## Contract
//!
//! - `New(<Index>)` stores `<Index>`, `Index()` returns it and `Is_Start()` is
//!   true only for 0.

#[test]
fn Fn() {

	let At = Position::New(7);

	assert_eq!(At.Index(), 7);

	assert!(!At.Is_Start());
}

use Kernel::Position::KernelPosition as Position;

//! # Kernel::Test::Position::Offset_Handles_Both_Directions_And_Bounds: offset
//!
//! ## Contract
//!
//! - `Offset(<Delta>)` adds positive or negative deltas and refuses a result
//!   below 0 or above `usize::MAX` with `None`.

#[test]
fn Fn() {

	let At = Position::New(5);

	assert_eq!(At.Offset(2), Some(Position::New(7)));

	assert_eq!(At.Offset(-2), Some(Position::New(3)));

	assert_eq!(At.Offset(-5), Some(Position::New(0)));

	assert_eq!(At.Offset(-6), None);

	assert_eq!(Position::New(usize::MAX).Offset(1), None);
}

use Kernel::Position::KernelPosition as Position;

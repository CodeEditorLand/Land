//! # Kernel::Test::Position::Distance_Is_Forward_Only: distance
//!
//! ## Contract
//!
//! - `Distance(<Other>)` returns `Some(Other - Self)` when `Other >= Self` and
//!   `None` otherwise.

#[test]
fn Fn() {

	let At = Position::New(3);

	assert_eq!(At.Distance(Position::New(8)), Some(5));

	assert_eq!(At.Distance(Position::New(3)), Some(0));

	assert_eq!(At.Distance(Position::New(2)), None);
}

use Kernel::Position::KernelPosition as Position;

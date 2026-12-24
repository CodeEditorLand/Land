//! # Kernel::Test::Position::Start_Is_Zero: start predicate
//!
//! ## Contract
//!
//! - `Is_Start()` is true only for position 0.

use Kernel::Position::Struct as Position;

#[test]
fn Fn() {
	assert!(Position::New(0).Is_Start());

	assert!(!Position::New(1).Is_Start());
}

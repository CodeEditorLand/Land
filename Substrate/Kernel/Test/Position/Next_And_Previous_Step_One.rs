//! # Kernel::Test::Position::Next_And_Previous_Step_One: stepping
//!
//! ## Contract
//!
//! - `Next()` steps up by one and `Previous()` steps down by one; `Previous()`
//!   at 0 is `None` and `Next()` at `usize::MAX` is `None`.

#[test]
fn Fn() {

	let At = Position::New(2);

	assert_eq!(At.Next(), Some(Position::New(3)));

	assert_eq!(At.Previous(), Some(Position::New(1)));

	assert_eq!(Position::New(0).Previous(), None);

	assert_eq!(Position::New(usize::MAX).Next(), None);
}

use Kernel::Position::KernelPosition as Position;

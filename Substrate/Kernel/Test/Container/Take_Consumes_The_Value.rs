//! # Kernel::Test::Container::Take_Consumes_The_Value: take
//!
//! ## Contract
//!
//! - `Take()` returns `Some(<Value>)` for a full container and `None` for
//!   empty.

#[test]
fn Fn() {

	assert_eq!(
		Container::Full(String::from("a")).Take(),

		Some(String::from("a"))
	);

	assert_eq!(Container::<String>::Empty().Take(), None);
}

use Kernel::Container::Enum as Container;

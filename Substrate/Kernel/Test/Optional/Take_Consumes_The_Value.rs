//! # Kernel::Test::Optional::Take_Consumes_The_Value: take
//!
//! ## Contract
//!
//! - `Take()` returns `Some(<Value>)` for a full optional and `None` for
//!   empty.

#[test]
fn Fn() {

	assert_eq!(
		Optional::Full(String::from("a")).Take(),

		Some(String::from("a"))
	);

	assert_eq!(Optional::<String>::Empty().Take(), None);
}

use Kernel::Optional::KernelOptional as Optional;

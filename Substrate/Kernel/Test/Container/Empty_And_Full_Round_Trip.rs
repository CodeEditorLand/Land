//! # Kernel::Test::Container::Empty_And_Full_Round_Trip: empty and full
//!
//! ## Contract
//!
//! - `Empty()` reports `Is_Empty()` true and `Get()` `None`; `Full(<Value>)`
//!   reports false and `Some(&<Value>)`.

#[test]
fn Fn() {

	let Empty:Container<u8> = Container::Empty();

	assert!(Empty.Is_Empty());

	assert_eq!(Empty.Get(), None);

	let Full = Container::Full(7u8);

	assert!(!Full.Is_Empty());

	assert_eq!(Full.Get(), Some(&7));
}

use Kernel::Container::Enum as Container;

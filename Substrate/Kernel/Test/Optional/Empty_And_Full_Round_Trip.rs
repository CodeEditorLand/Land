//! # Kernel::Test::Optional::Empty_And_Full_Round_Trip: empty and full
//!
//! ## Contract
//!
//! - `Empty()` reports `Is_Empty()` true and `Get()` `None`; `Full(<Value>)`
//!   reports false and `Some(&<Value>)`.

#[test]
fn Fn() {

	let Empty:Optional<u8> = Optional::Empty();

	assert!(Empty.Is_Empty());

	assert_eq!(Empty.Get(), None);

	let Full = Optional::Full(7u8);

	assert!(!Full.Is_Empty());

	assert_eq!(Full.Get(), Some(&7));
}

use Kernel::Optional::KernelOptional as Optional;

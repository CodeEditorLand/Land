//! # Kernel::Test::Container::New_Maps_Option: option mapping
//!
//! ## Contract
//!
//! - `New(None)` equals `Empty()` and `New(Some(<Value>))` equals
//!   `Full(<Value>)`.

#[test]
fn Fn() {

	assert_eq!(Container::New(None::<u8>), Container::Empty::<u8>());

	assert_eq!(Container::New(Some(3u8)), Container::Full(3u8));
}

use Kernel::Container::Enum as Container;

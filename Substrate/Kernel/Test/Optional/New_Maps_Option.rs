//! # Kernel::Test::Optional::New_Maps_Option: option mapping
//!
//! ## Contract
//!
//! - `New(None)` equals `Empty()` and `New(Some(<Value>))` equals
//!   `Full(<Value>)`.

#[test]
fn Fn() {

	assert_eq!(Optional::New(None::<u8>), Optional::Empty::<u8>());

	assert_eq!(Optional::New(Some(3u8)), Optional::Full(3u8));
}

use Kernel::Optional::KernelOptional as Optional;

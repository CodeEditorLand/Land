//! # Kernel::Test::Optional::Map_Keeps_Empty_And_Changes_Full: map
//!
//! ## Contract
//!
//! - `Map(<Fn>)` leaves `Empty` unchanged and applies `<Fn>` to a full value.

#[test]
fn Fn() {

	assert_eq!(Optional::Full(2u8).Map(|Each| Each + 1), Optional::Full(3u8));

	let Empty = Optional::<u8>::Empty().Map(|Each| Each + 1);

	assert_eq!(Empty, Optional::Empty());
}

use Kernel::Optional::KernelOptional as Optional;

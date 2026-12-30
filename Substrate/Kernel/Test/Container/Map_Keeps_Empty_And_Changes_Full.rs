//! # Kernel::Test::Container::Map_Keeps_Empty_And_Changes_Full: map
//!
//! ## Contract
//!
//! - `Map(<Fn>)` leaves `Empty` unchanged and applies `<Fn>` to a full value.

#[test]
fn Fn() {

	assert_eq!(Container::Full(2u8).Map(|Each| Each + 1), Container::Full(3u8));

	let Empty = Container::<u8>::Empty().Map(|Each| Each + 1);

	assert_eq!(Empty, Container::Empty());
}

use Kernel::Container::Enum as Container;

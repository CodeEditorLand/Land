//! # Kernel::Test::Support::Recursor::Double::ImplRecursor: recursor implementation
//!
//! ## Contract
//!
//! - `Recursor<u32>::Apply` returns `Fact * 2`.

impl Recursor<u32> for RecursorDouble {
	type Out = u32;

	fn Apply(&self, Fact: u32) -> u32 { Fact * 2 }
}

use Kernel::Recursor::Recursor;

use super::RecursorDouble;

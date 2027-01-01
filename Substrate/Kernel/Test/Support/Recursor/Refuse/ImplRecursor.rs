//! # Kernel::Test::Support::Recursor::Refuse::ImplRecursor: recursor implementation
//!
//! ## Contract
//!
//! - `Recursor<u32>::Apply` returns `Err("refused <Fact>")`.

impl Recursor<u32> for RecursorRefuse {
	type Out = Result<u32, String>;

	fn Apply(&self, Fact: u32) -> Result<u32, String> {
		Err(format!("refused {Fact}"))
	}
}

use Kernel::Recursor::Recursor;

use super::RecursorRefuse;

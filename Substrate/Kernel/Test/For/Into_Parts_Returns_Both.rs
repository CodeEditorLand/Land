//! # Kernel::Test::For::Into_Parts_Returns_Both: into parts
//!
//! ## Contract
//!
//! - `Into_Parts()` returns `(<Recursor>, <Fact>)`.

use Kernel::For::Struct as For;

use crate::Support::Recursor::Double::Struct as Double;

#[test]
fn Fn() {
	let (Recursor, Fact) = For::New(Double, 3u32).Into_Parts();

	assert_eq!(Recursor, Double);

	assert_eq!(Fact, 3);
}

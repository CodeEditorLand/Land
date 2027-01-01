//! # Kernel::Test::For::Into_Parts_Returns_Both: into parts
//!
//! ## Contract
//!
//! - `Into_Parts()` returns `(<Recursor>, <Fact>)`.

#[test]
fn Fn() {

	let (Recursor, Fact) = For::New(Double, 3u32).Into_Parts();

	assert_eq!(Recursor, Double);

	assert_eq!(Fact, 3);
}

use Kernel::For::KernelFor as For;

use crate::Support::Recursor::Double::Struct as Double;

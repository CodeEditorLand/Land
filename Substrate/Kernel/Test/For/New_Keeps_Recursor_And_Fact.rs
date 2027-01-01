//! # Kernel::Test::For::New_Keeps_Recursor_And_Fact: pair construction
//!
//! ## Contract
//!
//! - `For::New(<Recursor>, <Fact>)` keeps both fields unchanged.

#[test]
fn Fn() {

	let One = For::New(Double, 3u32);

	assert_eq!(One.Recursor, Double);

	assert_eq!(One.Fact, 3);
}

use Kernel::For::KernelFor as For;

use crate::Support::Recursor::Double::Struct as Double;

//! # Kernel::Test::For::Map_Preserves_The_Recursor: mapping
//!
//! ## Contract
//!
//! - `Map(<Fn>)` applies `<Fn>` to the fact and preserves the recursor.

#[test]
fn Fn() {

	let Mapped = For::New(Double, 3u32).Map(|Each| Each + 1);

	assert_eq!(Mapped.Recursor, Double);

	assert_eq!(Mapped.Fact, 4);

	assert_eq!(Mapped.Apply(), 8);
}

use Kernel::For::KernelFor as For;

use crate::Support::Recursor::Double::Struct as Double;

//! # Kernel::Test::For::Apply_Equals_The_Recursor_On_The_Fact: beta law
//!
//! ## Contract
//!
//! - `Apply()` equals `<Recursor as Recursor<Fact>>::Apply(<Fact>)`.

use Kernel::{
	For::Struct as For,
	Recursor::Recursor,
};

use crate::Support::Recursor::Double::Struct as Double;

#[test]
fn Fn() {
	assert_eq!(For::New(Double, 3u32).Apply(), Double.Apply(3));
}

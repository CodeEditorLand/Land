//! # Kernel::Test::Recursor::Apply_Returns_The_Recursor_Result: apply
//!
//! ## Contract
//!
//! - `Recursor<Fact>::Apply(<Fact>)` returns the recursor's result for the
//!   fact; a refusing recursor returns its refusal in `<Out>`.

#[test]
fn Fn() {

	assert_eq!(Double.Apply(3), 6);

	assert_eq!(Refuse.Apply(3), Err(String::from("refused 3")));
}

use Kernel::Recursor::Recursor;

use crate::Support::Recursor::{
	Double::Struct as Double,
	Refuse::Struct as Refuse,
};

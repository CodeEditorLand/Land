//! # Kernel::Test::Recursor::Apply_Is_Pure: purity
//!
//! ## Contract
//!
//! - Repeated `Apply` calls on the same input return the same value.

#[test]
fn Fn() {

	assert_eq!(Double.Apply(7), Double.Apply(7));

	assert_eq!(Refuse.Apply(7), Refuse.Apply(7));
}

use Kernel::Recursor::Recursor;

use crate::Support::Recursor::{
	Double::Struct as Double,
	Refuse::Struct as Refuse,
};

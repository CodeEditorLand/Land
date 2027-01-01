//! # Kernel::Test::Shape::Empty_And_Single_Predicates: predicates
//!
//! ## Contract
//!
//! - `Is_Empty()` is true only for `Empty`; `Is_Single()` is true only for
//!   `One`.

#[test]
fn Fn() {

	assert!(Shape::Empty.Is_Empty());

	assert!(!Shape::Empty.Is_Single());

	assert!(Shape::One.Is_Single());

	assert!(!Shape::One.Is_Empty());

	assert!(!Shape::Many(3).Is_Empty());

	assert!(!Shape::Many(3).Is_Single());
}

use Kernel::Shape::KernelShapeEnum as Shape;

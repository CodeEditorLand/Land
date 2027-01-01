//! # Kernel::Test::Shape::Add_Sums_And_Saturates: saturating addition
//!
//! ## Contract
//!
//! - `Add(<Other>)` sums counts and saturates at `usize::MAX`.

#[test]
fn Fn() {

	assert_eq!(Shape::Empty.Add(Shape::Empty), Shape::Empty);

	assert_eq!(Shape::One.Add(Shape::One), Shape::Many(2));

	assert_eq!(Shape::Many(2).Add(Shape::One), Shape::Many(3));

	assert_eq!(
		Shape::Many(usize::MAX).Add(Shape::One),

		Shape::Many(usize::MAX)
	);
}

use Kernel::Shape::KernelShapeEnum as Shape;

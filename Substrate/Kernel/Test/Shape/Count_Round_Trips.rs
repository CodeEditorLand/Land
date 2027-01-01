//! # Kernel::Test::Shape::Count_Round_Trips: count
//!
//! ## Contract
//!
//! - `Count()` returns 0, 1 and `<N>` for `Empty`, `One` and `Many(<N>)`.

#[test]
fn Fn() {

	assert_eq!(Shape::Empty.Count(), 0);

	assert_eq!(Shape::One.Count(), 1);

	assert_eq!(Shape::Many(9).Count(), 9);
}

use Kernel::Shape::KernelShapeEnum as Shape;

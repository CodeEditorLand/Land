//! # Kernel::Test::Shape::New_Maps_Counts_To_Shapes: shape construction
//!
//! ## Contract
//!
//! - `Shape::New(<Count>)` maps 0 to `Empty`, 1 to `One` and `<N>` to
//!   `Many(<N>)`.

#[test]
fn Fn() {

	assert_eq!(Shape::New(0), Shape::Empty);

	assert_eq!(Shape::New(1), Shape::One);

	assert_eq!(Shape::New(2), Shape::Many(2));
}

use Kernel::Shape::KernelShapeEnum as Shape;

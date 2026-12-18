#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Kernel::Shape::Shape;

#[test]
fn new_maps_counts_to_shapes() {
	assert_eq!(Shape::New(0), Shape::Empty);

	assert_eq!(Shape::New(1), Shape::One);

	assert_eq!(Shape::New(2), Shape::Many(2));
}

#[test]
fn count_round_trips() {
	assert_eq!(Shape::Empty.Count(), 0);

	assert_eq!(Shape::One.Count(), 1);

	assert_eq!(Shape::Many(9).Count(), 9);
}

#[test]
fn empty_and_single_predicates() {
	assert!(Shape::Empty.Is_Empty());

	assert!(!Shape::Empty.Is_Single());

	assert!(Shape::One.Is_Single());

	assert!(!Shape::One.Is_Empty());

	assert!(!Shape::Many(3).Is_Empty());

	assert!(!Shape::Many(3).Is_Single());
}

#[test]
fn add_sums_and_saturates() {
	assert_eq!(Shape::Empty.Add(Shape::Empty), Shape::Empty);

	assert_eq!(Shape::One.Add(Shape::One), Shape::Many(2));

	assert_eq!(Shape::Many(2).Add(Shape::One), Shape::Many(3));

	assert_eq!(
		Shape::Many(usize::MAX).Add(Shape::One),
		Shape::Many(usize::MAX)
	);
}

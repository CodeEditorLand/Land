#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use Kernel::{Algebra::Algebra, Coalgebra::Coalgebra, Shape::Shape};

struct Count;

impl Algebra<Shape, usize> for Count {
	fn Fold(&self, Item:Shape) -> usize { Item.Count() }
}

struct Arity;

impl Coalgebra<Shape, usize> for Arity {
	fn Unfold(&self, Value:usize) -> Shape { Shape::New(Value) }
}

#[test]
fn algebra_folds_shape_to_count() {
	let F = Count;

	assert_eq!(F.Fold(Shape::Empty), 0);

	assert_eq!(F.Fold(Shape::One), 1);

	assert_eq!(F.Fold(Shape::Many(4)), 4);
}

#[test]
fn coalgebra_unfolds_count_to_shape() {
	let F = Arity;

	assert_eq!(F.Unfold(0), Shape::Empty);

	assert_eq!(F.Unfold(1), Shape::One);

	assert_eq!(F.Unfold(3), Shape::Many(3));
}

#[test]
fn algebra_and_coalgebra_round_trip_shape() {
	let A = Count;

	let C = Arity;

	for Counted in 0..5 {
		let Shape = C.Unfold(Counted);

		assert_eq!(A.Fold(Shape), Counted);
	}
}

#[test]
fn algebra_and_coalgebra_are_pure() {
	let A = Count;

	let C = Arity;

	assert_eq!(A.Fold(C.Unfold(2)), 2);

	assert_eq!(A.Fold(C.Unfold(2)), 2);
}

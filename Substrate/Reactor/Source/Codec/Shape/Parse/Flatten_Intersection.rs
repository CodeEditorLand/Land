//! # Reactor::Codec::Shape::Parse::Flatten_Intersection: one parser leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Parse::Flatten_Intersection` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Reactor::Codec::Shape::Parse` router; parser behavior is unchanged.

/// Flatten nested intersections produced by parenthesized members.
pub(super) fn Fn(Shapes: Vec<Shape>) -> Shape {
	let mut Flat: Vec<Shape> = Vec::new();

	for Item in Shapes {
		match Item {
			Shape::Intersection(Inner) => Flat.extend(Inner),

			Other => Flat.push(Other),
		}
	}

	if Flat.len() == 1 {
		Flat.into_iter().next().unwrap_or(Shape::Unknown)
	} else {
		Shape::Intersection(Flat)
	}
}


use super::super::Shape;

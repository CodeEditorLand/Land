//! # Factory::Test::Library::Shape::Counted_Shape_Expands: counted shape
//!
//! ## Contract
//!
//! - `Counted` filters then counts, preserving the predicate.

#[test]
fn Fn() {
	let Out = Expand_Only(
		r#"fn f(Item:&[i32]) -> usize { T!(Item |> Counted(|Each| *Each > 0)) }"#,
	);

	assert!(Has(&Out, ".iter().filter(|Each| *Each > 0).count()"), "{Out}");
}

use crate::Support::Expand_Only::Fn as Expand_Only;
use crate::Support::Has::Fn as Has;

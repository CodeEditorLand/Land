//! # Factory::Test::Library::Shape::Mapped_Shapes_Expand: mapped shapes
//!
//! ## Contract
//!
//! - `Mapped` iterates and `Mapped_Into` consumes, mapping each item.

#[test]
fn Fn() {
	let Out = Expand_Only(
		r#"fn f(Item:Vec<i32>) -> Vec<i32> { T!(Item |> Mapped(|Each| Each * 2)) }"#,
	);

	assert!(Has(&Out, ".iter().map(|Each| Each * 2).collect()"), "{Out}");

	let Out = Expand_Only(
		r#"fn g(Item:Vec<i32>) -> Vec<i32> { T!(Item |> Mapped_Into(|Each| Each + 1)) }"#,
	);

	assert!(Has(&Out, ".into_iter().map(|Each| Each + 1).collect()"), "{Out}");
}

use crate::Support::Expand_Only::Fn as Expand_Only;
use crate::Support::Has::Fn as Has;

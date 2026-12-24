//! # Factory::Test::Library::Shape::Lossy_Shape_Expands: lossy shape expansion
//!
//! ## Contract
//!
//! - `T!(Path |> Lossy)` expands to `to_string_lossy().to_string()`.

use crate::Support::Expand_Only::Fn as Expand_Only;
use crate::Support::Has::Fn as Has;

#[test]
fn Fn() {
	let Out = Expand_Only(
		r#"use Factory::T;

fn f(Path:&std::path::Path) -> String {
	T!(Path |> Lossy)
}
"#,
	);

	assert!(Has(&Out, "(Path).to_string_lossy().to_string()"), "{Out}");
}

//! # Factory::Test::Library::Shape::Control_Flow_Shapes_Expand: control-flow shapes
//!
//! ## Contract
//!
//! - `Take_Ok_Or`, `Take_Ok`, `Take_Some_Or`, `Let_Some`, `Guard` and
//!   `Best_Effort` expand to their `match`, `let ... else`, `if !` and `if let
//!   Err` forms.

#[test]
fn Fn() {

	let Take = Expand_Only(
		r#"use Factory::T;

fn f(Result:Result<u32, String>) -> u32 {
	T!(Take_Ok_Or(Result, Value, _, 0))
}
"#,
	);

	assert!(
		Has(&Take, "match (Result) { Ok (Value) => Value, Err (_) => 0 }"),

		"{Take}"
	);

	let Body = Expand_Only(
		r#"use Factory::T;

fn f(Result:Result<u32, String>) -> u32 {
	T!(Take_Ok(Result, Value, Error, {
		tracing::debug!("{Error}");

		break;
	}))
}
"#,
	);

	let Some_Or = Expand_Only(
		r#"use Factory::T;

fn f(Value:Option<u32>) -> u32 {
	T!(Take_Some_Or(Value, Inner, 0))
}
"#,
	);

	assert!(
		Has(&Some_Or, "match (Value) { Some (Inner) => Inner, None => 0 }"),

		"{Some_Or}"
	);

	assert!(
		Has(
			&Body,

			"match (Result) { Ok (Value) => Value, Err (Error) => { \
			 tracing::debug! (\"{Error}\"); break; } }"
		),

		"{Body}"
	);

	let Let = Expand_Only(
		r#"use Factory::T;

fn f(Value:Option<u32>) {
	let Inner = T!(Let_Some(Value, Inner, { return; }));
}
"#,
	);

	assert!(
		Has(&Let, "{ let Some (Inner) = (Value) else { return; }; Inner }"),

		"{Let}"
	);

	let Guard = Expand_Only(
		r#"use Factory::T;

fn f(Empty:bool) -> Result<(), String> {
	T!(Guard(Empty, "empty".to_string()));
	Ok(())
}
"#,
	);

	assert!(
		Has(&Guard, "if ! (Empty) { return Err (\"empty\".to_string ()); }"),

		"{Guard}"
	);

	let Best = Expand_Only(
		r#"use Factory::T;

fn f(Result:Result<(), String>) {
	T!(Result |> Best_Effort(Report));
}
"#,
	);

	assert!(
		Has(&Best, "if let Err (Problem) = (Result) { (Report) (Problem); }"),

		"{Best}"
	);
}

use crate::Support::{Expand_Only::Fn as Expand_Only, Has::Fn as Has};

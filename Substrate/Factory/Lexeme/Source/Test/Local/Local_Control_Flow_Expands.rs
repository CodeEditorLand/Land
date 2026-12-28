//! # Lexeme::Test::Local::Local_Control_Flow_Expands: local control flow
//!
//! ## Contract
//!
//! - A local lexeme expands `Take_Ok` to `match` and `Let_Some` to `let Some`.

#[test]
fn Fn() {

	let Local = Factory::Local::Compile::Fn(
		r#"
use Lexeme::L;

L! {
	local M

	shape Header_Text(Value, Key) = quote {
		(#Value).get(#Key).and_then(|Each| Each.to_str().ok())
	};
}
"#,
	)
	.expect("local lexemes");

	let Out = Factory::Expand::Entry::Fn(
		r#"fn f(MessageResult:Result<u32, String>) -> u32 {
	M!(Take_Ok(MessageResult, M, Error, { break; }))
}

fn g(x:Option<u32>) {
	let Inner = M!(Let_Some(x, Inner, { return; }));
	let _ = Inner;
}
"#,
		&Local,

		"test.rs",
	)
	.expect("expansion");

	assert!(Out.contains("match"), "{Out}");

	assert!(Out.contains("let Some"), "{Out}");
}

//! # Lexeme::Test::Local::Local_Block_Emits_Wrapper: wrapper emission
//!
//! ## Contract
//!
//! - `Define::Fn` emits `macro_rules! M` forwarding to `Lexeme::Local!`.

#[test]
fn Fn() {

	let Pieces = From_Stream(
		r#"local M
shape Header_Text(Value, Key) = quote { (#Value).get(#Key) };"#
			.parse::<Stream>()
			.expect("lex"),
	);

	let Out = Define::Fn(&Pieces).expect("wrapper").to_string();

	assert!(Out.contains("macro_rules ! M"), "{Out}");

	assert!(Out.contains("Lexeme :: Local !"), "{Out}");
}

use proc_macro2::TokenStream as Stream;

use Lexical::Lexeme::Piece::Convert::From_Stream::Fn as From_Stream;

use crate::Define;

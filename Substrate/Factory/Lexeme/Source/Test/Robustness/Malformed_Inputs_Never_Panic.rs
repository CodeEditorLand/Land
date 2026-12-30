//! # Lexeme::Test::Robustness::Malformed_Inputs_Never_Panic: malformed inputs
//!
//! ## Contract
//!
//! - Three thousand deterministic random token streams never panic during
//!   parsing or expansion.

#[test]
fn Fn() {

	let Piece:&[&str] = &[
		"Texted",

		"Owned",

		"Numbered",

		"Digest",

		"Locked",

		"Since",

		"Head",

		"Valued",

		"Parented",

		"Try",

		"Or_Map",

		"Keyed",

		"Identified",

		"Spanned",

		"Texted_List",

		"Keyed_List",

		"Name",

		"Extension",

		"Or",

		"Default",

		"Ok",

		"Require",

		"Context",

		"Key",

		"Texted",

		"Genic",

		"Text",

		"Missing",

		"(",

		")",

		",",

		"x",

		"\"k\"",

		"0",

		"?",

		"::",

		".",

		"|",

		"|>",

		"{",

		"}",

		"[",

		"]",

		"&",

		"=",

		"await",

		"->",

		"!",

		"#",
	];

	let Table = Compile::Fn::Fn().expect("the shared lexicon compiles");

	let mut Generator = Rng::Struct::New(0x5EED);

	for _ in 0..3000 {
		let Count = (Generator.Next() % 16) as usize;

		let mut Source = String::new();

		for _ in 0..Count {
			Source.push_str(Generator.Pick(Piece));

			if Generator.Next() % 3 == 0 {
				Source.push(' ');
			}
		}

		if let Ok(Stream) = Source.parse::<Stream>() {
			let _ = Table.Expand(&From_Stream(Stream));
		}
	}
}

use proc_macro2::TokenStream as Stream;

use Lexical::Lexeme::Piece::Convert::From_Stream::Fn as From_Stream;

use crate::{Compile, Test::Support::Rng};

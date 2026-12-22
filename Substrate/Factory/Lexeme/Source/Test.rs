//! # Lexeme::Test: the expansion macro's own suite
//!
//! ## Contract
//!
//! - Eleven checks MUST pin emitted token text, pipe/shape equality, stable
//!   shape numbering, atoms, refusals and robustness.
//! - The macro MUST remain a pure function of its input tokens; tests pin
//!   output and refusals.
//!
//! ## Limits
//!
//! - No consumer crate needed for every case.
//! - Asserts only what the macro must answer.

use super::*;

fn Expand_Result(Source:&str) -> Result<String, String> {

	let Stream =
		Source.parse::<Stream>().map_err(|Why| format!("lex error: {Why}"))?;

	let Table = Compile::Fn().expect("the shared lexicon compiles");

	let Output = Table.Expand(&From_Stream(Stream))?;

	Ok(To_Stream(&Output).to_string())
}

fn Expand(Source:&str) -> String { Expand_Result(Source).expect("emits") }

fn Expand_Pipeline(Source:&str) -> String { Expand(Source) }

#[test]
fn the_shapes_emit_their_templates() {

	let Texted = Expand(r#"Texted(Param, "commandId", "")"#);

	assert!(Texted.contains(". get (\"commandId\")"), "{Texted}");

	assert!(
		Texted.contains(". and_then (:: serde_json :: Value :: as_str)"),

		"{Texted}"
	);

	assert!(Texted.contains(". unwrap_or (\"\")"), "{Texted}");

	let Digest = Expand(r#"Digest(&Prior, "Digest")"#);

	assert!(
		Digest.contains("from_slice ::<:: serde_json :: Value > (&& Prior)"),

		"{Digest}"
	);

	assert!(Digest.contains(". ok ()"), "{Digest}");

	assert!(Digest.contains(". unwrap_or_default ()"), "{Digest}");

	let Locked = Expand("Locked(self.initialized)");

	assert!(Locked.contains(". lock ()"), "{Locked}");

	assert!(Locked.contains(". into_inner ()"), "{Locked}");

	let Spanned = Expand(r#"Spanned(Result, "{}: {}", "label")"#);

	assert!(Spanned.contains(". map_err ("), "{Spanned}");

	assert!(
		Spanned.contains("format ! (\"{}: {}\" , \"label\" , Problem)"),

		"{Spanned}"
	);

	let Keyed = Expand("Keyed(Table)");

	assert!(Keyed.contains(". iter ()"), "{Keyed}");

	assert!(Keyed.contains(". collect ()"), "{Keyed}");

	let Identified = Expand("Identified(Value)");

	assert!(Identified.contains(". unwrap_or_default ()"), "{Identified}");

	assert!(Identified.contains(". into_iter ()"), "{Identified}");

	assert!(Identified.contains(". map (| Each | Each . ID)"), "{Identified}");

	assert!(Identified.contains(". collect ()"), "{Identified}");

	let Texted_List = Expand("Texted_List(Items)");

	assert!(Texted_List.contains(". iter ()"), "{Texted_List}");

	assert!(
		Texted_List.contains(". map (| Each | Each . to_string ())"),

		"{Texted_List}"
	);

	assert!(Texted_List.contains(". collect ()"), "{Texted_List}");

	let Keyed_List = Expand("Keyed_List(Items)");

	assert!(
		Keyed_List.contains(". map (| Each | Each . Key ())"),

		"{Keyed_List}"
	);
}

#[test]
fn a_pipe_of_atoms_equals_the_shape() {

	assert_eq!(
		Expand_Pipeline(r#"Param |> Key("commandId") |> Texted |> Or("")"#),

		Expand(r#"Texted(Param, "commandId", "")"#)
	);
}

#[test]
fn every_shape_has_a_stable_number() {

	let Table = Compile::Fn().expect("the shared lexicon compiles");

	let mut ID_List:Vec<u16> = Table.Shape.iter().map(|Each| Each.ID).collect();

	ID_List.sort();

	assert_eq!(ID_List, (1..=Table.Shape.len() as u16).collect::<Vec<u16>>());
}

#[test]
fn every_atom_is_a_single_step() {

	let Table = Compile::Fn().expect("the shared lexicon compiles");

	let Name:Vec<&str> =
		Table.Atom.iter().map(|Each| Each.Name.as_str()).collect();

	assert!(Name.contains(&"Key"));

	assert!(Name.contains(&"Texted"));

	assert!(Name.contains(&"Genic"));

	assert!(Name.contains(&"Ok"));

	assert!(Name.contains(&"Context"));

	assert_eq!(
		Name.len(),

		Name.iter().collect::<bbtree::unsync::BBTreeSet<_>>().len()
	);
}

#[test]
fn an_unknown_shape_is_refused_by_name() {

	let Why = Expand_Result("Missing(Value)").expect_err("refused");

	assert!(Why.contains("unknown shape `Missing`"), "{Why}");
}

#[test]
fn a_wrong_argument_count_is_refused() {

	let Why = Expand_Result(r#"Texted(Param, "key")"#).expect_err("refused");

	assert!(Why.contains("expects 3 arguments, got 2"), "{Why}");
}

#[test]
fn an_unknown_atom_in_a_pipe_is_refused() {

	let Why = Expand_Result("Param |> Missing()").expect_err("refused");

	assert!(Why.contains("unknown atom or shape `Missing`"), "{Why}");
}

#[test]
fn a_shape_step_in_a_call_pipe_equals_the_shape() {

	assert_eq!(
		Expand_Pipeline(r#"Param |> Texted("commandId", "")"#),

		Expand(r#"Texted(Param, "commandId", "")"#)
	);
}

/// A deterministic generator, so a failing case is reproducible.
struct Rng(u64);

impl Rng {

	fn Next(&mut self) -> u64 {
		self.0 = self
			.0
			.wrapping_mul(6364136223846793005)
			.wrapping_add(1442695040888963407);

		self.0 >> 33
	}

	fn Pick<'A>(&mut self, Item:&'A [&'A str]) -> &'A str {
		Item[(self.Next() as usize) % Item.len()]
	}
}

#[test]
fn malformed_inputs_never_panic() {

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

	let Table = Compile::Fn().expect("the shared lexicon compiles");

	let mut Generator = Rng(0x5EED);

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

#[test]
fn deep_nesting_is_refused_not_fatal() {

	let Deep = format!("Texted({}x{}", "(".repeat(300), ")".repeat(300));

	let _ = Expand_Result(&Deep);

	let Unclosed = "Texted(".repeat(300);

	let _ = Expand_Result(&Unclosed);
}

#[test]
fn local_block_emits_wrapper() {

	let Pieces = From_Stream(
		r#"local M
shape Header_Text(Value, Key) = quote { (#Value).get(#Key) };"#
			.parse::<Stream>()
			.expect("lex"),
	);

	let Out = crate::Define::Fn(&Pieces).expect("wrapper").to_string();

	assert!(Out.contains("macro_rules ! M"), "{Out}");

	assert!(Out.contains("Lexeme :: Local !"), "{Out}");
}

#[test]
fn local_control_flow_expands() {

	let Local = Factory::Local::Fn(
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

	let Out = Factory::Expand::Fn(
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

#[test]
fn uri_value_decodes_file_urls() {

	let Out = Expand("Uri_Value(Param)");

	assert!(
		syn::parse_str::<syn::Expr>(&Out).is_ok(),

		"Uri_Value must expand to one Rust expression: {Out}"
	);

	assert!(!Out.contains("replace (\"file://\""), "{Out}");

	assert!(!Out.contains("replace(\"file://\""), "{Out}");

	assert!(Out.contains("eq_ignore_ascii_case"), "{Out}");

	assert!(Out.contains("to_digit (16)"), "{Out}");

	assert!(Out.contains("MAIN_SEPARATOR"), "{Out}");

	assert!(Out.contains("from_utf8_lossy"), "{Out}");
}

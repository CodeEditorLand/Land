//! # Test: the expansion macro's own suite
//!
//! ## What this is
//!
//! Ten checks over `T!`: the emitted token text of the shapes, pipe/shape
//! equality, stable shape numbering, the 27 atoms, refusals for an unknown
//! name, a wrong argument count and an unknown atom, and two robustness
//! checks (3,000 random token sequences and 300-deep nesting never panic).
//!
//! ## Why it exists
//!
//! The macro is a pure function of its input tokens; these tests pin its
//! output and its refusals without needing a consumer crate for every case.
//! The value-equality contract lives in the crate's `Test/Library.rs`.
//!
//! ## What it refuses
//!
//! Nothing: this file only asserts what the macro must answer.

use super::*;

/// Expand a shape call written as source and return the emitted tokens as
/// one normalised string.
fn Expand(Source:&str) -> String {
	let Call = syn::parse_str::<Call>(Source).expect("parses");

	let Found = Shape
		.iter()
		.find(|Each| Each.Name == Call.Name.to_string())
		.expect("known shape");

	(Found.Emit)(&Call).expect("emits").to_string()
}

/// Expand a pipe written as source.
fn Expand_Pipeline(Source:&str) -> String {
	crate::Expand::Pipe::Fn(&Source.parse::<Stream>().expect("tokens"))
		.expect("emits")
		.to_string()
}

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
		Digest.contains(
			"from_slice :: < :: serde_json :: Value > (& & Prior)"
		),
		"{Digest}"
	);

	assert!(Digest.contains(". ok ()"), "{Digest}");

	assert!(Digest.contains(". unwrap_or_default ()"), "{Digest}");

	let Locked = Expand("Locked(self.initialized)");

	assert!(Locked.contains(". lock ()"), "{Locked}");

	assert!(Locked.contains(". into_inner ()"), "{Locked}");

	let Since = Expand("Since(SystemTime::now())");

	assert!(Since.contains("UNIX_EPOCH"), "{Since}");

	assert!(Since.contains(". as_secs ()"), "{Since}");

	let Parented = Expand("Parented(Store)");

	assert!(Parented.contains(". parent () . and_then ("), "{Parented}");

	let Try = Expand("Try(Inner.begin_write())");

	assert!(Try.contains(". map_err ("), "{Try}");

	assert!(Try.contains("format ! (\"{Each}\")"), "{Try}");

	let Keyed = Expand("Keyed(At)");

	assert!(Keyed.contains(". filter_map ("), "{Keyed}");

	assert!(Keyed.contains("Key . value ()"), "{Keyed}");

	let Spanned = Expand(
		r#"Spanned(serde_json::from_slice(Bytes), "diagnostic `{}`: {}", Key)"#,
	);

	assert!(Spanned.contains("format !"), "{Spanned}");
}

#[test]
fn a_pipe_of_atoms_equals_the_shape() {
	let Piped =
		Expand_Pipeline(r#"Param |> Key("commandId") |> Texted |> Or("")"#);

	let Named = Expand(r#"Texted(Param, "commandId", "")"#);

	assert_eq!(Piped, Named);
}

#[test]
fn every_shape_has_a_stable_number() {
	let mut ID_List:Vec<u16> = Shape.iter().map(|Each| Each.ID).collect();

	ID_List.sort();

	assert_eq!(ID_List, (1..=23).collect::<Vec<u16>>());
}

#[test]
fn every_atom_is_a_single_step() {
	let Name:Vec<&str> = Atom.iter().map(|Each| Each.Name).collect();

	assert!(Name.contains(&"Key"));

	assert!(Name.contains(&"Texted"));

	assert!(Name.contains(&"Genic"));

	assert!(Name.contains(&"Ok"));

	assert!(Name.contains(&"Context"));

	assert_eq!(Name.len(), 27);
}

#[test]
fn an_unknown_shape_is_refused_by_name() {
	let Call = syn::parse_str::<Call>("Missing(Value)").expect("parses");

	assert!(Shape.iter().all(|Each| Each.Name != Call.Name.to_string()));
}

#[test]
fn a_wrong_argument_count_is_refused() {
	let Call =
		syn::parse_str::<Call>(r#"Texted(Param, "key")"#).expect("parses");

	let Why = Texted(&Call).expect_err("refused");

	assert!(Why.contains("expects 3 arguments, got 2"), "{Why}");
}

#[test]
fn an_unknown_atom_in_a_pipe_is_refused() {
	let Why =
		crate::Expand::Pipe::Fn(&"Param |> Missing()".parse::<Stream>().unwrap())
			.expect_err("refused");

	assert!(
		Why.to_string().contains("unknown atom or shape `Missing`"),
		"{Why}"
	);
}

#[test]
fn a_shape_step_in_a_call_pipe_equals_the_shape() {
	let Piped = Expand_Pipeline(r#"Param |> Texted("commandId", "")"#);

	let Named = Expand(r#"Texted(Param, "commandId", "")"#);

	assert_eq!(Piped, Named);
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

		// Parse returns Ok or Err, never unwinds; an emitter returns Ok or
		// Err, never unwinds.
		if let Ok(Call) = syn::parse_str::<Call>(&Source) {
			let Name = Call.Name.to_string();

			if let Some(Found) = Shape.iter().find(|Each| Each.Name == Name) {
				let _ = (Found.Emit)(&Call);
			}
		}

		if let Ok(Stream_) = Source.parse::<Stream>() {
			let _ = crate::Expand::Pipe::Fn(&Stream_);
		}
	}
}

#[test]
fn deep_nesting_is_refused_not_fatal() {
	let Deep = format!("Texted({}x{}", "(".repeat(300), ")".repeat(300));

	// Either syn refuses the recursion or parses it; both are results.
	let _ = syn::parse_str::<Call>(&Deep);

	let Unclosed = "Texted(".repeat(300);

	let _ = syn::parse_str::<Call>(&Unclosed);
}

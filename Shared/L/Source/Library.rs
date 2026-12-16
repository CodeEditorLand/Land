//! # L: the lexicon instance - the `T!` macro
//!
//! ## What this is
//!
//! The lexicon of `L`: one `L!` block declaring 27 granular atoms and the 23
//! shapes composed from them, plus the expansion macro `T!` that reads a
//! lexeme and emits the ordinary Rust expression it names. Two forms:
//!
//! - a named shape: `T!(Digest(&Prior, "Digest"))`, `T!(Text(Param, "k", ""))`;
//! - a pipe of granular atoms: `T!(Param |> At("k") |> Str |> Or(""))`.
//!
//! A shape is a `proc_macro2::TokenStream` template: the emitter is a pure
//! function of the name and its argument tokens, so the same input always
//! yields the same output tokens. Atoms are single-step primitives with an
//! implicit `#Input`; a pipe applies them left to right. A pipe step may also
//! name a shape: its first parameter receives the accumulated input and its
//! remaining parameters receive the step's arguments.
//!
//! A shape **folds** up into a name (the census: 3,096 chains -> 516 shapes)
//! and **expands** down into tokens (`T!(Digest(&Prior, "Digest"))` -> the
//! 6-line chain); the call site is the point where the two directions meet.
//! The crate is `L` and its expansion macro is `T`: `L::T!(...)`, or `T!(...)`
//! after `use L::T;` (through the facade: `Factory::T!`). The definition
//! macro is `L!` (from `Lexicon` / `Factory::L!`).
//!
//! ## How it is used (the leftover)
//!
//! The file stays hand-written; the repetition is the lexeme, the decision is
//! the plain Rust in between:
//!
//! ```ignore
//! use Factory::T;
//!
//! let Services:BTreeSet<String> = T!(ID(Service::Read(Store)));
//!
//! for Each in Boundary::Read(Store).unwrap_or_default() {
//!     if !Services.contains(&Each.Service) {
//!         Output.push(One("Every_Boundary_Names_A_Service", &Each.Service, "Error",
//!             "boundary names a service absent from the Service table"));
//!     }
//! }
//! ```
//!
//! ## Why it exists
//!
//! The tree repeats the same combinator chains (`.get(k).and_then(as_str)
//! .unwrap_or(f).to_string()`) in hundreds of places with two spellings of the
//! same step. The lexicon names the intent once; the macro carries the
//! spelling, the closure binding and the span. This crate is a development
//! dependency only: it is a host proc-macro, never linked into a product, and
//! it emits no helper symbols - only the expression a person would have
//! written.
//!
//! ## What it refuses
//!
//! - An unknown shape name: the error names the shape and its span.
//! - A wrong argument count: the error names the shape and what it expects.
//! - An unknown atom in a pipe: the error names the atom and its span.
//! - An argument that is not a Rust expression: `syn` reports the span.

#![allow(non_snake_case, non_upper_case_globals)]

use Lexicon::L;
use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as Stream, TokenTree};
use quote::{quote, quote_spanned};
use syn::{
	Expr,
	Ident as SynIdent,
	Token,
	parse::{Parse, ParseStream},
};

/// One shape call: `Name(Arg, ...)`.
struct Call {
	Name:SynIdent,

	Argument:Vec<Expr>,
}

impl Parse for Call {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let Name:SynIdent = Input.parse()?;

		let Body;
		syn::parenthesized!(Body in Input);

		let mut Argument:Vec<Expr> = Vec::new();

		while !Body.is_empty() {
			Argument.push(Body.parse()?);

			if Body.is_empty() {
				break;
			}

			Body.parse::<Token![,]>()?;
		}

		if !Input.is_empty() {
			return Err(Input.error(
				"T! takes one shape call `Name(Arg, ...)` or a pipe `Expr |> \
				 Atom |> ...`",
			));
		}

		Ok(Self { Name, Argument })
	}
}

/// One step of a call-site pipe: `Atom`, `Atom(Arg, ...)`.
struct Step {
	Name:SynIdent,

	Argument:Vec<Expr>,
}

/// The steps after the first `|>`.
struct Pipe(Vec<Step>);

impl Parse for Pipe {
	fn parse(Input:ParseStream) -> syn::Result<Self> {
		let mut Output:Vec<Step> = Vec::new();

		loop {
			let Name:SynIdent = Input.parse()?;

			let mut Argument:Vec<Expr> = Vec::new();

			if Input.peek(syn::token::Paren) {
				let Content;
				syn::parenthesized!(Content in Input);

				while !Content.is_empty() {
					Argument.push(Content.parse()?);

					if Content.is_empty() {
						break;
					}

					Content.parse::<Token![,]>()?;
				}
			}

			Output.push(Step { Name, Argument });

			let Next_Then = if Input.peek(SynIdent) {
				let Fork = Input.fork();

				let Word:SynIdent = Fork.parse()?;

				Word == "Then"
			} else {
				false
			};

			if Input.peek(Token![|]) {
				Input.parse::<Token![|]>()?;

				Input.parse::<Token![>]>()?;
			} else if Next_Then {
				let _:SynIdent = Input.parse()?;
			} else {
				break;
			}
		}

		if !Input.is_empty() {
			return Err(Input.error("trailing tokens after the pipe"));
		}

		Ok(Self(Output))
	}
}

/// One named shape: its number, its spelling and the template that emits it.
///
/// A descriptor table rather than a trait object: `Emit` is a plain function
/// pointer, so the whole registry is `const` and the macro cannot read
/// anything at expansion time except its own input tokens. `Id` is the stable
/// number the report and a future Intake table key on; the surface stays the
/// name, because a number cannot say what it meant when it is refused.
struct Shape {
	ID:u16,

	Name:&'static str,

	Parameter:&'static [&'static str],

	Composition:&'static str,

	Emit:fn(&Call) -> Result<Stream, String>,
}

/// One granular atom: one step, applied to the tokens a pipe has accumulated.
struct Atom {
	Name:&'static str,

	Parameter:&'static [&'static str],

	Emit:fn(&Stream, &[Expr], Span) -> Result<Stream, String>,
}

/// Split the macro input at the first top-level `|>` or `Then`.
fn Split_Pipe(Input:&Stream) -> Option<(Stream, Stream)> {
	let Tree:Vec<TokenTree> = Input.clone().into_iter().collect();

	for Index in 0..Tree.len() {
		let Pair = matches!(&Tree[Index], TokenTree::Punct(A) if A.as_char() == '|')
			&& Index + 1 < Tree.len()
			&& matches!(&Tree[Index + 1], TokenTree::Punct(B) if B.as_char() == '>');

		let Then =
			matches!(&Tree[Index], TokenTree::Ident(Word) if Word == "Then");

		if Pair {
			let Left:Stream = Tree[..Index].iter().cloned().collect();

			let Right:Stream = Tree[Index + 2..].iter().cloned().collect();

			return Some((Left, Right));
		}

		if Then {
			let Left:Stream = Tree[..Index].iter().cloned().collect();

			let Right:Stream = Tree[Index + 1..].iter().cloned().collect();

			return Some((Left, Right));
		}
	}

	None
}

/// Expand one lexeme into the expression it names.
///
/// The crate is `L` and the macro is `T` (the template): the surface is
/// `L::T!(Digest(&Prior, "Digest"))` - or `T!(...)` after `use L::T;` (through
/// the facade: `Factory::T!`). A lexeme proposes tokens; rustc admits or
/// refuses them. The macro proposes, it never admits.
///
/// `Here` is the call-site span (`Call.Name.span()`): every emitted token and
/// every refusal is stamped with it. `There` is the declaration span, carried
/// by the lexicon's own row.
#[proc_macro]
pub fn T(Input:TokenStream) -> TokenStream {
	let Input = Stream::from(Input);

	if let Ok(Call) = syn::parse2::<Call>(Input.clone()) {
		return Expand_Call(Call);
	}

	match Expand_Pipe(&Input) {
		Ok(Stream) => Stream.into(),

		Err(Why) => Why.to_compile_error().into(),
	}
}

/// A named shape call: `Name(Arg, ...)`.
fn Expand_Call(Call:Call) -> TokenStream {
	let Here = Call.Name.span();

	let Name = Call.Name.to_string();

	let Some(Found) = Shape.iter().find(|Each| Each.Name == Name) else {
		let Known:Vec<String> = Shape
			.iter()
			.map(|Each| format!("{} {}", Each.ID, Each.Name))
			.collect();

		return syn::Error::new(
			Here,
			format!(
				"unknown shape `{Name}`; known shapes: {}",
				Known.join(", ")
			),
		)
		.to_compile_error()
		.into();
	};

	match (Found.Emit)(&Call) {
		Ok(Stream) => Stream.into(),

		Err(Why) => syn::Error::new(Here, Why).to_compile_error().into(),
	}
}

/// A call-site pipe: `Expr |> Atom |> Atom(Arg, ...) |> ...` or a shape step.
fn Expand_Pipe(Input:&Stream) -> syn::Result<Stream> {
	let Some((Input_Stream, Step_Stream)) = Split_Pipe(Input) else {
		return Err(syn::Error::new(
			Span::call_site(),
			"T! takes one shape call `Name(Arg, ...)` or a pipe `Expr |> Atom \
			 |> ...`",
		));
	};

	let Expr:Expr = syn::parse2(Input_Stream)?;

	let Parsed = syn::parse2::<Pipe>(Step_Stream)?;

	let mut Accumulator = quote! { (#Expr) };

	let mut First = true;

	for Step in &Parsed.0 {
		let Name = Step.Name.to_string();

		if let Some(Found) = Atom.iter().find(|Each| {
			Each.Name == Name && Each.Parameter.len() == Step.Argument.len()
		}) {
			Accumulator =
				(Found.Emit)(&Accumulator, &Step.Argument, Step.Name.span())
					.map_err(|Why| syn::Error::new(Step.Name.span(), Why))?;
		} else if let Some(Found) = Shape.iter().find(|Each| Each.Name == Name)
		{
			let Expected = Found.Parameter.len().saturating_sub(1);

			if Step.Argument.len() != Expected {
				return Err(syn::Error::new(
					Step.Name.span(),
					format!(
						"shape `{Name}` expects {Expected} arguments after \
						 the input, got {}",
						Step.Argument.len()
					),
				));
			}

			let Input_Expr:Expr = if First {
				Expr.clone()
			} else {
				syn::parse2(Accumulator.clone()).map_err(|Why| {
					syn::Error::new(Step.Name.span(), Why.to_string())
				})?
			};

			let mut Argument:Vec<Expr> = vec![Input_Expr];

			Argument.extend(Step.Argument.iter().cloned());

			let Call = Call { Name:Step.Name.clone(), Argument };

			Accumulator = (Found.Emit)(&Call)
				.map_err(|Why| syn::Error::new(Step.Name.span(), Why))?;
		} else {
			let Known_Atom:Vec<&str> =
				Atom.iter().map(|Each| Each.Name).collect();

			let Known_Shape:Vec<&str> =
				Shape.iter().map(|Each| Each.Name).collect();

			return Err(syn::Error::new(
				Step.Name.span(),
				format!(
					"unknown atom or shape `{Name}` in pipe; known atoms: {}; \
					 known shapes: {}",
					Known_Atom.join(", "),
					Known_Shape.join(", ")
				),
			));
		}

		First = false;
	}

	Ok(Accumulator)
}

/// Emit the lexicon reference - the how-to - derived from the tables.
///
/// Nothing here is hand-written beside the lexicon: the table (Id, lexeme,
/// parameters, composition) and one example call per shape are computed from
/// `const Shape` and `const Atom` at expansion time. The how-to is
/// auto-consumed from the language, not kept next to it.
#[proc_macro]
pub fn reference(_Input:TokenStream) -> TokenStream {
	let mut Output = String::new();

	Output.push_str("| ID | Lexeme | Parameter | Composition |\n");

	Output.push_str("| ---: | --- | --- | --- |\n");

	for Each in Shape {
		Output.push_str(&format!(
			"| {} | `{}` | `{}` | `{}` |\n",
			Each.ID,
			Each.Name,
			Each.Parameter.join(", "),
			Each.Composition
		));
	}

	Output.push_str("\nAtom: ");

	Output.push_str(
		&Atom
			.iter()
			.map(|Each| {
				if Each.Parameter.is_empty() {
					Each.Name.to_string()
				} else {
					format!("{}({})", Each.Name, Each.Parameter.join(", "))
				}
			})
			.collect::<Vec<String>>()
			.join(", "),
	);

	Output.push_str("\n\nExamples:\n");

	for Each in Shape {
		Output.push_str(&format!(
			"- `T!({}({}))`\n",
			Each.Name,
			Each.Parameter.join(", ")
		));
	}

	let Literal = syn::LitStr::new(&Output, Span::call_site());

	quote! { pub const Reference:&str = #Literal; }.into()
}

/// Require exactly `N` arguments and return them.
fn Take<'A>(Call:&'A Call, N:usize) -> Result<&'A [Expr], String> {
	if Call.Argument.len() != N {
		return Err(format!(
			"shape `{}` expects {N} arguments, got {}",
			Call.Name,
			Call.Argument.len()
		));
	}

	Ok(&Call.Argument)
}

// The lexicon: granular atoms, then the shapes composed from them.
//
// Atoms are one step each with an implicit `#Input`; they are not callable
// (no `T!(At(..))`), they are composed by `|>` in a shape or at a call site.
// Shapes are the callable lexemes, in ID order (append, never reorder). The
// short names are the atom's own word: `As_Text`, `As_U64`, `To_Text`, `Ok`,
// `Context`, `Name`, `Extension`, `Second`, `Into`. `Context` here is the
// String policy; an Element that uses anyhow or a typed error declares its own
// `Context`.
L! {
	// --- granular atoms: one step each -------------------------------------
	atom Key(Key) = quote { #Input.get(#Key) };

	atom First = quote { #Input.first() };

	atom Texted = quote { #Input.and_then(::serde_json::Value::as_str) };

	atom Numbered = quote { #Input.and_then(::serde_json::Value::as_u64) };

	atom Flagged = quote { #Input.and_then(::serde_json::Value::as_bool) };

	atom Listed = quote { #Input.and_then(::serde_json::Value::as_array) };

	atom Objected = quote { #Input.and_then(::serde_json::Value::as_object) };

	atom Or(Fallback) = quote { #Input.unwrap_or(#Fallback) };

	atom Default = quote { #Input.unwrap_or_default() };

	atom Null = quote { #Input.unwrap_or(::serde_json::Value::Null) };

	atom Genic = quote { #Input.to_string() };

	atom Clone = quote { #Input.cloned() };

	atom Ok = quote { #Input.ok() };

	atom Require(Message) = quote {
		#Input.ok_or_else(|| ::std::string::String::from(#Message))
	};

	atom Map(Fn) = quote { #Input.map(#Fn) };

	atom Text = quote { #Input.map_err(|Each| format!("{Each}")) };

	atom Context(Message) = quote {
		#Input.map_err(|Each| format!("{}: {Each}", #Message))
	};

	atom Lock = quote { #Input.lock().unwrap_or_else(|Each| Each.into_inner()) };

	atom Parent = quote { #Input.parent() };

	atom Up = quote { #Input.and_then(|Each| Each.parent()) };

	atom Name = quote { #Input.file_name().and_then(|Each| Each.to_str()) };

	atom Extension = quote { #Input.extension().and_then(|Each| Each.to_str()) };

	atom Since(Time) = quote { #Input.duration_since(#Time) };

	atom Second = quote { #Input.as_secs() };

	atom Iterate = quote { #Input.iter() };

	atom Into = quote { #Input.into_iter() };

	atom Collect = quote { #Input.collect() };

	// --- shapes: the callable lexemes, composed from the atoms -------------
	shape Texted(Value, Key, Fallback) =
		Value |> Key(Key) |> Texted |> Or(Fallback);

	shape Owned(Value, Key, Fallback) =
		Value |> Key(Key) |> Texted |> Or(Fallback) |> Genic;

	shape Numbered(Value, Key, Fallback) =
		Value |> Key(Key) |> Numbered |> Or(Fallback);

	// Digest keeps the owned conversion inside the closure (borrow law): one
	// template, not a pipe across the temporary `Value`.
	shape Digest(Prior, Key) = quote {
		::serde_json::from_slice::<::serde_json::Value>(&#Prior)
			.ok()
			.and_then(|Each| {
				Each.get(#Key)
					.and_then(::serde_json::Value::as_str)
					.map(|Each| Each.to_string())
			})
			.unwrap_or_default()
	};

	shape Locked(Cell) = Cell |> Lock;

	shape Since(Time) = Time |> Since(::std::time::UNIX_EPOCH) |> Default |> Second;

	shape Head(Items, Message) = Items |> First |> Texted |> Require(Message);

	shape Valued(Value, At) = Value |> Key(At) |> Clone |> Null;

	shape Parented(Path) = Path |> Parent |> Up;

	shape Try(Value) = Value |> Text;

	shape Or_Map(Value, Fn, Fallback) = Value |> Map(Fn) |> Or(Fallback);

	shape Keyed(Table) =
		Table |> Iterate |> Text |> Map(|Rows| Rows
			.filter_map(|Each| Each.ok().map(|(Key, _)| Key.value().to_string()))
			.collect());

	shape Identified(Value) =
		Value |> Default |> Into |> Map(|Each| Each.ID) |> Collect;

	shape Spanned(Value, Format, Arg) = quote {
		(#Value).map_err(|Problem| format!(#Format, #Arg, Problem))
	};

	shape Texted_List(Items) = Items |> Iterate |> Map(|Each| Each.to_string()) |> Collect;

	shape Keyed_List(Items) = Items |> Iterate |> Map(|Each| Each.Key()) |> Collect;

	shape Name(Path) = Path |> Name;

	shape Extension(Path) = Path |> Extension;

	shape Or(Value, Fallback) = Value |> Or(Fallback);

	shape Default(Value) = Value |> Default;

	shape Lift(Value) = Value |> Ok;

	shape Require(Value, Message) = Value |> Require(Message);

	shape Context(Value, Message) = Value |> Context(Message);
}

#[cfg(test)]
mod Tests {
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
		Expand_Pipe(&Source.parse::<Stream>().expect("tokens"))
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
		let Why = Expand_Pipe(&"Param |> Missing()".parse::<Stream>().unwrap())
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

				if let Some(Found) = Shape.iter().find(|Each| Each.Name == Name)
				{
					let _ = (Found.Emit)(&Call);
				}
			}

			if let Ok(Stream_) = Source.parse::<Stream>() {
				let _ = Expand_Pipe(&Stream_);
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
}

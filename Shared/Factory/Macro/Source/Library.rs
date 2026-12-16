//! # Factory: the Factory of L - the expansion macro `T!`
//!
//! ## What this is
//!
//! The lexicon instance of `L`: one `L!` block declaring 27 granular atoms
//! and the 23 shapes composed from them, plus the expansion macro `T!` that
//! reads a lexeme and emits the ordinary Rust expression it names, and
//! `reference!` that derives the how-to from the tables. Two call forms:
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
//! The expansion macro is `Factory::T!`; the definition macro is
//! `Lexicon::L!` (there is no re-export facade: ARRT addresses the crate
//! directly).
//!
//! ## How it is used (the leftover)
//!
//! The file stays hand-written; the repetition is the lexeme, the decision is
//! the plain Rust in between:
//!
//! ```ignore
//! use Factory::T;
//!
//! let Services:BTreeSet<String> = T!(Identified(Service::Read(Store)));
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
use proc_macro2::{Span, TokenStream as Stream};
use quote::{quote, quote_spanned};
use syn::Expr;

use crate::{
	Descriptor::{Atom::Atom, Shape::Shape},
	Invocation::Call,
	Take::Fn as Take,
};

mod Descriptor;

mod Expand;

mod Invocation;

mod Local;

mod Pipe;

mod SplitPipe;

mod Take;

#[cfg(test)]
mod Test;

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

/// Expand one local lexeme call `Local!(V, Name(...))` against the crate's
/// local `L! { local V ... }` block.
#[proc_macro]
pub fn Local(Input:TokenStream) -> TokenStream { Local::Fn(Input) }

/// Expand one lexeme into the expression it names.
///
/// `Here` is the call-site span (`Call.Name.span()`): every emitted token and
/// every refusal is stamped with it. `There` is the declaration span, carried
/// by the lexicon's own row.
#[proc_macro]
pub fn T(Input:TokenStream) -> TokenStream {
	let Input = Stream::from(Input);

	let Output = Global_Table()
		.and_then(|Table| Table.Expand(&LexiconCore::Piece::From_Stream(Input)));

	match Output {
		Ok(Output) => LexiconCore::Piece::To_Stream(&Output).into(),

		Err(Why) => {
			let Literal = proc_macro2::Literal::string(&Why);

			quote! { compile_error!(#Literal) }.into()
		},
	}
}

/// Compile the shared lexicon from its definition file.
fn Global_Table() -> Result<LexiconCore::Table::Table, String> {
	LexiconCore::Compile::Fn(include_str!("../../Source/Definition.rs"))
}

/// Emit the lexicon reference - the how-to - derived from the tables.
///
/// Nothing here is hand-written beside the lexicon: the table (ID, lexeme,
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

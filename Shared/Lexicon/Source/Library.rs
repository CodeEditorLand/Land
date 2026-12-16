//! # Lexicon: the definition compiler for the shape language
//!
//! ## What this is
//!
//! `L!` - the lexicon language: granular atoms and the shapes composed from
//! them, in one block:
//!
//! ```ignore
//! L! {
//!     atom Key(Key) = quote { #Input.get(#Key) };
//!     atom Texted = quote { #Input.and_then(::serde_json::Value::as_str) };
//!     atom Or(Fallback) = quote { #Input.unwrap_or(#Fallback) };
//!
//!     shape Texted(Value, Key, Fallback) = Value |> Key(Key) |> Texted |> Or(Fallback);
//!
//!     shape Digest(Prior, Key) = quote {
//!         ::serde_json::from_slice::<::serde_json::Value>(&#Prior)
//!             .ok()
//!             .and_then(|Each| Each.get(#Key).and_then(::serde_json::Value::as_str).map(|Each| Each.to_string()))
//!             .unwrap_or_default()
//!     };
//! }
//! ```
//!
//! `atom` declares a single-step template with an implicit `#Input` hole; it is
//! not callable, it is composed. `shape` declares a callable lexeme: either a
//! `quote { ... }` template or a pipe of atoms and shapes, `Value |> At(Key) |>
//! As_Str`, where the first step is a parameter and each later step receives
//! the previous tokens as `#Input`. A pipe argument that names a shape
//! parameter is passed as a hole (`#Key`); any other argument (a literal, a
//! path, a closure) passes through as written.
//!
//! A pipe step resolves as an atom first, then as a shape: a shape step binds
//! its first parameter to the accumulated input and its remaining parameters
//! to the step's arguments, so shapes fold into shapes recursively until the
//! final shape. A cycle is refused with its path; a fold deeper than 64 is
//! refused.
//!
//! `L! { local atom ...; shape ...; }` is the local form: no tables, no
//! emitters, just `macro_rules! T` with one arm per shape, so a crate can
//! declare its own lexemes without touching the shared lexicon. A crate that
//! also uses the shared `Factory::T!` names its local macro:
//! `L! { local V atom ...; shape ...; }` emits `macro_rules! V`.
//!
//! Each `shape` becomes its emitter function and its descriptor row, with `ID`
//! assigned in declaration order. The generated `quote_spanned!` wrapper owns
//! the arity check, the span and the interpolation of `#Param`.
//!
//! ## Why it exists
//!
//! A proc macro cannot be invoked in the crate that defines it, so the
//! definition compiler lives in its own host crate, below `Factory`. It is a
//! build-time tool for the library author, not part of the call surface.
//!
//! ## What it refuses
//!
//! - An item that is not `atom Name(..) = quote { .. };` or `shape Name(..) =
//!   quote { .. } | pipe;`.
//! - A pipe whose first step is not a parameter, or that names an unknown atom
//!   or shape.
//! - An atom or shape step with the wrong number of arguments.
//! - A shape that folds into itself (the error names the cycle path), or a fold
//!   deeper than 64.
//! - Any trailing tokens after the last item.

#![allow(non_snake_case, non_upper_case_globals)]

use proc_macro::TokenStream;

mod Argument;

mod Block;

mod Declaration;

mod Dollarize;

mod Folder;

mod Global;

mod Hole;

mod Local;

mod Split;

mod StripParen;

mod Substitute;

#[cfg(test)]
mod Test;

/// The lexicon language: `atom` items (composed, not callable) and `shape`
/// items (callable, in `ID` order), or the `local` form.
///
/// The global form generates `fn Name(Call:&Call) -> Result<Stream, String>`
/// for each shape and `const Shape:&[Shape]`; the invocation site must have
/// `Call`, `Shape`, `Take`, `Stream` and `quote_spanned!` in scope. The local
/// form emits only `macro_rules! T`.
#[proc_macro]
pub fn L(Input:TokenStream) -> TokenStream {
	let Parsed = match syn::parse::<Block::Block>(Input) {
		Ok(Each) => Each,

		Err(Why) => return Why.to_compile_error().into(),
	};

	if Parsed.Local {
		return Local::Fn(Parsed.Entry, Parsed.Name).into();
	}

	Global::Fn(Parsed.Entry).into()
}

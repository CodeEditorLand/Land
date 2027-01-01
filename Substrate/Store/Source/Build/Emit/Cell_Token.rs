//! # LibraryStore::Build::Emit::Cell_Token: one registry cell as a Rust literal token

/// One registry cell as a Rust literal token: strings as string literals,
/// numbers unsuffixed and booleans as `true`/`false`.
pub trait EmitCell_Token {

	fn Cell_Token(&self) -> TokenStream;

	/// The Rust type of one packed column cell.
	fn Cell_Type(&self) -> &'static str;

	/// The neutral default value token for one packed column.
	fn Cell_Default(&self) -> &'static str;
}

pub mod ImplString;

pub mod ImplBool;

pub mod ImplUsize;

pub mod ImplU64;

pub mod ImplU32;

use super::*;

//! # LibraryStore::Build::Emit::Cell_Token: one registry cell as a Rust literal token

/// One registry cell as a Rust literal token: strings as string literals,
/// numbers unsuffixed and booleans as `true`/`false`.
pub trait Trait {

	fn Cell_Token(&self) -> TokenStream;
}

pub mod ImplString;

pub mod ImplBool;

pub mod ImplUsize;

pub mod ImplU64;

pub mod ImplU32;

use super::*;

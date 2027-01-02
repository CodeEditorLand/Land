//! # LibraryStore::Build::Freeze::Platform_Rows: emit the Platform Freeze rows for one variant
//!
//! ## Contract
//!
//! - `Fn(Root, Variant, Env) -> Result<Vec<Freeze>, String>`: the Freeze
//!   consumer leaf; delegates to `Platform::Rows::Fn` so the row derivation has
//!   one owner (`Platform`) and one certificate domain
//!   (`Platform::Derivation::PlatformFreeze`).
//! - `MUST NOT` hold a flag list of its own: every flag name, value and
//!   derivation label comes from `Platform::Source`/`Platform::Values`.
//!
//! ## Limits
//!
//! - Kept as a thin named seam because `Derive.rs` and the `Freeze` contract
//!   refer to `Platform_Rows`; the logic lives in `Platform`.

/// Emit the Platform Freeze rows for one variant.
///
/// # Errors
///
/// Returns the derivation error when a present `platform.ts` no longer
/// exports a core flag.
pub(super) fn Fn(
	Root: Option<&std::path::Path>,

	Variant: &str,

	Envs: &[crate::Runtime::Env::Type],
) -> Result<Vec<Type>, String> {
	super::Platform::Rows::Fn(Root, Variant, Envs)
}

use super::*;

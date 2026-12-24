//! # LibraryStore::Inventory::Provider::Defaults_Decl

use super::*;

/// `Provider::Defaults()` is empty: the provider rows are derived by
/// `Maintain::Derive::Provider` from `Common::Route::Swallow`, and `Store`
/// cannot depend on `Common` or `Maintain`.
pub(super) fn Fn() -> Vec<Type> { Vec::new() }

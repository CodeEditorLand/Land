//! # Hosted::Certificate::Resolver: the one row-digest resolver contract for certificate rows
//!
//! ## Contract
//!
//! - `Resolver::Resolve(&self, Row, Root) -> Option<Result<(String, u64), String>>`:
//!   answers digest rows whose convention is owned by the generator
//!   (`Some(Ok((SHA256, Bytes)))`), reports a custom row that cannot be
//!   computed (`Some(Err(message))`), or returns `None` so the canonical
//!   `Hosted::Digest::Tree` verifier handles the row.
//! - `Resolver::Resolve_Row(&self, Certificate, Row, Root)`: the
//!   certificate-context form; defaults to `Resolve` for domain adapters whose
//!   rows do not depend on the certificate (for example composite `Glob` rows
//!   owned by one domain).
//! - `Resolver::Owns_Globs(&self, Certificate) -> bool`: whether this resolver
//!   owns composite `Glob` rows for `Certificate`; such rows resolve only
//!   through `Resolve_Row` and never through the canonical glob digest.
//! - `Fn_Resolver<F>(F)`: closure adapter implementing `Resolver` for
//!   `F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync`
//!   so existing closure-taking `Fresh::With`/`Current_Section_Root::Fn`/Drift
//!   signatures remain thin views over the trait.
//! - `Current_Only`: the resolver with no custom rows; every row falls through
//!   to the canonical verifier.
//! - `MUST` be `Sync`: resolvers are shared across the bounded parallel row
//!   verification pools.
//!
//! ## Limits
//!
//! - Resolution only; row classification, state folding and freshness finding
//!   mapping stay with `Row_State`, `Current_Section_Root` and `Fresh`.

use std::path::Path;

use super::DigestRow;

/// Resolve one certificate digest row under `Root`; `None` falls through to the
/// canonical `Hosted::Digest::Tree` verifier.
pub trait Resolver: Sync {
	/// Resolve one digest row whose convention this resolver owns.
	fn Resolve(
		&self,

		Row: &DigestRow,

		Root: &Path,
	) -> Option<Result<(String, u64), String>>;

	/// Resolve one certificate row with its certificate context; defaults to
	/// `Resolve`.
	fn Resolve_Row(
		&self,

		_Certificate: &crate::Derivation::Certificate,

		Row: &DigestRow,

		Root: &Path,
	) -> Option<Result<(String, u64), String>> {
		self.Resolve(Row, Root)
	}

	/// Whether this resolver owns composite `Glob` rows for `Certificate`.
	fn Owns_Globs(&self, _Certificate: &crate::Derivation::Certificate) -> bool {
		false
	}
}

/// Closure adapter keeping closure-taking resolver APIs as thin views over
/// `Resolver`.
pub struct Fn_Resolver<F>(pub F);

impl<F> Resolver for Fn_Resolver<F>
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync, {
	fn Resolve(
		&self,

		Row: &DigestRow,

		Root: &Path,
	) -> Option<Result<(String, u64), String>> {
		(self.0)(Row, Root)
	}
}

/// The resolver with no custom rows: every row falls through to the canonical
/// verifier.
pub struct Current_Only;

impl Resolver for Current_Only {
	fn Resolve(
		&self,

		_Row: &DigestRow,

		_Root: &Path,
	) -> Option<Result<(String, u64), String>> {
		None
	}
}

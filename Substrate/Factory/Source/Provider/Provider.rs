//! # Factory::Provider::Provider: the build-time value source contract
//!
//! ## Contract
//!
//! - `ProviderProvider`: a build-time source of named token values. A provider MUST
//!   resolve a key to token pieces via `Resolve` and report watched paths via
//!   `Watch`; Factory calls it while expanding declarations and reports paths
//!   through `Build`.
//! - An unknown key MUST return `Ok(None)` and expansion MUST refuse the `Bind`
//!   by key name; a provider error MUST be returned unchanged naming the key.
//!
//! ## Limits
//!
//! - Factory is domain-neutral; no consumer concept named here.
//! - One extension point for build-time values.

/// A build-time source of named token values.
pub trait ProviderProvider {

	/// Resolve one key to token pieces; `Ok(None)` means the key is unknown.
	fn Resolve(&self, Key:&str) -> Result<Option<Vec<Piece>>, String> {
		let _ = Key;

		Ok(None)
	}

	/// Paths that should trigger a rebuild when they change.
	fn Watch(&self) -> Vec<String> { Vec::new() }
}

use Lexical::Lexeme::Piece::LexemePiece as Piece;

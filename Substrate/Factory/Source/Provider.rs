//! # Factory::Provider: generic build-time value source
//!
//! ## Contract
//!
//! - A provider MUST resolve a key to token pieces via `Resolve` and report
//!   watched paths via `Watch`; Factory calls it while expanding declarations
//!   and reports paths through `Build`.
//! - An unknown key MUST return `Ok(None)` and expansion MUST refuse the `Bind`
//!   by key name; a provider error MUST be returned unchanged naming the key.
//!
//! ## Limits
//!
//! - Factory is domain-neutral; no consumer concept named here.
//! - One extension point for build-time values.

use Lexical::Piece::Piece;

/// A build-time source of named token values.
pub trait Provider {

	/// Resolve one key to token pieces; `Ok(None)` means the key is unknown.
	fn Resolve(&self, Key:&str) -> Result<Option<Vec<Piece>>, String> {
		let _ = Key;

		Ok(None)
	}

	/// Paths that should trigger a rebuild when they change.
	fn Watch(&self) -> Vec<String> { Vec::new() }
}

/// A provider with no values; used by callers that need no build-time source.
pub struct Empty;

impl Provider for Empty {}

//! # Factory::Provider: generic build-time value source
//!
//! ## What this is
//!
//! The one extension point a project implements when its declarations need
//! values that are not known until build time: a key resolves to token pieces
//! and a set of watched paths tells Cargo when to rerun.
//!
//! ## Why it exists
//!
//! Factory itself is domain-neutral. A consumer (a database, a feature-flag
//! system, a configuration file, a generator) supplies the values; Factory
//! only calls `Resolve` while expanding declarations and reports `Watch` paths
//! through `Build`. No consumer concept is named here.
//!
//! ## What it refuses
//!
//! - An unknown key: `Resolve` returns `Ok(None)` and expansion refuses the
//!   `Bind` with the key name.
//! - A provider error: returned to the caller unchanged, naming the key.

use Lexicon::Piece::Piece;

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

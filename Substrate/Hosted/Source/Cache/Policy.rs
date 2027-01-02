//! # Hosted::Cache::Policy: session and retention policy for one cache root
//!
//! ## Contract
//!
//! - `Retention::Persistent`: entries survive until age, entry or byte limits
//!   evict them.
//! - `Retention::Session(ID)`: entries are stamped with `ID`; `Collect` removes
//!   unleased entries whose session marker is gone and `Manager::Close_Session`
//!   removes the marker then collects.
//! - `CachePolicyRow` carries the shared `Limits` (lock wait/stale, temp grace,
//!   entry, age and byte caps), the `Retention` mode and `Lease_Ttl`.
//! - `Persistent()` / `Session(ID)`: default policy constructors; `With_Limits`
//!   and `With_Lease_Ttl` refine it.
//!
//! ## Limits
//!
//! - Limits come from the caller (`Limits::Limits::From_Env` for environment-driven
//!   caches); zero entry/byte caps disable that cap.
//! - Session identifiers must satisfy `Key::Valid_Identifier`.

use std::time::Duration;

use super::{Key, Limits::Limits};

/// How long entries written through one manager live.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Retention {
	/// Entries live until a cap or age evicts them.
	Persistent,

	/// Entries belong to one session marker and die with it.
	Session(String),
}

/// Complete policy for one managed cache root.
#[derive(Clone, Debug)]
pub struct CachePolicyRow {
	/// Shared lock, temp grace and growth limits.
	pub Limits: Limits,

	/// Session or persistent retention.
	pub Retention: Retention,

	/// How long an advisory lease stays active without refresh.
	pub Lease_Ttl: Duration,
}

impl Default for CachePolicyRow {
	fn default() -> Self { Self::Persistent() }
}

impl CachePolicyRow {
	/// Persistent retention with default limits.
	pub fn Persistent() -> Self {
		CachePolicyRow {
			Limits: Limits::default(),

			Retention: Retention::Persistent,

			Lease_Ttl: Duration::from_secs(60),
		}
	}

	/// Session retention; refuses an unsafe session identifier.
	pub fn Session(ID: &str) -> Result<Self, String> {
		if !Key::Valid_Identifier(ID) {
			return Err(format!("invalid cache session: {ID:?}"));
		}

		Ok(CachePolicyRow {
			Limits: Limits::default(),

			Retention: Retention::Session(ID.to_string()),

			Lease_Ttl: Duration::from_secs(60),
		})
	}

	/// Replace the shared limits.
	pub fn With_Limits(mut self, Limits: Limits) -> Self {
		self.Limits = Limits;

		self
	}

	/// Replace the lease time-to-live.
	pub fn With_Lease_Ttl(mut self, Ttl: Duration) -> Self {
		self.Lease_Ttl = Ttl;

		self
	}
}

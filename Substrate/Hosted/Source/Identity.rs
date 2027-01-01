//! # Hosted::Identity: typed identifiers, UUID/random and monotonic counters
//!
//! ## Contract
//!
//! - `RequestID`, `SessionID`, `RunID` and `CorrelationID` are distinct string
//!   newtypes: one kind cannot be passed where another is expected.
//! - `RequestID::{Mint, Parse, As_Str, Into_String}` (and the same methods on
//!   `SessionID`, `RunID`, `CorrelationID`) mint a random UUID v4 spelling or
//!   parse a non-blank identifier without changing its text.
//! - `CorrelationID::Next(<Prefix>) -> CorrelationID`: mints
//!   `<Prefix>-<salt>-<counter>`; the salt is four random bytes hex-encoded
//!   once per process and the counter is monotonic process-wide, so a reloaded
//!   peer cannot collide with a stale id.
//! - `UUID::Mint() -> String`: lowercase hyphenated UUID v4.
//!   `UUID::Mint_Simple() -> String`: the same UUID without hyphens (32
//!   lowercase hex characters). `UUID::Is_Valid(<Value>) -> bool`: true for any
//!   UUID spelling accepted by the `uuid` crate.
//! - `Random::Bytes::<N>() -> [u8; N]`: `N` OS-backed random bytes.
//!   `Random::Hex::<N>() -> String`: the same bytes as lowercase hex.
//! - `Counter::New() -> Counter`, `Next(&self) -> u64` (first value `1`,
//!   saturating at `u64::MAX`), `Current(&self) -> u64`: thread-safe monotonic
//!   counter.
//! - `MUST` keep all identity minting in this module; Elements call these
//!   helpers instead of keeping local counters, salts or UUID formatting.
//!
//! ## Limits
//!
//! - Random values come from the `uuid` crate's OS-backed v4 generator; no
//!   deterministic seeding API is exposed for production minting.
//! - Parsing checks only that an identifier is non-blank; it is not a grammar
//!   validator for legacy prefix-salted ids.
//!
//! ## Examples
//!
//! Mixing identifier kinds is a compile error:
//!
//! ```compile_fail
//! let Request = Hosted::Identity::RequestID::Mint();
//! let Session: Hosted::Identity::SessionID = Request;
//! ```

/// Rejected identifier construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdentifierError;

impl fmt::Display for IdentifierError {

	fn fmt(&self, Formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str("identifier must not be blank")
	}
}

impl std::error::Error for IdentifierError {}

macro_rules! define_identifier {

	($Name:ident) => {
		#[doc = concat!("Typed identifier newtype `", stringify!($Name), "`.")]
		#[derive(
			Clone,
			Debug,
			PartialEq,
			Eq,
			PartialOrd,
			Ord,
			Hash,
			Serialize,
			Deserialize,
		)]
		#[serde(transparent)]
		pub struct $Name(String);

		impl $Name {
			/// Mint a fresh random UUID v4 identifier.
			pub fn Mint() -> Self { Self(UUID::Mint()) }

			/// Parse a non-blank identifier without changing its text.
			pub fn Parse(Value: &str) -> Option<Self> {
				if Value.trim().is_empty() {
					None
				} else {
					Some(Self(Value.to_string()))
				}
			}

			/// Borrow the identifier text.
			pub fn As_Str(&self) -> &str { &self.0 }

			/// Take the identifier text.
			pub fn Into_String(self) -> String { self.0 }
		}

		impl fmt::Display for $Name {
			fn fmt(&self, Formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
				Formatter.write_str(&self.0)
			}
		}

		impl FromStr for $Name {
			type Err = IdentifierError;

			fn from_str(Value: &str) -> Result<Self, Self::Err> {
				Self::Parse(Value).ok_or(IdentifierError)
			}
		}

		impl TryFrom<String> for $Name {
			type Error = IdentifierError;

			fn try_from(Value: String) -> Result<Self, Self::Error> {
				if Value.trim().is_empty() {
					Err(IdentifierError)
				} else {
					Ok(Self(Value))
				}
			}
		}

		impl AsRef<str> for $Name {
			fn as_ref(&self) -> &str { &self.0 }
		}
	};
}

define_identifier!(RequestID);

define_identifier!(SessionID);

define_identifier!(RunID);

define_identifier!(CorrelationID);

impl CorrelationID {
	/// Mint the next process-wide salted monotonic correlation identifier.
	pub fn Next(Prefix: &str) -> Self {
		let Salt = SALT.get_or_init(|| Random::Hex::<4>());
		let Count = CORRELATION_COUNTER.Next();

		Self(format!("{Prefix}-{Salt}-{Count}"))
	}
}

/// UUID v4 minting and shape validation.
pub mod UUID {
	/// Lowercase hyphenated random UUID v4.
	pub fn Mint() -> String { Uuid::new_v4().hyphenated().to_string() }

	/// Lowercase random UUID v4 without hyphens (32 hex characters).
	pub fn Mint_Simple() -> String { Uuid::new_v4().simple().to_string() }

	/// Whether `Value` is a UUID spelling accepted by the `uuid` crate.
	pub fn Is_Valid(Value: &str) -> bool { Uuid::parse_str(Value).is_ok() }

	use uuid::Uuid;
}

/// OS-backed random bytes and their lowercase hex spelling.
pub mod Random {
	/// `N` random bytes drawn from OS-backed UUID v4 blocks.
	pub fn Bytes<const N: usize>() -> [u8; N] {
		let mut Bytes = [0u8; N];
		let mut Offset = 0;

		while Offset < N {
			let Block = Uuid::new_v4().into_bytes();
			let Take = (N - Offset).min(Block.len());

			Bytes[Offset..Offset + Take].copy_from_slice(&Block[..Take]);

			Offset += Take;
		}

		Bytes
	}

	/// `N` random bytes as lowercase hex text (two characters per byte).
	pub fn Hex<const N: usize>() -> String { crate::Hex::Fn(&Bytes::<N>()) }

	use uuid::Uuid;
}

/// Thread-safe monotonic counter starting at zero (first `Next` is one).
pub struct Counter {
	Value: AtomicU64,
}

impl Counter {
	/// Create a counter whose first `Next` returns `1`.
	pub const fn New() -> Self { Self { Value: AtomicU64::new(0) } }

	/// Advance and return the next counter value, saturating at `u64::MAX`.
	pub fn Next(&self) -> u64 {
		self.Value
			.try_update(Ordering::Relaxed, Ordering::Relaxed, |Current| {
				Current.checked_add(1)
			})
			.map_or(u64::MAX, |Previous| Previous.saturating_add(1))
	}

	/// Read the last value returned by `Next` (zero before the first call).
	pub fn Current(&self) -> u64 { self.Value.load(Ordering::Relaxed) }
}

impl Default for Counter {
	fn default() -> Self { Self::New() }
}

static SALT: OnceLock<String> = OnceLock::new();

static CORRELATION_COUNTER: Counter = Counter::New();

use std::{
	fmt,
	str::FromStr,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering},
	},
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

//! # Composite::Version: a small, pure version value
//!
//! ## Contract
//!
//! - A `Version` has `Major`, `Minor` and an optional `Patch`.
//! - `Parse` MUST accept only canonical decimal `major.minor` or
//!   `major.minor.patch`; it MUST refuse empty, non-numeric, signed,
//!   whitespace, over-long and leading-zero forms.
//! - `Text` MUST emit the canonical form and `Parse(&Text)` MUST reproduce the
//!   same value; `Digest` is SHA-256 over `Text`.
//! - `Check` MUST accept every value whose text round-trips.
//! - Ordering MUST compare `(Major, Minor, Patch.unwrap_or(0))`; so `0.1` and
//!   `0.1.0` compare equal while preserving their distinct text.
//! - `Compatible_With` treats `self` as the consumer's required version and its
//!   argument as the provider's offered version: compatible iff the major is
//!   equal and the consumer minor is lower, or both minor and patch are not
//!   greater. A newer minor is assumed backward compatible within a major; a
//!   different major is incompatible.
//!
//! ## Limits
//!
//! - Numeric components only; no pre-release or build metadata.
//! - Pure value: no registry, feature negotiation or I/O.

use std::cmp::Ordering;

/// One numeric `major.minor[.patch]` version.
#[derive(Debug, Clone)]
pub struct Version {
	/// Major component.
	pub Major:u32,

	/// Minor component.
	pub Minor:u32,

	/// Optional patch component; `None` and `Some(0)` compare equal.
	pub Patch:Option<u32>,
}

impl Version {
	/// Build one version from its numeric components.
	pub fn New(Major:u32, Minor:u32, Patch:Option<u32>) -> Self {
		Self { Major, Minor, Patch }
	}

	/// Parse a canonical `major.minor[.patch]` version.
	///
	/// Components are ASCII decimal digits without a leading zero (except `0`),
	/// and each must fit in a `u32`.
	pub fn Parse(Text:&str) -> Option<Self> {
		let mut Parts = Text.split('.');

		let Major = Parse_Part(Parts.next()?)?;

		let Minor = Parse_Part(Parts.next()?)?;

		let Patch = match Parts.next() {
			Some(Part) => Some(Parse_Part(Part)?),

			None => None,
		};

		if Parts.next().is_some() {
			return None;
		}

		Some(Self::New(Major, Minor, Patch))
	}

	/// The version's canonical text form.
	pub fn Text(&self) -> String {
		match self.Patch {
			Some(Patch) => format!("{}.{}.{}", self.Major, self.Minor, Patch),

			None => format!("{}.{}", self.Major, self.Minor),
		}
	}

	/// Check that the version's text round-trips through `Parse`.
	pub fn Check(&self) -> Result<(), String> {
		let Text = self.Text();

		match Self::Parse(&Text) {
			Some(Parsed)
				if Parsed.Major == self.Major
					&& Parsed.Minor == self.Minor
					&& Parsed.Patch == self.Patch =>
			{
				Ok(())
			},

			_ => Err(format!("version `{Text}` does not round-trip")),
		}
	}

	/// Whether this consumer version is compatible with `Provider`.
	///
	/// The major MUST match. A higher provider minor is compatible; an equal
	/// minor requires the consumer patch to be no greater than the provider
	/// patch (an absent patch counts as `0`).
	pub fn Compatible_With(&self, Provider:&Self) -> bool {
		if self.Major != Provider.Major {
			return false;
		}

		if self.Minor != Provider.Minor {
			return self.Minor < Provider.Minor;
		}

		self.Patch.unwrap_or(0) <= Provider.Patch.unwrap_or(0)
	}

	/// The version's stable digest over its text form.
	pub fn Digest(&self) -> crate::Seal::Digest {
		crate::Seal::Digest_Of(&self.Text())
	}

	/// The comparison key; an absent patch is equivalent to `0`.
	fn Key(&self) -> (u32, u32, u32) {
		(self.Major, self.Minor, self.Patch.unwrap_or(0))
	}
}

impl PartialEq for Version {
	fn eq(&self, Other:&Self) -> bool { self.Key() == Other.Key() }
}

impl Eq for Version {}

impl Ord for Version {
	fn cmp(&self, Other:&Self) -> Ordering { self.Key().cmp(&Other.Key()) }
}

impl PartialOrd for Version {
	fn partial_cmp(&self, Other:&Self) -> Option<Ordering> {
		Some(self.cmp(Other))
	}
}

/// Parse one canonical decimal component.
fn Parse_Part(Part:&str) -> Option<u32> {
	if Part.is_empty() || !Part.bytes().all(|Each| Each.is_ascii_digit()) {
		return None;
	}

	if Part.len() > 1 && Part.starts_with('0') {
		return None;
	}

	Part.parse::<u32>().ok()
}

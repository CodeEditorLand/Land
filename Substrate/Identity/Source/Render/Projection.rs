//! # Identity::Render::Projection: the closed set of ways to say one identity
//!
//! ## Contract
//!
//! - `Enum` is the closed set of five renderings: `Minimal`, `Version`, `JSON`,
//!   `Qualified` and `Filesystem`.
//! - `MUST` keep `JSON` as the machine-readable envelope and the only variant
//!   that serves every machine reader.
//! - Refuses an unlisted rendering (mechanism: closed `Enum`; every consumer
//!   `match` must answer for every variant).
//! - `MUST NOT` carry a date, channel, local path or human-readable prose.
//!
//! ## Limits
//!
//! - Only `Qualified` and `Filesystem` carry an `Address::Struct`; the other
//!   three cannot see the address axes.
//! - Does not render; `Render::Fn` owns the formatting of each variant.

use super::Address;

/// One rendering of one identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {

	/// `<product>/<short key>`.
	Minimal,

	/// `<version>+Build.<short key>` - the string a CLI prints after its name.
	Version,

	/// The record and its full key, one compact JSON object.
	JSON,

	/// `<product>/<form>/<edition>/<evaluation>/<version>/<target>/<role>/
	/// <short key>`.
	Qualified(Address::Struct),

	/// The qualified address joined with hyphens, for a filename.
	Filesystem(Address::Struct),
}

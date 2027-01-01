//! # Identity::Render::Projection: the closed set of ways to say one identity
//!
//! ## Contract
//!
//! - `RenderProjection` is the closed set of five renderings: `Minimal`, `Version`, `JSON`,
//!   `Qualified` and `Filesystem`.
//! - `MUST` keep `JSON` as the machine-readable envelope and the only variant
//!   that serves every machine reader.
//! - Refuses an unlisted rendering (mechanism: closed `RenderProjection`; every consumer
//!   `match` must answer for every variant).
//! - `MUST NOT` carry a date, channel, local path or human-readable prose.
//!
//! ## Limits
//!
//! - Only `Qualified` and `Filesystem` carry an `Address::RenderAddress`; the other
//!   three cannot see the address axes.
//! - Does not render; `Render::Fn` owns the formatting of each variant.

/// One rendering of one identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderProjection {

	/// `<product>/<short key>`.
	Minimal,

	/// `<version>+Build.<short key>` - the string a CLI prints after its name.
	Version,

	/// The record and its full key, one compact JSON object.
	JSON,

	/// `<product>/<form>/<edition>/<evaluation>/<version>/<target>/<role>/
	/// <short key>`.
	Qualified(Address::RenderAddress),

	/// The qualified address joined with hyphens, for a filename.
	Filesystem(Address::RenderAddress),
}

use super::Address;

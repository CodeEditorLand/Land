//! # Reactor::Schema::Descriptor: one routing projection row of a canonical surface Container
//!
//! ## Contract
//!
//! - Formally a routing projection of the canonical `Carrier::Container`
//!   surface row (`Common::Notice::SurfaceDescriptor` =
//!   `Container<SurfaceKind>`): the canonical Container row owns surface
//!   identity and descriptor metadata, and this row projects it into the
//!   routing schema plane. It is not a parallel surface row authority and
//!   carries no hand-maintained descriptor table.
//! - Every field is public routing metadata; a descriptor never executes
//!   anything.
//! - `id` is the canonical routing lookup key (the endpoint name of the
//!   projected canonical row); `namespace` and `name` are the split surface
//!   identifier; `signature` is present when typed shape is known.
//! - `contract` carries the routing-observable behaviour; `capability` and
//!   `fallback` are present when the surface declares a required capability and
//!   its missing-capability policy.
//! - `plane` and `mechanism` are routing classification of the canonical
//!   surface kind/pattern, not an independent identity authority.
//! - `provider` and `source` record provenance text verbatim.
//!
//! ## Limits
//!
//! - Text fields are owned `String`s so descriptors compiled from embedded JSON
//!   facts never leak memory; capability and fallback ids stay `'static`
//!   because they come from compiled descriptor tables.
//! - A descriptor is declared metadata, not proof that the surface behaves as
//!   declared. Fields that have no canonical `SurfaceDescriptor` counterpart
//!   (`signature`, routing `contract`, `capability`, `fallback`, `plane`,
//!   `mechanism`) are routing-only classification of the projected row.

use crate::{
	Capability::{Capability, Fallback},
	Routing::Contract,
};
use super::{Mechanism, Plane, Signature};

/// One routing projection row of a canonical surface Container.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Descriptor {
	/// Canonical lookup id, for example `authentication.getAccounts`.
	pub id: String,

	/// Source plane the row was compiled from.
	pub plane: Plane,

	/// Transport or generation mechanism that declares the surface.
	pub mechanism: Mechanism,

	/// Namespace segment of the surface identifier.
	pub namespace: String,

	/// Member or surface name segment of the identifier.
	pub name: String,

	/// Parsed typed signature when the source declares one.
	pub signature: Option<Signature>,

	/// Observable routing contract of the surface.
	pub contract: Contract,

	/// Capability required by the declared implementation, when any.
	pub capability: Option<Capability>,

	/// Policy applied when `capability` is unavailable, when any.
	pub fallback: Option<Fallback>,

	/// Provider or handler target text verbatim.
	pub provider: String,

	/// Fact table or generated file the row came from.
	pub source: String,
}

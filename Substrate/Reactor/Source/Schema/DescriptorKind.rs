//! # Reactor::Schema::DescriptorKind: Container row Kind for one routing projection descriptor
//!
//! ## Contract
//!
//! - `DescriptorKind` implements the canonical `Carrier::Kind` with `Body =
//!   Descriptor`; `DescriptorContainer = Carrier::Container<DescriptorKind>` is
//!   the one canonical Container row carrying a routing schema projection
//!   descriptor, and `DescriptorNotice` is its Item-role alias.
//! - The routing projection row is derived from the canonical
//!   `Common::Notice::SurfaceDescriptor` Container row
//!   (`Container<SurfaceKind>`); this Kind carries the routing classification,
//!   not a parallel surface descriptor authority.
//! - `Descriptor::Into_Container(NoticeID)` wraps one descriptor body with its
//!   identity and canonical Carrier slots; no parallel descriptor row type is
//!   defined.
//!
//! ## Limits
//!
//! - Domain body row only; persistence and generated projections stay with
//!   Store::Derived and Maintain.

Carrier::Define_Container_Kind!(DescriptorKind, "SchemaDescriptor", Descriptor);

/// Canonical Container row carrying one routing schema descriptor as its Body.
pub type DescriptorContainer = Carrier::Container<DescriptorKind>;

/// Canonical Item-role alias for one routing schema descriptor Container row.
pub type DescriptorNotice = Carrier::Notice<DescriptorKind>;

impl Descriptor {
	/// Wraps this descriptor in one canonical Container row with its identity.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> DescriptorContainer {
		DescriptorContainer::From_Body(NoticeID.into(), self.clone())
	}
}

use super::Descriptor;

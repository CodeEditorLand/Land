//! # Reactor::Schema: routing projection of the canonical surface schema
//!
//! ## Contract
//!
//! - `Reactor::Schema` is formally the routing projection of the canonical
//!   surface Container row (`Common::Notice::SurfaceDescriptor` =
//!   `Container<SurfaceKind>`); the canonical row owns surface identity and
//!   descriptor metadata, and this plane adds only the routing classification
//!   (parsed `Signature`, routing `Contract`, `Capability`/`Fallback`, `Plane`
//!   and `Mechanism`). It is not a second surface authority and MUST NOT carry
//!   a hand-maintained descriptor table: consumers compile it from the
//!   generated canonical `SurfaceDescriptor` rows plus typed signature facts
//!   and compiled command tables (Mountain `IPC::ReactorSchema`).
//! - A `Descriptor` is one typed routing projection row: stable `id`, source
//!   `plane`, `mechanism`, `namespace`, `name`, optional parsed `Signature`,
//!   routing `Contract`, optional `Capability` and `Fallback`, `provider` and
//!   `source` provenance. Text fields are owned `String`s so descriptors can be
//!   compiled from embedded JSON facts without leaking memory or losing
//!   verbatim text.
//! - `Signature::Parse` finds the opening `(` of the parameter list outside
//!   comments and quoted strings, splits parameters at top-level commas only,
//!   tracks `<>`, `()`, `{}` and `[]` nesting, skips quoted strings and
//!   comments, and preserves every type text verbatim (trimmed). It never
//!   panics: malformed input with no `(` or no matching `)` yields no
//!   parameters, an empty `returns` and `ReturnKind::Unknown`.
//! - `ReturnKind::Classify` maps return type text to `Thenable`, `Event`,
//!   `Disposable`, `Void`, `Stream`, `Value` or `Unknown` by its leading type.
//! - `Schema::new` sorts descriptors by `id` and keeps the first descriptor per
//!   duplicate id; lookups (`find`) are binary searches over that order.
//! - `Schema::summary` reports totals, per-plane and per-mechanism counts in
//!   declaration order, signature coverage, event contracts, thenable returns
//!   and capability-bearing descriptors.
//!
//! ## Limits
//!
//! - The schema plane describes surfaces and their observable shape; it does
//!   not execute handlers or prove behavioural equivalence.
//! - The projection never re-declares canonical surface identity: when a
//!   canonical `SurfaceDescriptor` row changes, the projected routing row
//!   follows it; fields not present on the canonical row are routing-only
//!   classification.
//! - `DescriptorKind`/`DescriptorContainer` adopt the canonical Carrier
//!   Container row for schema descriptors; no parallel descriptor row type
//!   exists.
//! - Signature parsing is textual: it does not resolve type aliases, imports or
//!   conditional types, and a return type is classified only by its leading
//!   token (for example `Disposable | undefined` counts as `Disposable`).
//! - `Schema::new` keeps the first duplicate id and discards later duplicates;
//!   provenance merging belongs to the builder that assembles descriptors.
//! - Comments and string literals inside signatures are skipped while scanning
//!   for separators but are preserved verbatim in the type text.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Schema/Descriptor.rs"]
mod Descriptor_Impl;

pub use Descriptor_Impl::Descriptor;

#[path = "Schema/DescriptorKind.rs"]
mod DescriptorKind_Impl;

pub use DescriptorKind_Impl::{

	DescriptorContainer,

	DescriptorKind,

	DescriptorNotice,
};

#[path = "Schema/Mechanism.rs"]
mod Mechanism_Impl;

pub use Mechanism_Impl::Mechanism;

#[path = "Schema/Param.rs"]
mod Param_Impl;

pub use Param_Impl::Param;

#[path = "Schema/Plane.rs"]
mod Plane_Impl;

pub use Plane_Impl::Plane;

#[path = "Schema/ReturnKind.rs"]
mod ReturnKind_Impl;

pub use ReturnKind_Impl::ReturnKind;

#[path = "Schema/Schema.rs"]
mod Schema_Impl;

pub use Schema_Impl::Schema;

#[path = "Schema/SchemaSummary.rs"]
mod SchemaSummary_Impl;

pub use SchemaSummary_Impl::SchemaSummary;

#[path = "Schema/Signature.rs"]
mod Signature_Impl;

pub use Signature_Impl::Signature;

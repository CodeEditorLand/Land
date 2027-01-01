//! # Kernel::Carried: an identity carried with its item
//!
//! ## Contract
//!
//! - `Struct(<Identity>, <Item>)`: pairs an identity with the item it carries;
//!   `Identity` and `Item` are public fields.
//! - `New::Fn(<Identity>, <Item>)`: build the pair.
//! - `Map::Fn(<Fn>)`: apply `<Fn>` to `<Item>` and MUST preserve `<Identity>`
//!   unchanged (use for a projection that does not change identity).
//! - `Verify::Fn(<Identity_Of>)`: true iff `<Identity_Of>(<Item>) ==
//!   <Identity>`; `MUST` refuse a stale identity.
//! - `Reidentify::Fn(<Identity_Of>)`: replace `<Identity>` with
//!   `<Identity_Of>(<Item>)` after the item changed.
//! - `IntoParts::Fn()`: return `(<Identity>, <Item>)`.
//!
//! ## Limits
//!
//! - The identity is opaque: `Carried` does not compute, verify or seal it; use
//!   `Identity::DigestOf::Fn`/`Identity::Verify::Fn` for that.
//! - No ordering or identity equality beyond the types' own derives.
//! - A group of carried items is `Group<Carried<...>>`, not a plural type.
//! - `Carried` is for the boundary where identity travels separately from the
//!   payload (address + bytes, key + node, coordinate + material); a record
//!   that already stores its key does not need wrapping.
//!
//! Schema index: this file holds `Carried::KernelCarried` and declares its
//! children.

pub mod IntoParts;

pub mod Map;

pub mod New;

pub mod Reidentify;

pub mod Verify;

/// An identity paired with the item it carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelCarried<Identity, Item> {
	/// The identity the item is carried under.
	pub Identity: Identity,

	/// The item carried by the identity.
	pub Item: Item,
}

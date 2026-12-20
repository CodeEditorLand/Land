//! # Kernel::Carried: an identity carried with its item
//!
//! ## Contract
//!
//! - `Carried(<Identity>, <Item>)`: pairs an identity with the item it carries;
//!   `Identity` and `Item` are public fields.
//! - `New(<Identity>, <Item>)`: build the pair.
//! - `Map(<Fn>)`: apply `<Fn>` to `<Item>` and MUST preserve `<Identity>`
//!   unchanged (use for a projection that does not change identity).
//! - `Verify(<Identity_Of>)`: true iff `<Identity_Of>(<Item>) == <Identity>`;
//!   `MUST` refuse a stale identity.
//! - `Reidentify(<Identity_Of>)`: replace `<Identity>` with
//!   `<Identity_Of>(<Item>)` after the item changed.
//! - `Into_Parts()`: return `(<Identity>, <Item>)`.
//!
//! ## Limits
//!
//! - The identity is opaque: `Carried` does not compute, verify or seal it; use
//!   `Identity::Digest_Of`/`Verify` for that.
//! - No ordering or identity equality beyond the types' own derives.
//! - A group of carried items is `Group<Carried<...>>`, not a plural type.
//! - `Carried` is for the boundary where identity travels separately from the
//!   payload (address + bytes, key + node, coordinate + material); a record
//!   that already stores its key does not need wrapping.

/// An identity paired with the item it carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Carried<Identity, Item> {

	/// The identity the item is carried under.
	pub Identity:Identity,

	/// The item carried by the identity.
	pub Item:Item,
}

impl<Identity, Item> Carried<Identity, Item> {

	/// Pair an identity with an item.
	pub fn New(Identity:Identity, Item:Item) -> Self { Self { Identity, Item } }

	/// Transform the carried item while keeping the identity unchanged.
	pub fn Map<Out>(
		self,

		Fn:impl FnOnce(Item) -> Out,
	) -> Carried<Identity, Out> {
		Carried { Identity:self.Identity, Item:Fn(self.Item) }
	}

	/// Replace the identity with `Identity_Of(<Item>)` after the item changed.
	pub fn Reidentify(
		self,

		Identity_Of:impl FnOnce(&Item) -> Identity,
	) -> Self {
		let Identity = Identity_Of(&self.Item);

		Self { Identity, Item:self.Item }
	}

	/// Return the identity and the carried item.
	pub fn Into_Parts(self) -> (Identity, Item) { (self.Identity, self.Item) }
}

impl<Identity:PartialEq, Item> Carried<Identity, Item> {

	/// Whether the identity matches `Identity_Of(<Item>)`; a stale identity is
	/// refused as `false`.
	pub fn Verify(&self, Identity_Of:impl Fn(&Item) -> Identity) -> bool {
		Identity_Of(&self.Item) == self.Identity
	}
}

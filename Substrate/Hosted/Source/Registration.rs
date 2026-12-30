//! # Hosted::Registration: one typed registration broker keyed by handle, id or selector
//!
//! ## Contract
//!
//! - `Key`: the registration key kind and value: `Handle(u64)`,
//!   `Identifier(String)` or `Selector(String)`. `As_Str` renders the canonical
//!   text `handle:<n>`, `identifier:<text>` or `selector:<text>` shared with
//!   the TypeScript adapter.
//! - `Key_Kind`: `Handle`, `Identifier` or `Selector`.
//! - `Entry`: one accepted registration (`Family`, `Key`, `Owner`,
//!   `Generation`). `Owner` is the registrant (extension, sidecar or owning
//!   state); one key has one owner.
//! - `Outcome`: the accepted registration plus `Created`, which is `false` when
//!   `Replace` updated an existing registration owned by the same owner.
//! - `Refusal`: the typed diagnostic returned when a registration is refused.
//!   `Kind` is `Duplicate`, `Not_Owner`, `Unknown`, `Invalid` or `Key_Kind`;
//!   `Code` is the stable dotted code (`provider.registration.duplicate`,
//!   `provider.registration.not-owner`, `provider.registration.unknown`,
//!   `provider.registration.invalid`, `provider.registration.key-kind`).
//! - `Broker`: a thin typed adapter over the one `Hosted::Object::Registry`
//!   ownership ledger; `Register` refuses any existing key with `Duplicate`
//!   (including the same owner); `Replace` updates an existing key only for the
//!   same owner and refuses a different owner with `Duplicate`; `Unregister` is
//!   the owner-checked removal (`Unknown` when absent, `Not_Owner` when another
//!   owner holds the key); `Release` removes a key for the owning state
//!   teardown without an owner check. `Get`, `Owner`, `Contains`, `Entries`,
//!   `Len`, `Is_Empty`, `Clear` and `Generation` read or reset the ledger.
//! - Every operation recovers a poisoned lock through `Hosted::Poison::Recover`
//!   (inside `Hosted::Object::Registry`) and the broker never panics on a
//!   refused registration.
//!
//! ## Limits
//!
//! - In-memory only; the broker stores ownership identity, not the provider
//!   payload. The owning state map keeps the payload keyed by the same key.
//! - The family table that declares each product family's key kind is
//!   `Common::Provider::Registration`; this module is domain-neutral.
//! - Entries leave only through `Unregister`, `Release` or `Clear`; there is no
//!   time-based expiry.

pub mod Broker;

pub mod Entry;

pub mod Key;

pub mod Key_Kind;

pub mod Outcome;

pub mod Refusal;

pub mod Refusal_Kind;

#[cfg(test)]
mod Test;

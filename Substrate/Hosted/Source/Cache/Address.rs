//! # Hosted::Cache::Address: the one cache address (namespace, name, producer, source)
//!
//! ## Contract
//!
//! - `Address { Namespace, Name, Producer, Source }`: the four identity parts
//!   every managed cache key carries: cache namespace (a safe directory
//!   identifier), logical slot name, producer digest and source digest.
//! - `New(Namespace, Name, Producer, Source) -> Result<Address, String>`: build
//!   one validated address; an unsafe namespace or an empty/NUL name, producer
//!   or source is refused with the `Hosted::Cache::Key::Key::Of` message.
//! - `Valid(&self) -> bool`: whether every part passes that validation.
//! - `Key(&self) -> Result<Key, String>`: lower the address to the validated
//!   cache key; every `Hosted::Cache::Family` builder returns this key.
//!
//! ## Limits
//!
//! - An address is structural identity only; it never hashes input bytes. The
//!   producer and source digests are supplied by the caller or by the typed
//!   family builders in `Hosted::Cache::Family`.
//! - `Hosted::Cache::Key::Key::Of` remains the low-level primitive for tests
//!   and foreign keys; first-party keys are built through `Address`/`Family`.

use super::Key::Key;

/// One validated cache address: namespace, slot name, producer and source.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Address {
	/// Cache namespace (directory component).
	pub Namespace: String,

	/// Logical slot name inside the namespace.
	pub Name: String,

	/// Digest identifying the producer (generator version, binary stamp).
	pub Producer: String,

	/// Digest identifying the producer inputs (source, config, pin).
	pub Source: String,
}

impl Address {
	/// Build a validated address; an empty or unsafe part is refused.
	pub fn New(
		Namespace: &str,

		Name: &str,

		Producer: &str,

		Source: &str,
	) -> Result<Address, String> {
		let Key = Key::Of(Namespace, Name, Producer, Source)?;

		Ok(Address {
			Namespace: Key.Namespace,

			Name: Key.Name,

			Producer: Key.Producer,

			Source: Key.Source,
		})
	}

	/// Whether every part is a valid cache identity part.
	pub fn Valid(&self) -> bool {
		Key::Of(&self.Namespace, &self.Name, &self.Producer, &self.Source)
			.is_ok()
	}

	/// Lower this address to its validated cache key.
	pub fn Key(&self) -> Result<Key, String> {
		Key::Of(&self.Namespace, &self.Name, &self.Producer, &self.Source)
	}
}

//! # Reactor::Schema::SchemaSummary: deterministic counts over a schema
//!
//! ## Contract
//!
//! - `Build` MUST count every descriptor exactly once: `total == len`,
//!   `by_plane` sums to `total` and `by_mechanism` sums to `total`.
//! - `by_plane` MUST list every `Plane` in `Plane::ALL` order and
//!   `by_mechanism` every `Mechanism` in `Mechanism::ALL` order, including zero
//!   counts, so the summary shape is stable.
//! - `with_signature + without_signature == total`.
//! - `events` MUST count descriptors whose `contract.kind` is `Kind::Event`;
//!   `thenables` MUST count descriptors whose signature return kind is
//!   `ReturnKind::Thenable`; `descriptors_with_capability` MUST count
//!   descriptors carrying a `capability`.
//!
//! ## Limits
//!
//! - Counts describe declared metadata only; they do not measure behavioural
//!   parity or runtime availability.

use crate::Routing::Kind;
use super::{Mechanism, Plane, ReturnKind, Schema};

/// Deterministic counts over one `Schema`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaSummary {
	/// Number of descriptors in the schema.
	pub total: usize,

	/// Descriptor count per plane in `Plane::ALL` order.
	pub by_plane: Vec<(Plane, usize)>,

	/// Descriptor count per mechanism in `Mechanism::ALL` order.
	pub by_mechanism: Vec<(Mechanism, usize)>,

	/// Descriptors that carry a parsed or synthesized signature.
	pub with_signature: usize,

	/// Descriptors without a signature.
	pub without_signature: usize,

	/// Descriptors whose contract kind is `Event`.
	pub events: usize,

	/// Descriptors whose signature return kind is `Thenable`.
	pub thenables: usize,

	/// Descriptors that declare a required capability.
	pub descriptors_with_capability: usize,
}

impl SchemaSummary {
	/// Count a schema's descriptors in deterministic order.
	pub fn Build(Schema: &Schema) -> Self {
		let mut By_Plane: Vec<(Plane, usize)> =
			Plane::ALL.iter().map(|Plane| (*Plane, 0usize)).collect();

		let mut By_Mechanism: Vec<(Mechanism, usize)> = Mechanism::ALL
			.iter()
			.map(|Mechanism| (*Mechanism, 0usize))
			.collect();

		let mut With_Signature = 0usize;

		let mut Without_Signature = 0usize;

		let mut Events = 0usize;

		let mut Thenables = 0usize;

		let mut With_Capability = 0usize;

		for Descriptor in Schema.iter() {
			if let Some(Slot) = By_Plane
				.iter_mut()
				.find(|(Plane, _)| *Plane == Descriptor.plane)
			{
				Slot.1 += 1;
			}

			if let Some(Slot) = By_Mechanism
				.iter_mut()
				.find(|(Mechanism, _)| *Mechanism == Descriptor.mechanism)
			{
				Slot.1 += 1;
			}

			match &Descriptor.signature {
				Some(Signature) => {
					With_Signature += 1;

					if Signature.return_kind == ReturnKind::Thenable {
						Thenables += 1;
					}
				},

				None => Without_Signature += 1,
			}

			if Descriptor.contract.kind == Kind::Event {
				Events += 1;
			}

			if Descriptor.capability.is_some() {
				With_Capability += 1;
			}
		}

		Self {
			total: Schema.len(),

			by_plane: By_Plane,

			by_mechanism: By_Mechanism,

			with_signature: With_Signature,

			without_signature: Without_Signature,

			events: Events,

			thenables: Thenables,

			descriptors_with_capability: With_Capability,
		}
	}
}

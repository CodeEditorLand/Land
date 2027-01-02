//! # LibraryStore::Runtime::Junction::Resolve: resolve one need against an already-read artefact table

/// Resolve one need against an already-read artefact table.
pub(super) fn Fn(
	Store: &Path,

	Artefacts: &[crate::Runtime::Publish::Published::PublishPublished],

	Need: &Need<'_>,
) -> Junction::JunctionJunction {
	let One = |State_Value: State::JunctionStateEnum,

	           At: Option<String>,

	           Digest: Option<String>,

	           Why: Option<String>| {
		Junction::JunctionJunction {
			At,

			Digest,

			From: Need.From.to_string(),

			Kind: Need.Kind.to_string(),

			State: State_Value,

			Variant: Need.Variant.to_string(),

			Why,
		}
	};

	// An artefact matches a need when the producer and kind agree and the
	// variants agree - empty on either side meaning "any".
	let Found = Artefacts.iter().find(|One| {
		One.Element == Need.From
			&& One.Kind == Need.Kind
			&& (Need.Variant.is_empty()
				|| One.Variant.is_empty()
				|| One.Variant == Need.Variant)
	});

	let Found = S!(Let_Some(Found, Found, {
		return One(State::JunctionStateEnum::Waiting, None, None, None);
	}));

	// A record is a claim about bytes, not the bytes themselves. Verify that
	// the address still hashes to the digest that was recorded: a killed build
	// leaves a half-written tree while the record still names the previous
	// digest, and proceeding on it would ship corruption.
	match Verify::Fn(Store, Found) {
		Ok(()) => {
			One(
				State::JunctionStateEnum::Closed,
				Some(Found.At.clone()),
				Some(Found.Digest.clone()),
				None,
			)
		},

		Err(Why) => {
			One(
				State::JunctionStateEnum::Stale,
				Some(Found.At.clone()),
				Some(Found.Digest.clone()),
				Some(Why),
			)
		},
	}
}

use super::*;

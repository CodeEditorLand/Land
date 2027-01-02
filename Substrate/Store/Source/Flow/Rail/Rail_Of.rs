//! # LibraryStore::Flow::Rail::Rail_Of: rail of

pub(super) fn Fn(ID: &str, State: &str, Seq: u64) -> Type {
	Type {
		Digest: Operational::Seal::Digest::Fn(&[ID, State]),

		ID: ID.to_string(),

		Seq,

		State: State.to_string(),
	}
}

use super::*;

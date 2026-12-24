//! # LibraryStore::Flow::Rail::Rail_Of

use super::*;

pub(super) fn Fn(ID:&str, State:&str, Seq:u64) -> Type {
	let Digest = Operational::Seal::Digest::Fn(&[ID, State]);

	Type { Digest, ID:ID.to_string(), Seq, State:State.to_string() }
}

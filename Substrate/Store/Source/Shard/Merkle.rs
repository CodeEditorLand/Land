//! # LibraryStore::Shard::Merkle: per-shard Merkle roots over shard members
//!
//! ## Contract
//!
//! - `Leaf(<member>, <digest>) -> String`: canonical SHA-256 leaf over one
//!   shard member's name and content digest through
//!   `Hosted::Stage::Digest_Parts` with the leaf schema.
//! - `Members(<Store>, <Shard>)`: the `(member, digest)` pairs of one shard
//!   through `Shard::Digest::Members` (family table digests for domain shards,
//!   sealed kind digests for `Derived`); this is the same member list the
//!   sealed shard digest folds, so no second membership table exists.
//! - `Root_From_Members(<Members>)` / `Root(<Store>, <Shard>)`: Merkle root
//!   over the sorted member leaves of one shard; deterministic and independent
//!   of insertion order. A caller that already holds the member digests reuses
//!   them instead of re-reading the tables.
//! - `Roots(<Store>)`: every shard's Merkle root in `Shard::All` order, one
//!   shared read scope over the store.
//! - `Root_All(<Store>)`: Merkle root over the sorted `shard\troot` rows of
//!   `Roots` (the whole-store shard root).
//! - `Changed_Shards(<Recorded>, <Current>)`: sorted shard names whose recorded
//!   and current Merkle roots differ, including shards present on only one
//!   side; the per-shard form of a full shard comparison.
//! - `MUST NOT` change `Digest::Fn`, `Seal::Fn` or manifest bytes: Merkle
//!   roots are additional verification identities and are never written into a
//!   manifest, certificate or artifact.
//!
//! ## Limits
//!
//! - Reads every member table of a shard once through `Digest::Members`; a
//!   caller that needs many shard roots holds one shared read scope
//!   (`Family::Snapshot::Read_Scope`) and the Maintain per-shard verification
//!   outcome ledger reuses unchanged shard outcomes.

/// Schema tag folded into one shard Merkle leaf digest.
pub const Leaf_Schema:&str = "land.shard-merkle-leaf/1";

/// Schema tag folded into one shard Merkle node digest.
pub const Node_Schema:&str = "land.shard-merkle-node/1";

/// Canonical leaf digest of one shard member.
pub fn Leaf(Member:&str, Digest:&str) -> String {

	Hosted::Stage::Digest_Parts(&[Leaf_Schema, Member, Digest])
}

/// Canonical node digest over one scoped child digest list.
fn Node(Scope:&str, Children:&[String]) -> String {

	let mut Parts:Vec<&str> = Vec::with_capacity(Children.len() + 2);

	Parts.push(Node_Schema);

	Parts.push(Scope);

	for Child in Children {
		Parts.push(Child.as_str());
	}

	Hosted::Stage::Digest_Parts(&Parts)
}

/// The `(member, digest)` pairs of one shard, in member order.
pub fn Members(
	Store:&Path,

	Shard:super::Enum::StoreShardEnum,
) -> Result<Vec<(String, String)>, String> {

	super::Digest::Members(Store, Shard)
}

/// Merkle root over already-computed shard member digests.
pub fn Root_From_Members(Members:&[(String, String)]) -> String {

	let mut Leaves:Vec<String> = Members
		.iter()
		.map(|(Name, Digest)| Leaf(Name, Digest))
		.collect();

	Leaves.sort();

	Node("shard", &Leaves)
}

/// Merkle root over the sorted member leaves of one shard.
pub fn Root(Store:&Path, Shard:super::Enum::StoreShardEnum) -> Result<String, String> {

	let Members = Members(Store, Shard)?;

	Ok(Root_From_Members(&Members))
}

/// Every shard's Merkle root in `Shard::All` order.
pub fn Roots(Store:&Path) -> Result<Vec<(String, String)>, String> {

	let _Scope =
		crate::Foundation::Family::Snapshot::Read_Scope::Enter(Store)?;

	let mut Out:Vec<(String, String)> =
		Vec::with_capacity(super::All::Fn().len());

	for Shard in super::All::Fn() {
		Out.push((Shard.Name().to_string(), Root(Store, Shard)?));
	}

	Ok(Out)
}

/// Merkle root over the sorted `shard\troot` rows of `Roots`.
pub fn Root_All_From_Roots(Roots:&[(String, String)]) -> String {

	let mut Children:Vec<String> = Roots
		.iter()
		.map(|(Name, Root)| format!("{Name}\t{Root}"))
		.collect();

	Children.sort();

	Node("store", &Children)
}

/// Merkle root over the sorted `shard\troot` rows of `Roots`.
pub fn Root_All(Store:&Path) -> Result<String, String> {

	let Roots = Roots(Store)?;

	Ok(Root_All_From_Roots(&Roots))
}

/// Shard names whose recorded and current Merkle roots differ, sorted;
/// shards present on only one side are included.
pub fn Changed_Shards(
	Recorded:&[(String, String)],

	Current:&[(String, String)],
) -> Vec<String> {

	let Left:BBTreeMap<String, String> = Recorded.iter().cloned().collect();

	let Right:BBTreeMap<String, String> = Current.iter().cloned().collect();

	let mut Names:Vec<String> =
		Left.keys().chain(Right.keys()).cloned().collect();

	Names.sort();

	Names.dedup();

	Names
		.into_iter()
		.filter(|Name| Left.get(Name) != Right.get(Name))
		.collect()
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

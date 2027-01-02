//! # Hosted::Cache::Family: the one typed cache-key builder per cache family
//!
//! ## Contract
//!
//! - Every first-party managed cache key is built here through
//!   `Hosted::Cache::Address::Address`; the namespace, slot name, producer
//!   digest and source digest of each family are fixed exactly as its existing
//!   on-disk entries spell them, so no entry bytes, slot paths or namespaces
//!   change.
//! - `Stage(Namespace, Name, Generator, Input_Digest, Configuration_Digest)`:
//!   stage-cache key whose producer digest is
//!   `Digest::Parts("land.stage-cache-producer/1", Namespace, Name, Generator)`
//!   and source digest `Digest::Parts("land.stage-cache-source/1",
//!   Input_Digest, Configuration_Digest)` (`Hosted::Stage::Cache::Identity`).
//! - `Scan_Parsed(Kind, Path, Source)`: shared scan parsed-metadata key
//!   (namespace `collector-scan`, name `<Kind>|<path>`, producer
//!   `land.scan.parsed/1`, source the file stamp source digest).
//! - `Scan_Directory(Path, Fingerprint)`: shared scan directory-manifest key
//!   (namespace `collector-scan`, name `directory|<path>`, producer
//!   `land.scan.directory/1`, source the directory fingerprint).
//! - `Derivation_Key(Slot, Signature)`: derivation base-key cache entry
//!   (namespace `derivation-key`, name the machine/domain/version/descriptor
//!   slot, producer `land.derivation-key-cache/1`, source the fingerprint
//!   signature).
//! - `Derivation_Digest(Path)`: derivation file-digest cache entry (namespace
//!   `derivation-digest`, name the lexically absolute path text, producer
//!   `land.derivation-digest-cache/1`, source `Digest::Bytes` of that path
//!   text).
//! - `Merkle_Node(Content)`: provenance Merkle node-cache entry (namespace
//!   `provenance-merkle`, name and source the semantic content key, producer
//!   `land.provenance-merkle-node/1`).
//! - `Eliminate_Emit(Namespace, Path, Format, Input)`: Eliminate emit-cache
//!   record (namespace `eliminate-emit`, name the normalized output path,
//!   producer the emit-cache format tag, source the input digest).
//! - `Build_Bundle_Marker(Namespace, Fingerprint, Format)`: Maintain build
//!   bundle marker (namespace `maintain-bundle`, name and source the input
//!   fingerprint, producer the record format tag).
//! - `Build_Frontend_Marker(Namespace, Slot, Format, Fingerprint)`: Maintain
//!   frontend marker (namespace `maintain-frontend`, slot `frontend`, producer
//!   the record format tag, source the input fingerprint).
//! - `Performance_Store(Namespace, Name)`: performance report slot (namespace
//!   `performance`, producer and source the `Digest::Text` performance tags).
//! - Every builder returns `Result<Key, String>`; callers that treat an
//!   invalid identity as a cache error keep the `Key::Of` refusal text.
//!
//! ## Limits
//!
//! - Namespace and schema tags for the scan and derivation families are owned
//!   here only; consumer modules re-export the constants they expose so no
//!   second spelling exists.
//! - The Rest build bundle/frontend and Eliminate emit format tags stay with
//!   their caller until the phase-3 caller sweep; callers pass them explicitly
//!   and this file fixes only the key shape.

use super::Address::Address;
use super::Key::Key;

/// Shared cache namespace of the scan collector family.
pub const SCAN_NAMESPACE: &str =
	match crate::Cache::Layout::Kind::Scan.Namespace() {
		Some(Value) => Value,

		None => "",
	};

/// Producer identity of a persisted scan parsed-metadata record.
pub const SCAN_PARSED_PRODUCER: &str = "land.scan.parsed/1";

/// Producer identity of a persisted scan directory-manifest record.
pub const SCAN_DIRECTORY_PRODUCER: &str = "land.scan.directory/1";

/// Producer schema folded into one stage-cache key.
pub const STAGE_PRODUCER_SCHEMA: &str = "land.stage-cache-producer/1";

/// Source schema folded into one stage-cache key.
pub const STAGE_SOURCE_SCHEMA: &str = "land.stage-cache-source/1";

/// Shared-cache namespace of persistent derivation base-key entries.
pub const DERIVATION_KEY_NAMESPACE: &str = "derivation-key";

/// Schema tag of one persistent derivation base-key record.
pub const DERIVATION_KEY_SCHEMA: &str = "land.derivation-key-cache/1";

/// Shared-cache namespace of persistent derivation file-digest entries.
pub const DERIVATION_DIGEST_NAMESPACE: &str = "derivation-digest";

/// Schema tag of one persistent derivation file-digest record.
pub const DERIVATION_DIGEST_SCHEMA: &str = "land.derivation-digest-cache/1";

/// Shared-cache namespace of persistent provenance Merkle node digests.
pub const MERKLE_NAMESPACE: &str = "provenance-merkle";

/// Producer identity of one persistent provenance Merkle node digest.
pub const MERKLE_NODE_SCHEMA: &str = "land.provenance-merkle-node/1";

/// Producer text digest of one performance report store key.
pub const PERFORMANCE_PRODUCER: &str = "land.performance.producer/1";

/// Source text digest of one performance report store key.
pub const PERFORMANCE_SOURCE: &str = "land.performance.source/1";

/// Stage-cache key for one stage identity.
pub fn Stage(
	Namespace: &str,

	Name: &str,

	Generator: &str,

	Input_Digest: &str,

	Configuration_Digest: &str,
) -> Result<Key, String> {
	let Producer = crate::Digest::Parts::Fn(&[
		STAGE_PRODUCER_SCHEMA,
		Namespace,
		Name,
		Generator,
	]);

	let Source = crate::Digest::Parts::Fn(&[
		STAGE_SOURCE_SCHEMA,
		Input_Digest,
		Configuration_Digest,
	]);

	Address::New(Namespace, Name, &Producer, &Source)?.Key()
}

/// Shared scan parsed-metadata cache key.
pub fn Scan_Parsed(Kind: &str, Path: &str, Source: &str) -> Result<Key, String> {
	Address::New(
		SCAN_NAMESPACE,
		&format!("{Kind}|{Path}"),
		SCAN_PARSED_PRODUCER,
		Source,
	)?
	.Key()
}

/// Shared scan directory-manifest cache key.
pub fn Scan_Directory(Path: &str, Fingerprint: &str) -> Result<Key, String> {
	Address::New(
		SCAN_NAMESPACE,
		&format!("directory|{Path}"),
		SCAN_DIRECTORY_PRODUCER,
		Fingerprint,
	)?
	.Key()
}

/// Derivation base-key cache entry key.
pub fn Derivation_Key(Slot: &str, Signature: &str) -> Result<Key, String> {
	Address::New(
		DERIVATION_KEY_NAMESPACE,
		Slot,
		DERIVATION_KEY_SCHEMA,
		Signature,
	)?
	.Key()
}

/// Derivation file-digest cache entry key for one path.
pub fn Derivation_Digest(Path: &std::path::Path) -> Result<Key, String> {
	let Name = Path.to_string_lossy().into_owned();

	let Source = crate::Digest::Bytes::Fn(Name.as_bytes());

	Address::New(
		DERIVATION_DIGEST_NAMESPACE,
		&Name,
		DERIVATION_DIGEST_SCHEMA,
		&Source,
	)?
	.Key()
}

/// Provenance Merkle node-cache entry key for one semantic content key.
pub fn Merkle_Node(Content: &str) -> Result<Key, String> {
	Address::New(MERKLE_NAMESPACE, Content, MERKLE_NODE_SCHEMA, Content)?.Key()
}

/// Eliminate emit-cache record key.
pub fn Eliminate_Emit(
	Namespace: &str,

	Path: &str,

	Format: &str,

	Input: &str,
) -> Result<Key, String> {
	Address::New(Namespace, Path, Format, Input)?.Key()
}

/// Build bundle marker key: the input fingerprint is both the slot name and the
/// source identity; the record format tag is the producer.
pub fn Build_Bundle_Marker(
	Namespace: &str,

	Fingerprint: &str,

	Format: &str,
) -> Result<Key, String> {
	Address::New(Namespace, Fingerprint, Format, Fingerprint)?.Key()
}

/// Maintain frontend marker key.
pub fn Build_Frontend_Marker(
	Namespace: &str,

	Slot: &str,

	Format: &str,

	Fingerprint: &str,
) -> Result<Key, String> {
	Address::New(Namespace, Slot, Format, Fingerprint)?.Key()
}

/// Performance report store key.
pub fn Performance_Store(Namespace: &str, Name: &str) -> Result<Key, String> {
	let Producer = crate::Digest::Text::Fn(PERFORMANCE_PRODUCER);

	let Source = crate::Digest::Text::Fn(PERFORMANCE_SOURCE);

	Address::New(Namespace, Name, &Producer, &Source)?.Key()
}

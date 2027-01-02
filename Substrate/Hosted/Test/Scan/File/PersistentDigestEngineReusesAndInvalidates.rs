//! # Hosted::Test::Scan::File::PersistentDigestEngineReusesAndInvalidates: persistent
//! file-digest engine reuse, invalidation and error parity
//!
//! ## Contract
//!
//! - `Scan::File::Digest_With` MUST return the exact `Hosted::Digest::Bytes`
//!   digest and length for `Off`, `Auto` and `Verify` policy modes, persist one
//!   `Hosted::Cache::Manager` entry per normalized path in namespace
//!   `derivation-digest` with producer `land.derivation-digest-cache/1`, the path
//!   text as name, its `Digest::Bytes` as source and the flattened stamp plus
//!   `SHA256`/`Bytes` payload, reuse it across `Scan::File::Clear_Digest_Memo`,
//!   and recompute and repair it when the file changes or in `Verify` mode.
//! - `Scan::File::Digest`, `Digest::File::Fn` and `Digest_With` MUST agree on
//!   the same file and preserve the raw I/O error and the
//!   `<path>: read <path>: <error>` message.
//!
//! ## Limits
//!
//! - Temporary trees and cache roots only; the shared process digest memo is
//!   cleared before and after the body.

/// The persistent file-digest engine preserves bytes, reuses records and
/// invalidates changed files.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanDigestEngine");

	let Cache = Root.join("cache");

	let File = Root.join("blob.bin");

	std::fs::write(&File, b"alpha").expect("write");

	Scan::File::Clear_Digest_Memo();

	let Expected = (Hosted::Digest::Bytes::Fn(b"alpha"), 5);

	let Auto = Scan::File::Digest_Policy {
		Mode: Scan::File::Digest_Mode::Auto,

		Root: Some(Cache.clone()),
	};

	let Off = Scan::File::Digest_Policy {
		Mode: Scan::File::Digest_Mode::Off,

		Root: Some(Cache.clone()),
	};

	let Verify = Scan::File::Digest_Policy {
		Mode: Scan::File::Digest_Mode::Verify,

		Root: Some(Cache.clone()),
	};

	let Manager = Hosted::Cache::Manager::Manager::New(
		&Cache,
		Hosted::Cache::Policy::CachePolicyRow::Persistent(),
	);

	let Digest_Entries = || -> Vec<Hosted::Cache::Entry::Entry> {
		Manager
			.Entries()
			.into_iter()
			.filter(|Each| {
				Each.Namespace
					== Hosted::Cache::Family::DERIVATION_DIGEST_NAMESPACE
			})
			.collect()
	};

	// Off hashes the raw path and writes no persistent record.
	assert_eq!(Scan::File::Digest_With(&Off, &File).expect("off"), Expected);

	assert!(!Cache.exists());

	assert!(Digest_Entries().is_empty());

	// Auto cold computes the exact digest and records one persistent entry.
	assert_eq!(Scan::File::Digest_With(&Auto, &File).expect("cold"), Expected);

	assert_eq!(Scan::File::Digest(&File).expect("scan digest"), Expected);

	assert_eq!(Hosted::Digest::File::Fn(&File).expect("digest file"), Expected.0);

	let Entries = Digest_Entries();

	assert_eq!(Entries.len(), 1);

	assert_eq!(Entries[0].Producer, "land.derivation-digest-cache/1");

	assert_eq!(
		Hosted::Cache::Family::DERIVATION_DIGEST_SCHEMA,
		Entries[0].Producer
	);

	let Name = std::path::absolute(&File)
		.expect("absolute path")
		.to_string_lossy()
		.into_owned();

	assert_eq!(Entries[0].Name, Name);

	assert_eq!(Entries[0].Source, Hosted::Digest::Bytes::Fn(Name.as_bytes()));

	let Record: serde_json::Value = Entries[0].Payload.clone();

	assert_eq!(Record["SHA256"].as_str(), Some(Expected.0.as_str()));

	assert_eq!(Record["Bytes"].as_u64(), Some(5));

	assert_eq!(Record["Size"].as_u64(), Some(5));

	assert_eq!(Record["Is_File"].as_bool(), Some(true));

	assert_eq!(Record["Trusted"].as_bool(), Some(true));

	// Clearing the process memo still reuses the persistent record.
	Scan::File::Clear_Digest_Memo();

	assert_eq!(Scan::File::Digest_With(&Auto, &File).expect("persisted"), Expected);

	assert_eq!(Digest_Entries().len(), 1);

	// A changed file invalidates and repairs the same slot.
	std::fs::write(&File, b"beta-plus").expect("rewrite");

	let Changed = (Hosted::Digest::Bytes::Fn(b"beta-plus"), 9);

	assert_eq!(Scan::File::Digest_With(&Auto, &File).expect("changed"), Changed);

	assert_eq!(
		Scan::File::Digest_With(&Auto, &File).expect("changed warm"),
		Changed
	);

	let Entries = Digest_Entries();

	assert_eq!(Entries.len(), 1);

	let Record: serde_json::Value = Entries[0].Payload.clone();

	assert_eq!(Record["SHA256"].as_str(), Some(Changed.0.as_str()));

	assert_eq!(Record["Bytes"].as_u64(), Some(9));

	// Verify recomputes the raw digest and repairs the record.
	std::fs::write(&File, b"gamma").expect("rewrite again");

	let Verified = (Hosted::Digest::Bytes::Fn(b"gamma"), 5);

	assert_eq!(Scan::File::Digest_With(&Verify, &File).expect("verify"), Verified);

	let Entries = Digest_Entries();

	assert_eq!(Entries.len(), 1);

	let Record: serde_json::Value = Entries[0].Payload.clone();

	assert_eq!(Record["SHA256"].as_str(), Some(Verified.0.as_str()));

	assert_eq!(Record["Bytes"].as_u64(), Some(5));

	// A missing path keeps the raw I/O error and the Digest::File message.
	let Missing = Root.join("missing.bin");

	assert_eq!(
		Scan::File::Digest_With(&Auto, &Missing)
			.expect_err("missing file")
			.kind(),
		std::io::ErrorKind::NotFound
	);

	let Err(Raw) = Scan::File::Digest(&Missing) else {
		panic!("missing file must be refused");
	};

	let Err(Refused) = Hosted::Digest::File::Fn(&Missing) else {
		panic!("missing file must be refused");
	};

	assert_eq!(
		Refused,
		format!("{}: read {}: {Raw}", Missing.display(), Missing.display())
	);

	Hosted::Derivation::Incremental::Clear(&Cache);

	Scan::File::Clear_Digest_Memo();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;

//! # Hosted::Test::StageCache::Identity::CacheFamilyKeysMatchLegacyKeyBytes: cache address and family keys preserve every legacy key byte
//!
//! ## Contract
//!
//! - `Hosted::Cache::Family` MUST build the exact same `Key` bytes (namespace,
//!   name, producer, source and slot path) as the low-level `Key::Of` convention
//!   for every family: Stage (`Digest::Parts` producer/source), Scan parsed and
//!   directory (`collector-scan`), Derivation key and digest (`derivation-key`
//!   and `derivation-digest`), Merkle node (`provenance-merkle`), Eliminate
//!   emit, Build bundle and frontend markers (`FORMAT` producer/source) and
//!   Performance store (`Digest::Text` producer/source).
//! - `Hosted::Cache::Address::New` MUST validate exactly like `Key::Of` (same
//!   error text), `Valid` MUST mirror that validation and `Key` MUST lower to
//!   the same key.
//!
//! ## Limits
//!
//! - Pure key identity; no cache manager, file system or entry payload.

/// Cache address and family key builders preserve every legacy key byte.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	// Stage: producer and source through Digest::Parts.
	let Producer = Hosted::Digest::Parts::Fn(&[
		"land.stage-cache-producer/1",
		"stage",
		"slot",
		"generator/1",
	]);

	let Source = Hosted::Digest::Parts::Fn(&[
		"land.stage-cache-source/1",
		"input-a",
		"configuration-a",
	]);

	let Expected_Stage = Hosted::Cache::Key::Key::Of("stage", "slot", &Producer, &Source)
		.expect("legacy stage key");

	let Identity = Hosted::Stage::Cache::Identity::New("stage", "slot", "generator/1")
		.With_Input("input-a")
		.With_Configuration("configuration-a");

	assert_eq!(Identity.Key().expect("identity key"), Expected_Stage);

	assert_eq!(
		Hosted::Cache::Family::Stage(
			"stage", "slot", "generator/1", "input-a", "configuration-a"
		)
		.expect("family stage key"),
		Expected_Stage
	);

	// Address lowers to the same key as Key::Of.
	let Address = Hosted::Cache::Address::Address::New("stage", "slot", &Producer, &Source)
		.expect("stage address");

	assert!(Address.Valid());

	assert_eq!(Address.Key().expect("address key"), Expected_Stage);

	assert_eq!(Address.Key().expect("address key").Slot_Of(), Expected_Stage.Slot_Of());

	// Scan parsed and directory keys under collector-scan.
	let Parsed = Hosted::Cache::Family::Scan_Parsed("json", "/w/a.json", "source-1")
		.expect("scan parsed key");

	assert_eq!(
		Parsed,
		Hosted::Cache::Key::Key::Of(
			"collector-scan",
			"json|/w/a.json",
			"land.scan.parsed/1",
			"source-1",
		)
		.expect("legacy parsed key")
	);

	assert_eq!(Parsed.Namespace, Hosted::Scan::Cache::Namespace);

	assert_eq!(Parsed.Producer, Hosted::Scan::Cache::Parsed_Producer);

	let Directory = Hosted::Cache::Family::Scan_Directory("/w/dir", "fingerprint-1")
		.expect("scan directory key");

	assert_eq!(
		Directory,
		Hosted::Cache::Key::Key::Of(
			"collector-scan",
			"directory|/w/dir",
			"land.scan.directory/1",
			"fingerprint-1",
		)
		.expect("legacy directory key")
	);

	assert_eq!(Directory.Producer, Hosted::Scan::Cache::Directory_Producer);

	// Derivation base-key and file-digest cache keys.
	let Derivation_Key = Hosted::Cache::Family::Derivation_Key("slot", "signature-1")
		.expect("derivation key");

	assert_eq!(
		Derivation_Key,
		Hosted::Cache::Key::Key::Of(
			"derivation-key",
			"slot",
			"land.derivation-key-cache/1",
			"signature-1",
		)
		.expect("legacy derivation key")
	);

	assert_eq!(Hosted::Derivation::Incremental::KEY_CACHE_NAMESPACE, "derivation-key");

	assert_eq!(Hosted::Derivation::Incremental::KEY_RECORD_SCHEMA, "land.derivation-key-cache/1");

	let Path_Text = "/w/a.txt";

	let Derivation_Digest = Hosted::Cache::Family::Derivation_Digest(std::path::Path::new(Path_Text))
		.expect("derivation digest key");

	assert_eq!(
		Derivation_Digest,
		Hosted::Cache::Key::Key::Of(
			"derivation-digest",
			Path_Text,
			"land.derivation-digest-cache/1",
			&Hosted::Digest::Bytes::Fn(Path_Text.as_bytes()),
		)
		.expect("legacy derivation digest key")
	);

	assert_eq!(Hosted::Derivation::Incremental::DIGEST_CACHE_NAMESPACE, "derivation-digest");

	assert_eq!(Hosted::Derivation::Incremental::DIGEST_RECORD_SCHEMA, "land.derivation-digest-cache/1");

	// Provenance Merkle node cache.
	let Merkle = Hosted::Cache::Family::Merkle_Node("content-key").expect("merkle key");

	assert_eq!(
		Merkle,
		Hosted::Cache::Key::Key::Of(
			"provenance-merkle",
			"content-key",
			"land.provenance-merkle-node/1",
			"content-key",
		)
		.expect("legacy merkle key")
	);

	// Eliminate emit-cache record.
	let Emit = Hosted::Cache::Family::Eliminate_Emit(
		"eliminate-emit",
		"out/A.rs",
		"land-emit-cache/3",
		"input-digest",
	)
	.expect("emit key");

	assert_eq!(
		Emit,
		Hosted::Cache::Key::Key::Of(
			"eliminate-emit",
			"out/A.rs",
			"land-emit-cache/3",
			"input-digest",
		)
		.expect("legacy emit key")
	);

	// Build bundle marker: the input fingerprint is the slot name and source.
	let Bundle = Hosted::Cache::Family::Build_Bundle_Marker(
		"maintain-bundle",
		"identity-fingerprint",
		"land-bundle-cache/2",
	)
	.expect("bundle key");

	assert_eq!(
		Bundle,
		Hosted::Cache::Key::Key::Of(
			"maintain-bundle",
			"identity-fingerprint",
			"land-bundle-cache/2",
			"identity-fingerprint",
		)
		.expect("legacy bundle key")
	);

	// Build frontend marker.
	let Frontend = Hosted::Cache::Family::Build_Frontend_Marker(
		"maintain-frontend",
		"frontend",
		"land-frontend-cache/3",
		"fingerprint",
	)
	.expect("frontend key");

	assert_eq!(
		Frontend,
		Hosted::Cache::Key::Key::Of(
			"maintain-frontend",
			"frontend",
			"land-frontend-cache/3",
			"fingerprint",
		)
		.expect("legacy frontend key")
	);

	// Performance report store: Digest::Text producer and source tags.
	let Performance = Hosted::Cache::Family::Performance_Store("performance", "baseline")
		.expect("performance key");

	assert_eq!(
		Performance,
		Hosted::Cache::Key::Key::Of(
			"performance",
			"baseline",
			&Hosted::Digest::Text::Fn("land.performance.producer/1"),
			&Hosted::Digest::Text::Fn("land.performance.source/1"),
		)
		.expect("legacy performance key")
	);

	// Address validation mirrors Key::Of error text.
	assert_eq!(
		Hosted::Cache::Address::Address::New("Bad/Namespace", "n", "p", "s")
			.expect_err("bad namespace"),
		Hosted::Cache::Key::Key::Of("Bad/Namespace", "n", "p", "s")
			.expect_err("legacy bad namespace")
	);

	assert_eq!(
		Hosted::Cache::Address::Address::New("ok", "n", "p", "")
			.expect_err("empty source"),
		Hosted::Cache::Key::Key::Of("ok", "n", "p", "")
			.expect_err("legacy empty source")
	);

	let Valid = Hosted::Cache::Address::Address::New("ok", "n", "p", "s")
		.expect("valid address");

	assert!(Valid.Valid());

	assert_eq!(
		Valid.Key().expect("lowered key"),
		Hosted::Cache::Key::Key::Of("ok", "n", "p", "s").expect("legacy valid key")
	);

	let Empty_Source = Hosted::Cache::Address::Address {
		Namespace: String::from("ok"),

		Name: String::from("n"),

		Producer: String::from("p"),

		Source: String::new(),
	};

	assert!(!Empty_Source.Valid());

	assert!(Empty_Source.Key().is_err());
}

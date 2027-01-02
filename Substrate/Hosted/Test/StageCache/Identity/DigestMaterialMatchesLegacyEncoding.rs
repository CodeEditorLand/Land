//! # Hosted::Test::StageCache::Identity::DigestMaterialMatchesLegacyEncoding: digest material golden bytes
//!
//! ## Contract
//!
//! - `Hosted::Digest::{Text, Parts, Certificate_Rows, Row_Map, Key_Parts}` MUST
//!   keep the exact legacy golden hex text for known inputs and equal the
//!   retained views `Stage::{Digest_Text, Digest_Parts, Digest_Rows}`,
//!   `Drift::RowSet::Struct::Digest` and `Derivation::Key::Of`.
//! - `Parts` MUST be order-sensitive; `Certificate_Rows` MUST be
//!   order-independent over its input rows; the empty row set and empty key
//!   parts MUST equal the `Digest::Bytes` digest of the empty material.
//!
//! ## Limits
//!
//! - Golden vectors only; no file, tree or glob digests here.

/// Digest material owners keep the exact legacy encodings and golden digests.
#[test]
fn Fn() {
	let _Serial = TestSupport::Serial::Fn();

	// Text.
	let Text = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

	assert_eq!(Hosted::Digest::Text::Fn("abc"), Text);

	assert_eq!(Hosted::Digest::Text::Fn("abc"), Hosted::Digest::Bytes::Fn(b"abc"));

	assert_eq!(Hosted::Digest::Text::Fn("abc"), Hosted::Stage::Digest_Text("abc"));

	assert_eq!(
		Hosted::Digest::Text::Fn(""),
		Hosted::Digest::Bytes::Fn(b"")
	);

	// Parts: big-endian 64-bit length-prefixed text under land.stage-parts/1.
	let Parts = ["alpha", "beta"];

	let Parts_Expected = "fb5837e1436ced20d4c5d1c84fe09bd111a9a30bb592d516d73cdd14a9fe66ed";

	assert_eq!(Hosted::Digest::Parts::Fn(&Parts), Parts_Expected);

	assert_eq!(
		Hosted::Digest::Parts::Fn(&Parts),
		Hosted::Stage::Digest_Parts(&Parts)
	);

	assert_ne!(
		Hosted::Digest::Parts::Fn(&Parts),
		Hosted::Digest::Parts::Fn(&["beta", "alpha"])
	);

	assert_eq!(
		Hosted::Digest::Parts::Fn(&[]),
		Hosted::Digest::Bytes::Fn(b"land.stage-parts/1\0")
	);

	// Certificate rows: sorted rows under land.stage-rows/1.
	let Rows = vec![
		DigestRow {
			Path: String::from("b.txt"),

			Kind: String::from("File"),

			SHA256: String::from(
				"2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
			),

			Bytes: 5,

			Policy: String::from("CheckedIn"),
		},

		DigestRow {
			Path: String::from("a.txt"),

			Kind: String::from("File"),

			SHA256: "0".repeat(64),

			Bytes: 3,

			Policy: String::new(),
		},
	];

	let Rows_Expected = "4ec7cd652d0e245d282650cbb7c3905f7f29ef3610805e5412c6ebdbd9a97a8e";

	assert_eq!(Hosted::Digest::Certificate_Rows::Fn(&Rows), Rows_Expected);

	let mut Reversed = Rows.clone();

	Reversed.reverse();

	assert_eq!(Hosted::Digest::Certificate_Rows::Fn(&Reversed), Rows_Expected);

	assert_eq!(
		Hosted::Digest::Certificate_Rows::Fn(&Rows),
		Hosted::Stage::Digest_Rows(&Rows)
	);

	assert_eq!(
		Hosted::Digest::Certificate_Rows::Fn(&[]),
		Hosted::Digest::Bytes::Fn(b"land.stage-rows/1\0")
	);

	// Row map: sorted key NUL value digest LF.
	let mut Map = bbtree::unsync::BBTreeMap::new();

	Map.insert(String::from("b"), String::from("two"));

	Map.insert(String::from("a"), String::from("1"));

	let Map_Expected = "0a749386857fd4f10c1af7050c2ccb4bac8eafa4850f0cdc208b74fc9230a376";

	assert_eq!(Hosted::Digest::Row_Map::Fn(&Map), Map_Expected);

	assert_eq!(
		Hosted::Digest::Row_Map::Fn(&Map),
		Hosted::Derivation::Drift::RowSet::Struct::Digest(&Map)
	);

	assert_eq!(
		Hosted::Digest::Row_Map::Fn(&bbtree::unsync::BBTreeMap::new()),
		Hosted::Digest::Bytes::Fn(b"")
	);

	// Key parts: little-endian 64-bit length-prefixed byte parts.
	let Key_Parts: [&[u8]; 2] = [b"one", b"two"];

	let Key_Expected = "a5aceaae72938b67ddf03e38544ea0dc5d3b7405e22beb483bafebd681804590";

	assert_eq!(Hosted::Digest::Key_Parts::Fn(&Key_Parts), Key_Expected);

	assert_eq!(
		Hosted::Digest::Key_Parts::Fn(&Key_Parts),
		Hosted::Derivation::Key::Of(&Key_Parts).As_Str()
	);

	assert_eq!(
		Hosted::Digest::Key_Parts::Fn(&[]),
		Hosted::Digest::Bytes::Fn(b"")
	);
}

use Hosted::Certificate::DigestRow;

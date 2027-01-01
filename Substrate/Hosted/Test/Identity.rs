//! # Hosted::Test::Identity: typed identity, UUID/random, counter and FNV gates
//!
//! ## Contract
//!
//! - `Identity::{RequestID, SessionID, RunID, CorrelationID}` MUST preserve
//!   parsed text, refuse blank text and mint distinct random UUID v4 values.
//! - `Identity::CorrelationID::Next` MUST mint `<prefix>-<salt>-<counter>` with
//!   one shared salt and strictly increasing counters.
//! - `Identity::Counter` MUST start at zero, return one on the first `Next` and
//!   keep increasing across threads.
//! - `Identity::UUID::Mint` MUST produce lowercase hyphenated version-4 UUIDs
//!   that `UUID::Is_Valid` accepts.
//! - `Identity::UUID::Mint_Simple` MUST produce the same version-4 UUID without
//!   hyphens (32 lowercase hex characters) that `UUID::Is_Valid` accepts.
//! - `Identity::Random` MUST return the requested number of bytes and lowercase
//!   hex text of twice that length.
//! - `Digest::Fnv32` and `Digest::Fnv64` MUST match the standard FNV-1a test
//!   vectors and stay deterministic.
//! - `Digest::Fnv64::Value` MUST equal the numeric value of
//!   `Digest::Fnv64::Fn`.
//! - `Digest::Fnv64::Struct`, `Read_Into` and `Format` MUST stream files and
//!   ordered chunks to the same lowercase hex digest as `Fn` over the
//!   concatenated bytes.
//! - `Digest::HMAC::Sign` MUST match the RFC 4231 HMAC-SHA256 vectors
//!   (including a key longer than the 64-byte block) and `Digest::HMAC::Verify`
//!   MUST accept only the matching tag.
//!
//! ## Limits
//!
//! - Random-minting tests assert shape, uniqueness and monotonicity; they do
//!   not assert random byte values.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

#[test]
fn Identity_Types_Preserve_Text_And_Refuse_Blank() {

	assert_eq!(
		Identity::RequestID::Parse("req-1").map(|Value| Value.Into_String()),

		Some("req-1".to_string())
	);

	assert_eq!(
		Identity::SessionID::Parse("  ").map(|Value| Value.Into_String()),

		None
	);

	assert!(Identity::RunID::from_str("").is_err());

	assert_eq!(
		Identity::CorrelationID::from_str("corr-1")
			.expect("non-blank id")
			.As_Str(),

		"corr-1"
	);

	assert!(Identity::RequestID::try_from(String::new()).is_err());
}

#[test]
fn Identity_Types_Mint_Distinct_UUID_V4_Values() {

	let Request = Identity::RequestID::Mint();

	let Session = Identity::SessionID::Mint();

	let Run = Identity::RunID::Mint();

	let Correlation = Identity::CorrelationID::Mint();

	for Value in
		[Request.As_Str(), Session.As_Str(), Run.As_Str(), Correlation.As_Str()]
	{
		assert!(Identity::UUID::Is_Valid(Value));

		assert_eq!(Value.len(), 36);

		assert_eq!(Value.as_bytes()[14], b'4');
	}

	assert_ne!(Request.As_Str(), Session.As_Str());

	assert_ne!(Session.As_Str(), Run.As_Str());

	assert_ne!(Run.As_Str(), Correlation.As_Str());
}

#[test]
fn Identity_UUID_Mints_And_Validates() {

	let Value = Identity::UUID::Mint();

	assert!(Identity::UUID::Is_Valid(&Value));

	assert!(Identity::UUID::Is_Valid(&Value.to_uppercase()));

	assert!(!Identity::UUID::Is_Valid("not-a-uuid"));
}

#[test]
fn Identity_UUID_Mint_Simple_Is_Compact_UUID_V4() {

	let Simple = Identity::UUID::Mint_Simple();

	assert_eq!(Simple.len(), 32);

	assert!(Identity::UUID::Is_Valid(&Simple));

	assert!(Simple.chars().all(|Character| {
		Character.is_ascii_hexdigit() && !Character.is_ascii_uppercase()
	}));

	assert_eq!(Simple.as_bytes()[12], b'4');

	assert_ne!(Simple, Identity::UUID::Mint_Simple());
}

#[test]
fn Identity_Correlation_Next_Is_Salted_And_Monotonic() {

	let First = Identity::CorrelationID::Next("wind");

	let Second = Identity::CorrelationID::Next("wind");

	let FirstParts = First.As_Str().split('-').collect::<Vec<_>>();

	let SecondParts = Second.As_Str().split('-').collect::<Vec<_>>();

	assert_eq!(FirstParts.len(), 3);

	assert_eq!(SecondParts.len(), 3);

	assert_eq!(FirstParts[0], "wind");

	assert_eq!(FirstParts[1], SecondParts[1]);

	assert_eq!(FirstParts[1].len(), 8);

	assert!(
		FirstParts[1].chars().all(|Character| Character.is_ascii_hexdigit())
	);

	assert!(
		SecondParts[1].chars().all(|Character| Character.is_ascii_hexdigit())
	);

	let FirstCount = FirstParts[2].parse::<u64>().expect("counter");

	let SecondCount = SecondParts[2].parse::<u64>().expect("counter");

	assert!(SecondCount > FirstCount);
}

#[test]
fn Identity_Counter_Is_Monotonic_Across_Threads() {

	let Counter = Arc::new(Identity::Counter::New());

	assert_eq!(Counter.Current(), 0);

	assert_eq!(Counter.Next(), 1);

	assert_eq!(Counter.Next(), 2);

	assert_eq!(Counter.Current(), 2);

	let Shared = Arc::clone(&Counter);

	let Workers = (0..4)
		.map(|_| {
			let Handle = Arc::clone(&Shared);

			thread::spawn(move || {
				(0..100).map(|_| Handle.Next()).collect::<Vec<_>>()
			})
		})
		.collect::<Vec<_>>();

	let mut Values = Workers
		.into_iter()
		.flat_map(|Worker| Worker.join().expect("worker"))
		.collect::<Vec<_>>();

	Values.sort_unstable();

	assert_eq!(Values.first(), Some(&3));

	assert_eq!(Values.last(), Some(&402));

	assert_eq!(Values.len(), 400);

	assert_eq!(Counter.Current(), 402);
}

#[test]
fn Identity_Random_Returns_Requested_Bytes_And_Hex() {

	let Bytes = Identity::Random::Bytes::<7>();

	let Hex = Identity::Random::Hex::<7>();

	assert_eq!(Bytes.len(), 7);

	assert_eq!(Hex.len(), 14);

	assert!(Hex.chars().all(|Character| {
		Character.is_ascii_hexdigit() && !Character.is_ascii_uppercase()
	}));
}

#[test]
fn Digest_Fnv32_Matches_Standard_Vectors() {

	assert_eq!(Digest::Fnv32::Fn(b""), "811c9dc5");

	assert_eq!(Digest::Fnv32::Fn(b"a"), "e40c292c");

	assert_eq!(Digest::Fnv32::Fn(b"foobar"), "bf9cf968");

	assert_eq!(Digest::Fnv32::Fn(b"foobar"), Digest::Fnv32::Fn(b"foobar"));

	assert_ne!(Digest::Fnv32::Fn(b"foobar"), Digest::Fnv32::Fn(b"foobaz"));
}

#[test]
fn Digest_Fnv64_Matches_Standard_Vectors() {

	assert_eq!(Digest::Fnv64::Fn(b""), "cbf29ce484222325");

	assert_eq!(Digest::Fnv64::Fn(b"a"), "af63dc4c8601ec8c");

	assert_eq!(Digest::Fnv64::Fn(b"foobar"), "85944171f73967e8");

	assert_eq!(Digest::Fnv64::Fn(b"foobar"), Digest::Fnv64::Fn(b"foobar"));

	assert_ne!(Digest::Fnv64::Fn(b"foobar"), Digest::Fnv64::Fn(b"foobaz"));
}

#[test]
fn Digest_Fnv64_Value_Matches_Hex_Spelling() {

	for Input in [b"".as_slice(), b"a", b"foobar", b"water-ev"] {
		let Hex = Digest::Fnv64::Fn(Input);

		assert_eq!(format!("{:016x}", Digest::Fnv64::Value::Fn(Input)), Hex);
	}

	assert_eq!(Digest::Fnv64::Value::Fn(b""), 0xCBF29CE484222325);
}

#[test]
fn Digest_HMAC_Matches_RFC4231_Vectors_And_Verifies_Only_The_Match() {

	let Hex = |Bytes: &[u8]| -> String {
		Bytes.iter().map(|Byte| format!("{Byte:02x}")).collect()
	};

	let Long_Key = [0xAAu8; 131];

	let Short_Key = [0x0Bu8; 20];

	let Long_Data = b"This is a test using a larger than block-size key and a larger than block-size data. The key needs to be hashed before being used by the HMAC algorithm.";

	for (Key, Data, Expected) in [
		(
			Short_Key.as_slice(),

			b"Hi There".as_slice(),

			"b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7",
		),

		(
			b"Jefe".as_slice(),

			b"what do ya want for nothing?".as_slice(),

			"5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843",
		),

		(
			Long_Key.as_slice(),

			b"Test Using Larger Than Block-Size Key - Hash Key First"
				.as_slice(),

			"60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54",
		),

		(
			Long_Key.as_slice(),

			Long_Data.as_slice(),

			"9b09ffa71b942fcb27635fbcd5b0e944bfdc63644f0713938a7f51535c3a35e2",
		),
	] {
		let Tag = Digest::HMAC::Sign(Key, Data);

		assert_eq!(Hex(&Tag), Expected);

		assert!(Digest::HMAC::Verify(Key, Data, &Tag));

		assert!(!Digest::HMAC::Verify(Key, Data, &Tag[..31]));

		let mut Flipped = Tag;

		Flipped[0] ^= 0x01;

		assert!(!Digest::HMAC::Verify(Key, Data, &Flipped));

		assert!(!Digest::HMAC::Verify(Key, b"other", &Tag));
	}
}

#[test]
fn Digest_Fnv64_Streams_Large_Files_And_Chunks() {

	let Root = TestSupport::Scratch::Dir::Fn("land-hosted-fnv64", "root");

	let At = Root.join("large.bin");

	let Bytes: Vec<u8> =
		(0..200_000usize).map(|Index| ((Index * 29) % 251) as u8).collect();

	std::fs::write(&At, &Bytes).expect("write large");

	let Expected = Digest::Fnv64::Fn(&Bytes);

	assert_eq!(
		Expected,

		Digest::Fnv64::Format(Digest::Fnv64::Value::Fn(&Bytes))
	);

	let mut Stream = Digest::Fnv64::Fnv64ValueRow::New();

	let Read =
		Digest::Fnv64::Read_Into(&At, &mut Stream).expect("stream large file");

	assert_eq!(Read, Bytes.len() as u64);

	assert_eq!(Expected, Digest::Fnv64::Format(Stream.Finish()));

	let mut Split = Digest::Fnv64::Fnv64ValueRow::New();

	for Chunk in Bytes.chunks(97) {
		Split.Update(Chunk);
	}

	assert_eq!(Expected, Digest::Fnv64::Format(Split.Finish()));

	let mut Missing = Digest::Fnv64::Fnv64ValueRow::New();

	assert!(
		Digest::Fnv64::Read_Into(&Root.join("missing.bin"), &mut Missing)
			.is_err()
	);

	TestSupport::Scratch::Clean::Fn(&Root);
}

use std::{str::FromStr, sync::Arc, thread};

use Hosted::{Digest, Identity};

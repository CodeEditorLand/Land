//! # Hosted::Test::Primitives: shared MIME, glob, backoff, hex and digest gates
//!
//! ## Contract
//!
//! - `MIME` MUST map every canonical row case-insensitively, return `None` for
//!   an unknown extension, isolate the final path segment of a URL, and strip
//!   parameters only in `Bare`.
//! - `Glob::Match` MUST match `*` and `?` over whole Unicode text, including
//!   empty text and trailing `*`.
//! - `Backoff::{Exponential, Millis}` MUST double, clamp to the maximum, and
//!   saturate on a huge attempt without panicking.
//! - `Hex::Decode` MUST round-trip `Hex::Fn`, ignore whitespace, and refuse an
//!   odd digit count or a non-hex character with a descriptive error.
//! - `Digest::Bytes` MUST stay the one SHA-256 byte owner with standard
//!   vectors.
//! - `Digest::Is_Canonical` MUST accept only lowercase 64-digit hex while
//!   `Digest::Is_Valid` MUST accept either case and reject wrong shapes.
//! - `Poison::Recover::Fn` MUST return the guard carried by a `PoisonError`
//!   instead of panicking.
//! - `Text::Next_Char::Fn` MUST advance over ASCII and multibyte characters and
//!   return `None` at the end or inside a UTF-8 character.
//! - `Escape::XML` MUST escape all five predefined XML entities while
//!   `Escape::HTML` MUST leave `'` alone.
//!
//! ## Limits
//!
//! - Pure, in-memory cases only: no filesystem, clock or network.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::{path::Path, time::Duration};

use Hosted::{Backoff, Digest, Escape, Glob, Hex, MIME};

#[test]
fn MIME_Table_Is_Canonical_And_Case_Insensitive() {
	assert_eq!(
		MIME::FromExtension::Fn("js"),
		Some("application/javascript; charset=utf-8")
	);

	assert_eq!(
		MIME::FromExtension::Fn(".MJS"),
		Some("application/javascript; charset=utf-8")
	);

	assert_eq!(
		MIME::FromExtension::Fn("cjs"),
		Some("application/javascript; charset=utf-8")
	);

	assert_eq!(
		MIME::FromExtension::Fn("map"),
		Some("application/json; charset=utf-8")
	);

	assert_eq!(MIME::FromExtension::Fn("woff2"), Some("font/woff2"));

	assert_eq!(
		MIME::FromExtension::Fn("eot"),
		Some("application/vnd.ms-fontobject")
	);

	assert_eq!(
		MIME::FromExtension::Fn("md"),
		Some("text/markdown; charset=utf-8")
	);

	assert_eq!(MIME::FromExtension::Fn("xml"), Some("application/xml"));

	assert_eq!(MIME::FromExtension::Fn("unknown"), None);

	assert_eq!(MIME::FromExtension::Fn(""), None);

	assert_eq!(MIME::FromExtension::Fn("."), None);

	for (Extension, MediaType) in MIME::FromExtension::ROWS {
		assert_eq!(MIME::FromExtension::Fn(Extension), Some(*MediaType));

		let File = format!("asset.{Extension}");

		assert_eq!(MIME::FromPath::Fn(Path::new(&File)), Some(*MediaType));
	}
}

#[test]
fn MIME_Path_URL_And_Bare_Helpers() {
	assert_eq!(
		MIME::FromPath::Fn(Path::new("Page.HTML")),
		Some("text/html; charset=utf-8")
	);

	assert_eq!(MIME::FromPath::Fn(Path::new("no-extension")), None);

	assert_eq!(MIME::FromPath::Fn(Path::new("asset.unknownext")), None);

	assert_eq!(
		MIME::FromURL::Fn("http://localhost:3000/assets/app.js?v=1#x"),
		Some("application/javascript; charset=utf-8")
	);

	assert_eq!(MIME::FromURL::Fn("/assets/font.WOFF2"), Some("font/woff2"));

	assert_eq!(MIME::FromURL::Fn("/assets/photo.png?x=.js"), Some("image/png"));

	assert_eq!(MIME::FromURL::Fn("/assets/no-extension"), None);

	assert_eq!(MIME::FromURL::Fn("http://localhost:3000/"), None);

	assert_eq!(MIME::FromURL::Fn("/assets/trailing."), None);

	assert_eq!(
		MIME::Bare::Fn("application/javascript; charset=utf-8"),
		"application/javascript"
	);

	assert_eq!(MIME::Bare::Fn("image/png"), "image/png");
}

#[test]
fn Glob_Matches_Stars_Questions_And_Unicode() {
	assert!(Glob::Match::Fn("*.ts", "language.ts"));

	assert!(Glob::Match::Fn("**/*.rs", "Source/Library.rs"));

	assert!(Glob::Match::Fn("a?c", "abc"));

	assert!(!Glob::Match::Fn("a?c", "ac"));

	assert!(!Glob::Match::Fn("*.ts", "language.tsx"));

	assert!(Glob::Match::Fn("", ""));

	assert!(!Glob::Match::Fn("", "x"));

	assert!(Glob::Match::Fn("*", ""));

	assert!(Glob::Match::Fn("a*", "a"));

	assert!(Glob::Match::Fn("a**", "abc"));

	assert!(!Glob::Match::Fn("abc", "ab"));

	assert!(!Glob::Match::Fn("?*?", "a"));

	assert!(Glob::Match::Fn("*.文", "name.文"));

	assert!(Glob::Match::Fn("a?c", "a文c"));

	assert!(!Glob::Match::Fn("a?c", "a文文c"));

	assert!(Glob::Match::Fn("localhost:*", "localhost:8080"));
}

#[test]
fn Backoff_Doubles_Clamps_And_Saturates() {
	assert_eq!(Backoff::Millis::Fn(0, 100, 10_000), 100);

	assert_eq!(Backoff::Millis::Fn(1, 100, 10_000), 200);

	assert_eq!(Backoff::Millis::Fn(2, 100, 10_000), 400);

	assert_eq!(Backoff::Millis::Fn(10, 100, 10_000), 10_000);

	assert_eq!(Backoff::Millis::Fn(u32::MAX, 100, 10_000), 10_000);

	assert_eq!(Backoff::Millis::Fn(0, 30_000, 2_000), 2_000);

	assert_eq!(Backoff::Millis::Fn(5, 0, 10_000), 0);

	assert_eq!(Backoff::Millis::Fn(5, 100, 0), 0);

	assert_eq!(
		Backoff::Exponential::Fn(
			0,
			Duration::from_millis(100),
			Duration::from_secs(10)
		),
		Duration::from_millis(100)
	);

	assert_eq!(
		Backoff::Exponential::Fn(
			2,
			Duration::from_millis(100),
			Duration::from_secs(10)
		),
		Duration::from_millis(400)
	);

	assert_eq!(
		Backoff::Exponential::Fn(
			10,
			Duration::from_millis(100),
			Duration::from_secs(10)
		),
		Duration::from_secs(10)
	);

	assert_eq!(
		Backoff::Exponential::Fn(
			u32::MAX,
			Duration::from_nanos(1),
			Duration::from_secs(1)
		),
		Duration::from_secs(1)
	);

	assert_eq!(
		Backoff::Exponential::Fn(
			3,
			Duration::from_secs(30),
			Duration::from_secs(2)
		),
		Duration::from_secs(2)
	);
}

#[test]
fn Hex_Decodes_And_Refuses_Malformed_Text() {
	assert_eq!(Hex::Fn(&[0xDE, 0xAD, 0xBE, 0xEF]), "deadbeef");

	assert_eq!(Hex::Decode::Fn("48656c6C6f").unwrap(), b"Hello".as_slice());

	assert_eq!(
		Hex::Decode::Fn("48 65\n6c\t6c 6f").unwrap(),
		b"Hello".as_slice()
	);

	assert_eq!(Hex::Decode::Fn("").unwrap(), Vec::<u8>::new());

	let All:Vec<u8> = (0..=255u8).collect();

	assert_eq!(Hex::Decode::Fn(&Hex::Fn(&All)).unwrap(), All);

	let Odd = Hex::Decode::Fn("abc").unwrap_err();

	assert!(Odd.contains("odd number of digits"), "{Odd}");

	let Invalid = Hex::Decode::Fn("zz").unwrap_err();

	assert!(Invalid.contains("invalid hex digit 'z'"), "{Invalid}");
}

#[test]
fn Digest_Bytes_Keeps_The_Standard_Vectors() {
	assert_eq!(
		Digest::Bytes::Fn(b""),
		"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
	);

	assert_eq!(
		Digest::Bytes::Fn(b"abc"),
		"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
	);

	assert_eq!(
		Digest::Bytes::Fn(
			b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
		),
		"248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
	);

	assert_eq!(
		Digest::Bytes::Fn(b"The quick brown fox jumps over the lazy dog"),
		"d7a8fbb307d7809469ca9abcb0082e4f8d5651e46d3cdb762d02d0bf37c9e592"
	);
}

#[test]
fn Poison_Recover_Returns_The_Guard() {
	let Lock = std::sync::Mutex::new(5u32);

	let Guard = Lock.lock().expect("lock");

	let Recovered =
		Hosted::Poison::Recover::Fn(std::sync::PoisonError::new(Guard));

	assert_eq!(*Recovered, 5);

	let Rw = std::sync::RwLock::new(String::from("state"));

	let Read = Rw.read().expect("read");

	let Recovered =
		Hosted::Poison::Recover::Fn(std::sync::PoisonError::new(Read));

	assert_eq!(*Recovered, "state");
}

#[test]
fn Next_Char_Is_Checked_And_Unicode_Aware() {
	assert_eq!(Hosted::Text::Next_Char::Fn("a文z", 0), Some(('a', 1)));

	assert_eq!(Hosted::Text::Next_Char::Fn("a文z", 1), Some(('文', 3)));

	assert_eq!(Hosted::Text::Next_Char::Fn("a文z", 4), Some(('z', 1)));

	assert_eq!(Hosted::Text::Next_Char::Fn("a文z", 5), None);

	assert_eq!(Hosted::Text::Next_Char::Fn("a文z", 2), None);

	assert_eq!(Hosted::Text::Next_Char::Fn("", 0), None);

	assert_eq!(Hosted::Text::Next_Char::Fn("a", 2), None);
}

#[test]
fn Escape_Owns_HTML_And_XML_Entities() {
	assert_eq!(
		Escape::HTML::Fn("<a href=\"x\">a & 'b'</a>"),
		"&lt;a href=&quot;x&quot;&gt;a &amp; 'b'&lt;/a&gt;"
	);

	assert_eq!(
		Escape::XML::Fn("<a href=\"x\">a & 'b'</a>"),
		"&lt;a href=&quot;x&quot;&gt;a &amp; &apos;b&apos;&lt;/a&gt;"
	);

	assert_eq!(Escape::XML::Fn("plain"), "plain");

	assert_eq!(Escape::XML::Fn("&amp;"), "&amp;amp;");
}

#[test]
fn Digest_Validators_Check_Shape_Only() {
	let Canonical =
		"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

	assert!(Digest::Is_Canonical::Fn(Canonical));

	assert!(Digest::Is_Valid::Fn(Canonical));

	let Upper = Canonical.to_ascii_uppercase();

	assert!(Digest::Is_Valid::Fn(&Upper));

	assert!(!Digest::Is_Canonical::Fn(&Upper));

	assert!(!Digest::Is_Valid::Fn(""));

	assert!(!Digest::Is_Valid::Fn(&"a".repeat(63)));

	assert!(!Digest::Is_Valid::Fn(&"a".repeat(65)));

	assert!(!Digest::Is_Valid::Fn(&"g".repeat(64)));

	assert!(!Digest::Is_Valid::Fn(&"é".repeat(32)));
}

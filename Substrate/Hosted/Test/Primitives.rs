//! # Hosted::Test::Primitives: shared MIME, glob, backoff, hex and digest gates
//!
//! ## Contract
//!
//! - `MIME` MUST map every canonical row case-insensitively, return `None` for
//!   an unknown extension, isolate the final path segment of a URL, and strip
//!   parameters only in `Bare`.
//! - `Glob::Match` MUST match `*` and `?` over whole Unicode text, including
//!   empty text and trailing `*`.
//! - `Glob::Match_Escaped` MUST treat `\*`, `\?`, `\\` and any other escaped
//!   character literally, keep a trailing `\` literal, and keep `*`/`?`
//!   wildcards Unicode-aware.
//! - `Glob::Match_Segments` MUST let `**` span zero or more segments, delegate
//!   other segments to `Match_Escaped`, and match an empty pattern only against
//!   an empty entry.
//! - `Backoff::{Exponential, Millis}` MUST double, clamp to the maximum, and
//!   saturate on a huge attempt without panicking.
//! - `Hex::Decode` MUST round-trip `Hex::Fn`, ignore whitespace, and refuse an
//!   odd digit count or a non-hex character with a descriptive error.
//! - `Hex::Decode::Strict` MUST accept only contiguous hex digits and refuse
//!   whitespace.
//! - `Digest::Bytes` MUST stay the one SHA-256 byte owner with standard
//!   vectors.
//! - `Digest::SHA512` MUST keep the standard unkeyed SHA-512 vectors.
//! - `Digest::Stream` MUST equal `Digest::Bytes` over the concatenated chunks
//!   regardless of how the bytes are split across `Update` calls; its `Writer`
//!   adapter MUST hash every written chunk and its `Reader` adapter MUST hash
//!   every read chunk into the same digest with the byte count.
//! - `Digest::Stream::Read_Text` MUST stream valid UTF-8 text to the same
//!   digest and byte length as `Digest::Bytes` over its bytes, accept multibyte
//!   characters split across chunk boundaries, and refuse invalid UTF-8 with
//!   `InvalidData`.
//! - `Digest::Is_Canonical` MUST accept only lowercase 64-digit hex while
//!   `Digest::Is_Valid` MUST accept either case and reject wrong shapes.
//! - `Poison::Recover::Fn` MUST return the guard carried by a `PoisonError`
//!   instead of panicking.
//! - `Text::Next_Char::Fn` MUST advance over ASCII and multibyte characters and
//!   return `None` at the end or inside a UTF-8 character.
//! - `Escape::XML` MUST escape all five predefined XML entities while
//!   `Escape::HTML` MUST leave `'` alone.
//! - `Escape::HTML::With_Apostrophe` MUST escape `'` as `&#39;` and
//!   `Escape::HTML::Entity` MUST be the single source of those spellings.
//! - `Escape::Record` MUST round-trip every string, escape only `\`, tab,
//!   newline and carriage return, and refuse unknown escapes or a trailing
//!   backslash.
//! - `MIME::FromExtension::Bare` MUST equal the canonical row with parameters
//!   removed, for every extension in `ROWS`.
//!
//! ## Limits
//!
//! - Pure, in-memory cases except the streaming digest file tests, which use
//!   temporary files; no clock or network.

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

	let All: Vec<u8> = (0..=255u8).collect();

	assert_eq!(Hex::Decode::Fn(&Hex::Fn(&All)).unwrap(), All);

	let Odd = Hex::Decode::Fn("abc").unwrap_err();

	assert!(Odd.contains("odd number of digits"), "{Odd}");

	let Invalid = Hex::Decode::Fn("zz").unwrap_err();

	assert!(Invalid.contains("invalid hex digit 'z'"), "{Invalid}");

	assert_eq!(
		Hex::Decode::Strict::Fn("48656c6C6f").unwrap(),

		b"Hello".as_slice()
	);

	assert_eq!(Hex::Decode::Strict::Fn("").unwrap(), Vec::<u8>::new());

	assert!(Hex::Decode::Strict::Fn("48 65").is_err());

	assert!(Hex::Decode::Strict::Fn("48\n65").is_err());

	assert!(Hex::Decode::Strict::Fn("abc").is_err());

	assert!(Hex::Decode::Strict::Fn("zz").is_err());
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
fn Digest_SHA512_Keeps_The_Standard_Vectors() {

	assert_eq!(
		Digest::SHA512::Fn(b""),

		"cf83e1357eefb8bdf1542850d66d8007d620e4050b5715dc83f4a921d36ce9ce47d0d13c5d85f2b0ff8318d2877eec2f63b931bd47417a81a538327af927da3e"
	);

	assert_eq!(
		Digest::SHA512::Fn(b"abc"),

		"ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
	);

	assert_eq!(
		Digest::SHA512::Fn(b"The quick brown fox jumps over the lazy dog"),

		"07e547d9586f6a73f73fbac0435ed76951218fb7d0c8d788a309d785436bbb642e93a252a954f23912547d1e8a3b5ed6e1bfd7097821233fa0538f3db854fee6"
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

#[test]
fn Glob_Match_Escaped_Treats_Backslash_As_Escape() {

	assert!(Glob::Match_Escaped::Fn("a\\*b", "a*b"));

	assert!(!Glob::Match_Escaped::Fn("a\\*b", "axb"));

	assert!(Glob::Match_Escaped::Fn("a\\?b", "a?b"));

	assert!(!Glob::Match_Escaped::Fn("a\\?b", "axb"));

	assert!(Glob::Match_Escaped::Fn("a\\\\b", "a\\b"));

	assert!(!Glob::Match_Escaped::Fn("a\\\\b", "ab"));

	assert!(Glob::Match_Escaped::Fn("a\\a", "aa"));

	assert!(!Glob::Match_Escaped::Fn("a\\a", "a\\a"));

	assert!(Glob::Match_Escaped::Fn("trailing\\", "trailing\\"));

	assert!(!Glob::Match_Escaped::Fn("trailing\\", "trailing"));

	assert!(Glob::Match_Escaped::Fn("*.json", "package.json"));

	assert!(Glob::Match_Escaped::Fn("*.json", ".json"));

	assert!(!Glob::Match_Escaped::Fn("*.json", "package.json.bak"));

	assert!(Glob::Match_Escaped::Fn("a*b*c", "axxbyyc"));

	assert!(Glob::Match_Escaped::Fn("a**b", "ab"));

	assert!(Glob::Match_Escaped::Fn("a**b", "axxxb"));

	assert!(Glob::Match_Escaped::Fn("?.txt", "é.txt"));

	assert!(Glob::Match_Escaped::Fn("??.txt", "éé.txt"));

	assert!(!Glob::Match_Escaped::Fn("??.txt", "é.txt"));

	assert!(Glob::Match_Escaped::Fn("a*\\*b", "ax*b"));

	assert!(!Glob::Match_Escaped::Fn("a*\\*b", "axxb"));

	assert!(Glob::Match_Escaped::Fn("*", ""));

	assert!(Glob::Match_Escaped::Fn("", ""));

	assert!(!Glob::Match_Escaped::Fn("", "x"));
}

#[test]
fn Glob_Match_Segments_Spans_Double_Star_Segments() {

	fn Segments(Text: &str) -> Vec<&str> { Text.split('/').collect() }

	let Pattern = Segments;

	let Entry = Segments;

	assert!(Glob::Match_Segments::Fn(
		&Pattern("**/*.rs"),

		&Entry("Source/Library.rs")
	));

	assert!(Glob::Match_Segments::Fn(
		&Pattern("**/main.rs"),

		&Entry("src/main.rs")
	));

	assert!(Glob::Match_Segments::Fn(
		&Pattern("**/main.rs"),

		&Entry("main.rs")
	));

	assert!(Glob::Match_Segments::Fn(&Pattern("docs/**"), &Entry("docs/a.md")));

	assert!(Glob::Match_Segments::Fn(&Pattern("docs/**"), &Entry("docs")));

	assert!(Glob::Match_Segments::Fn(
		&Pattern("src/????.rs"),

		&Entry("src/main.rs")
	));

	assert!(!Glob::Match_Segments::Fn(
		&Pattern("src/???.rs"),

		&Entry("src/main.rs")
	));

	assert!(Glob::Match_Segments::Fn(
		&Pattern("*.json"),

		&Entry("package.json")
	));

	assert!(!Glob::Match_Segments::Fn(&Pattern("*.md"), &Entry("docs/a.md")));

	assert!(Glob::Match_Segments::Fn(&Pattern("a\\*b.txt"), &Entry("a*b.txt")));

	assert!(!Glob::Match_Segments::Fn(&Pattern("a\\*b.md"), &Entry("a*b.txt")));

	assert!(Glob::Match_Segments::Fn(&Pattern("**"), &Entry("a/b/c")));

	assert!(Glob::Match_Segments::Fn(&Pattern("a/**/b"), &Entry("a/b")));

	assert!(Glob::Match_Segments::Fn(&Pattern("a/**/b"), &Entry("a/x/y/b")));

	assert!(!Glob::Match_Segments::Fn(&Pattern("a/**/b"), &Entry("a/x/y/c")));

	assert!(Glob::Match_Segments::Fn(&[], &[]));

	assert!(!Glob::Match_Segments::Fn(&[], &Entry("a")));

	assert!(!Glob::Match_Segments::Fn(&Pattern("a"), &[]));

	assert!(!Glob::Match_Segments::Fn(&Pattern("A"), &Entry("a")));
}

#[test]
fn Escape_HTML_Entity_Table_And_Apostrophe_Variant() {

	assert_eq!(Escape::HTML::Entity::Ampersand, "&amp;");

	assert_eq!(Escape::HTML::Entity::Less_Than, "&lt;");

	assert_eq!(Escape::HTML::Entity::Greater_Than, "&gt;");

	assert_eq!(Escape::HTML::Entity::Quote, "&quot;");

	assert_eq!(Escape::HTML::Entity::Apostrophe, "&#39;");

	assert_eq!(Escape::HTML::Entity::Fn('&'), Some("&amp;"));

	assert_eq!(Escape::HTML::Entity::Fn('x'), None);

	assert_eq!(
		Escape::HTML::With_Apostrophe::Fn("<a href=\"x\">a & 'b'</a>"),

		"&lt;a href=&quot;x&quot;&gt;a &amp; &#39;b&#39;&lt;/a&gt;"
	);

	assert_eq!(
		Escape::HTML::Fn("<a href=\"x\">a & 'b'</a>"),

		"&lt;a href=&quot;x&quot;&gt;a &amp; 'b'&lt;/a&gt;"
	);

	assert_eq!(Escape::HTML::With_Apostrophe::Fn("plain"), "plain");
}

#[test]
fn Escape_Record_Round_Trips_And_Refuses_Unknown_Escapes() {

	assert_eq!(Escape::Record::Fn("a\\b\tc\nd\re"), "a\\\\b\\tc\\nd\\re");

	assert_eq!(
		Escape::Record::Unescape("a\\\\b\\tc\\nd\\re"),

		Some("a\\b\tc\nd\re".to_string())
	);

	for Value in [
		"",

		"plain",

		"a\\b\tc\nd\re",

		"日本語\t\\n",

		"no trailing slash \\",

		"two\\\\slashes",
	] {
		assert_eq!(
			Escape::Record::Unescape(&Escape::Record::Fn(Value)),

			Some(Value.to_string()),

			"{Value:?}"
		);
	}

	assert_eq!(Escape::Record::Unescape("a\\tb"), Some("a\tb".to_string()));

	assert_eq!(Escape::Record::Unescape("a\\xb"), None);

	assert_eq!(Escape::Record::Unescape("a\\"), None);

	assert_eq!(Escape::Record::Unescape("a\\0"), None);

	assert_eq!(Escape::Record::Fn("&<>\"'"), "&<>\"'");
}

#[test]
fn MIME_FromExtension_Bare_Strips_Only_Parameters() {

	assert_eq!(
		MIME::FromExtension::Bare::Fn("js"),

		Some("application/javascript")
	);

	assert_eq!(
		MIME::FromExtension::Bare::Fn(".MJS"),

		Some("application/javascript")
	);

	assert_eq!(MIME::FromExtension::Bare::Fn("json"), Some("application/json"));

	assert_eq!(MIME::FromExtension::Bare::Fn("woff2"), Some("font/woff2"));

	assert_eq!(MIME::FromExtension::Bare::Fn("unknown"), None);

	assert_eq!(MIME::FromExtension::Bare::Fn(""), None);

	assert_eq!(MIME::FromExtension::Bare::Fn("."), None);

	for (Extension, MediaType) in MIME::FromExtension::ROWS {
		assert_eq!(
			MIME::FromExtension::Bare::Fn(Extension),

			Some(MIME::Bare::Fn(*MediaType))
		);
	}
}

#[test]
fn Digest_Stream_Equals_Bytes_For_Every_Chunking() {

	assert_eq!(
		Digest::Stream::DigestStream::New().Finish(),

		Digest::Bytes::Fn(b"")
	);

	let Input = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";

	let Whole = Digest::Bytes::Fn(Input);

	let mut One = Digest::Stream::DigestStream::New();

	One.Update(Input);

	assert_eq!(One.Finish(), Whole);

	let mut Split = Digest::Stream::DigestStream::New();

	for Chunk in Input.chunks(7) {
		Split.Update(Chunk);
	}

	assert_eq!(Split.Finish(), Whole);

	let mut Empty = Digest::Stream::DigestStream::New();

	Empty.Update(b"");

	assert_eq!(Empty.Finish(), Digest::Bytes::Fn(b""));

	let mut Chained = Digest::Stream::DigestStream::New();

	Chained.Update(b"ab").Update(b"c");

	assert_eq!(Chained.Finish(), Digest::Bytes::Fn(b"abc"));

	let mut Writer = Digest::Stream::Writer::New();

	std::io::Write::write_all(&mut Writer, b"ab").unwrap();

	std::io::Write::write_all(&mut Writer, b"c").unwrap();

	assert_eq!(Writer.Finish(), Digest::Bytes::Fn(b"abc"));

	assert_eq!(Digest::Stream::Writer::New().Finish(), Digest::Bytes::Fn(b""));

	let mut Reader = Digest::Stream::Reader::New(&b"abc"[..]);

	let mut Buffer = [0u8; 2];

	let First = std::io::Read::read(&mut Reader, &mut Buffer).unwrap();

	assert_eq!(&Buffer[..First], b"ab");

	let mut Rest = Vec::new();

	std::io::Read::read_to_end(&mut Reader, &mut Rest).unwrap();

	assert_eq!(Rest, b"c");

	assert_eq!(Reader.Finish(), (Digest::Bytes::Fn(b"abc"), 3));
}

#[test]
fn Digest_Stream_Read_Text_Streams_Valid_Utf8_And_Refuses_Invalid() {

	let Root = TestSupport::Scratch::Dir::Fn("land-hosted-stream-text", "root");

	let Text = "éü😀abc\n".repeat(30_000);

	let At = Root.join("large.txt");

	std::fs::write(&At, &Text).expect("write text");

	let (Digest_Text, Bytes) =
		Digest::Stream::Read_Text(&At).expect("stream text");

	assert_eq!(Digest_Text, Digest::Bytes::Fn(Text.as_bytes()));

	assert_eq!(Bytes, Text.len() as u64);

	let Split = Root.join("split.txt");

	let mut Split_Bytes = vec![b'a'; 65_535];

	Split_Bytes.extend_from_slice("é".as_bytes());

	Split_Bytes.extend_from_slice(&vec![b'b'; 70_000]);

	std::fs::write(&Split, &Split_Bytes).expect("write split");

	let (Split_Digest, Split_Bytes_Count) =
		Digest::Stream::Read_Text(&Split).expect("split multibyte text");

	assert_eq!(Split_Digest, Digest::Bytes::Fn(&Split_Bytes));

	assert_eq!(Split_Bytes_Count, Split_Bytes.len() as u64);

	let Invalid = Root.join("invalid.txt");

	let mut Bad = vec![b'a'; 190_000];

	Bad.push(0xFF);

	Bad.extend_from_slice(b"tail");

	std::fs::write(&Invalid, &Bad).expect("write invalid");

	let Error =
		Digest::Stream::Read_Text(&Invalid).expect_err("invalid UTF-8 refused");

	assert_eq!(Error.kind(), std::io::ErrorKind::InvalidData);

	assert!(Error.to_string().contains("valid UTF-8"));

	assert!(Digest::Stream::Read_Text(&Root.join("missing.txt")).is_err());

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn Glob_Compiled_Matches_Linearly_Without_Backtracking() {

	let Long = "a".repeat(2000);

	let Pattern = Glob::Compile::Fn("*a*a*a*a*a*a*a*a*b", true);

	assert!(!Pattern.Matches(&Long));

	assert!(Pattern.Matches(&format!("{Long}b")));

	let Escaped = Glob::Compile::Fn("a\\*b", true);

	assert!(Escaped.Matches("a*b"));

	assert!(!Escaped.Matches("axb"));

	// Without escape semantics a backslash is literal and `*` stays a wildcard.
	let Plain = Glob::Compile::Fn("a\\*b", false);

	assert!(Plain.Matches("a\\xb"));

	assert!(!Plain.Matches("a*b"));

	assert_eq!(Glob::Compile::Fn("a**b", true), Glob::Compile::Fn("a*b", true));

	assert!(Glob::Compile::Fn("??", true).Matches("文é"));

	assert!(!Glob::Compile::Fn("??", true).Matches("文"));

	// Wildcard tokens match literal wildcard characters in the text (the
	// previous greedy loop compared `*` literally before treating it as a
	// star).
	assert!(Glob::Match::Fn("*", "*a"));

	assert!(Glob::Match::Fn("a?c", "a*c"));

	assert!(Glob::Match::Fn("a*c", "a*bc"));

	assert!(Glob::Match_Escaped::Fn("*", "*a"));
}

#[test]
fn Glob_Cache_Is_Bounded_And_Reuses_Compiled_Patterns() {

	Glob::Cache::Clear();

	let First = Glob::Cache::Fn("cache-probe-*.rs", true);

	let Again = Glob::Cache::Fn("cache-probe-*.rs", true);

	assert!(std::sync::Arc::ptr_eq(&First, &Again));

	for Index in 0..(Glob::Cache::Capacity + 32) {
		let Pattern = format!("generated-{Index}-*.bin");

		assert!(
			Glob::Cache::Fn(&Pattern, true)
				.Matches(&format!("generated-{Index}-x.bin"))
		);
	}

	assert!(Glob::Cache::Len() <= Glob::Cache::Capacity);

	assert_eq!(Glob::Cache::Len(), Glob::Cache::Capacity);

	// The least recently used entries were evicted; fresh lookups still work.
	let Evicted = Glob::Cache::Fn("cache-probe-*.rs", true);

	assert!(Evicted.Matches("cache-probe-1.rs"));
}

#[test]
fn Glob_Escape_Round_Trips_Literal_Text() {

	for Text in ["a*b", "a?b", "a\\b", "plain.txt", "**/*"] {
		let Escaped = Glob::Escape::Fn(Text);

		assert!(Glob::Match_Escaped::Fn(&Escaped, Text));

		assert!(!Glob::Match_Escaped::Fn(&Escaped, &format!("{Text}x")));

		assert!(Glob::Match_Segments::Fn(&[Escaped.as_str()], &[Text]));
	}

	assert_eq!(Glob::Escape::Fn("a*b?c\\d"), "a\\*b\\?c\\\\d");

	assert!(!Glob::Match_Escaped::Fn(&Glob::Escape::Fn("a*b"), "axb"));
}

#[test]
fn Glob_Segments_Match_With_Dynamic_Programming() {

	assert!(Glob::Match_Segments::Fn(
		&["a", "**", "**", "b"],

		&["a", "x", "y", "b"]
	));

	assert!(Glob::Match_Segments::Fn(
		&["**", "a", "**", "b", "**"],

		&["a", "b"]
	));

	assert!(!Glob::Match_Segments::Fn(
		&["**", "a", "**", "b", "**"],

		&["a", "x", "y", "c"]
	));

	assert!(Glob::Match_Segments::Fn(&["**"], &[]));

	assert!(!Glob::Match_Segments::Fn(&[], &["a"]));

	assert!(Glob::Match_Segments::Fn(
		&["*", "**", "?.txt"],

		&["docs", "nested", "é.txt"]
	));

	let Many = vec!["**"; 64];

	let Entry = vec!["segment"; 128];

	assert!(Glob::Match_Segments::Fn(&Many, &Entry));
}

#[test]
fn Regex_Compiles_Matches_Finds_Replaces_And_Escapes() {

	assert!(Hosted::Regex::Compile::Fn("^a+$").is_ok());

	assert!(Hosted::Regex::Compile::Fn("(").is_err());

	let Nested = format!("{}a{}", "(".repeat(200), ")".repeat(200));

	assert!(Hosted::Regex::Compile::Fn(&Nested).is_err());

	assert!(Hosted::Regex::Is_Match::Fn("^a+$", "aaa"));

	assert!(!Hosted::Regex::Is_Match::Fn("^a+$", "aab"));

	assert!(!Hosted::Regex::Is_Match::Fn("(", "anything"));

	assert_eq!(
		Hosted::Regex::Find::Fn("[0-9]+", "abc123def"),

		Some(String::from("123"))
	);

	assert_eq!(Hosted::Regex::Find::Fn("[0-9]+", "abc"), None);

	assert_eq!(Hosted::Regex::Replace_All::Fn("[0-9]+", "a1b22", "#"), "a#b#");

	assert_eq!(Hosted::Regex::Replace_All::Fn("(", "a1b22", "#"), "a1b22");

	for Literal in ["a.b*c", "a+b?c", "[x](y){2}", "plain"] {
		let Escaped = Hosted::Regex::Escape::Fn(Literal);

		assert!(Hosted::Regex::Is_Match::Fn(&format!("^{Escaped}$"), Literal));

		assert!(!Hosted::Regex::Is_Match::Fn(
			&format!("^{Escaped}$"),

			&format!("{Literal}x")
		));
	}

	// Rust regex is linear-time: a classic backtracking bomb completes quickly.
	let Bomb = format!("{}!", "a".repeat(2000));

	assert!(!Hosted::Regex::Is_Match::Fn("^(a+)+$", &Bomb));
}

#[test]
fn Regex_Cache_Is_Bounded_And_Reuses_Compiled_Patterns() {

	Hosted::Regex::Cache::Clear();

	let First =
		Hosted::Regex::Cache::Fn("^cache-probe-[0-9]+$").expect("regex");

	let Again =
		Hosted::Regex::Cache::Fn("^cache-probe-[0-9]+$").expect("regex");

	assert!(std::sync::Arc::ptr_eq(&First, &Again));

	assert!(Hosted::Regex::Cache::Fn("(").is_err());

	for Index in 0..(Hosted::Regex::Cache::Capacity + 32) {
		let Pattern = format!("^generated-{Index}-[a-z]+$");

		assert!(
			Hosted::Regex::Cache::Fn(&Pattern)
				.expect("regex")
				.is_match(&format!("generated-{Index}-ok"))
		);
	}

	assert!(Hosted::Regex::Cache::Len() <= Hosted::Regex::Cache::Capacity);

	assert_eq!(Hosted::Regex::Cache::Len(), Hosted::Regex::Cache::Capacity);

	let Evicted =
		Hosted::Regex::Cache::Fn("^cache-probe-[0-9]+$").expect("regex");

	assert!(Evicted.is_match("cache-probe-7"));
}

#[test]
fn URL_PercentDecode_Matches_VSCode_Graceful_Rules() {

	use Hosted::URL::PercentDecode;

	assert_eq!(PercentDecode::Fn("/some/a%20b.txt"), "/some/a b.txt");

	assert_eq!(PercentDecode::Fn("%C3%BC"), "ü");

	assert_eq!(PercentDecode::Fn("%c3%a4"), "ä");

	assert_eq!(PercentDecode::Fn("%25"), "%");

	assert_eq!(PercentDecode::Fn("/some/%A0.txt"), "/some/%A0.txt");

	assert_eq!(PercentDecode::Fn("%41%2G"), "%41%2G");

	assert_eq!(PercentDecode::Fn("%2G%41"), "%2GA");

	assert_eq!(PercentDecode::Fn("%A0%C3%BC"), "%A0ü");

	assert_eq!(PercentDecode::Fn("%C3%BC%A0"), "%C3%BC%A0");

	assert_eq!(PercentDecode::Fn("%C3%28"), "%C3(");

	assert_eq!(PercentDecode::Fn("%"), "%");

	assert_eq!(PercentDecode::Fn("%2"), "%2");

	assert_eq!(PercentDecode::Fn("plain"), "plain");

	// Long malformed runs stay literal without recursive stack growth.
	let Malformed = "%A0".repeat(5000);

	assert_eq!(PercentDecode::Fn(&Malformed), Malformed);
}

#[test]
fn URL_PercentEncode_Matches_VSCode_Table() {

	use Hosted::URL::PercentEncode;

	assert_eq!(PercentEncode::Fn("a-b_c.d~e"), "a-b_c.d~e");

	assert_eq!(
		PercentEncode::Fn("a b/c?d#e[f]@g!$&'()*+,;=:"),

		"a%20b%2Fc%3Fd%23e%5Bf%5D%40g%21%24%26%27%28%29%2A%2B%2C%3B%3D%3A"
	);

	assert_eq!(PercentEncode::Fn("ü"), "%C3%BC");

	assert_eq!(
		PercentEncode::Fn_With("a b/c?d", true, false, false),

		"a%20b/c%3Fd"
	);

	assert_eq!(
		PercentEncode::Fn_With("[::1]:8080", false, true, false),

		"[::1]:8080"
	);

	assert_eq!(PercentEncode::Minimal::Fn("a?b#c d/ü"), "a%3Fb%23c d/ü");

	assert_eq!(
		PercentEncode::Fn_With("a?b#c", false, false, true),

		"a%3Fb%23c"
	);

	assert_eq!(
		Hosted::URL::PercentDecode::Fn(&PercentEncode::Fn("a b/ü?c")),

		"a b/ü?c"
	);
}

#[test]
fn URL_FS_Path_And_File_Path_Conversion() {

	use Hosted::URL::{FS_Path, Split_File_Path, To_Path};

	let Lower = FS_Path::Fn("file", "", "/C:/win/path");

	let Keep = FS_Path::Fn_With("file", "", "/C:/win/path", true);

	let Unc = FS_Path::Fn("file", "server", "/share/file.txt");

	#[cfg(windows)]
	{
		assert_eq!(Lower, "c:\\win\\path");

		assert_eq!(Keep, "C:\\win\\path");

		assert_eq!(Unc, "\\\\server\\share\\file.txt");

		assert_eq!(
			Split_File_Path::Fn("C:\\win\\path"),

			(String::from(""), String::from("/C:/win/path"))
		);

		assert_eq!(
			To_Path::Fn("file:///C:/win/a%20b.txt"),

			Some(std::path::PathBuf::from("C:\\win\\a b.txt"))
		);
	}

	#[cfg(not(windows))]
	{
		assert_eq!(Lower, "c:/win/path");

		assert_eq!(Keep, "C:/win/path");

		assert_eq!(Unc, "//server/share/file.txt");

		assert_eq!(
			Split_File_Path::Fn("C:\\win\\path"),

			(String::from(""), String::from("/C:\\win\\path"))
		);

		assert_eq!(
			To_Path::Fn("file:///C:/win/a%20b.txt"),

			Some(std::path::PathBuf::from("/C:/win/a b.txt"))
		);
	}

	assert_eq!(
		Split_File_Path::Fn("//server/share/file"),

		(String::from("server"), String::from("/share/file"))
	);

	assert_eq!(
		Split_File_Path::Fn("//shares"),

		(String::from("shares"), String::from("/"))
	);

	assert_eq!(
		Split_File_Path::Fn("a.file"),

		(String::from(""), String::from("/a.file"))
	);

	assert_eq!(Split_File_Path::Fn(""), (String::from(""), String::from("/")));

	assert_eq!(To_Path::Fn("https://example.com/a"), None);

	assert_eq!(To_Path::Fn("relative/path"), None);

	assert_eq!(FS_Path::Fn("file", "", "relative/path"), "relative/path");
}

#[test]
fn Template_Placeholder_Renders_Deterministically() {

	use Hosted::Template::Substitute;

	let Rendered = Substitute::Fn(
		"pub const {{ Name }}: &str = \"{{Value}}\";\n",

		&[("Name", "Label"), ("Value", "hello")],
	)
	.expect("placeholder");

	assert_eq!(Rendered, "pub const Label: &str = \"hello\";\n");

	assert_eq!(Substitute::Fn("plain text", &[]).expect("plain"), "plain text");

	assert_eq!(
		Substitute::Fn("{{A}}", &[("A", "{{B}}"), ("B", "bad")])
			.expect("nested value is not rescanned"),

		"{{B}}"
	);

	assert_eq!(
		Substitute::Fn("{{A}}", &[("A", "first"), ("A", "second")])
			.expect("first wins"),

		"first"
	);

	let Missing = Substitute::Fn("x {{Missing}}", &[]).unwrap_err();

	assert!(Missing.contains("Missing"));

	let Unclosed = Substitute::Fn("x {{Name", &[("Name", "v")]).unwrap_err();

	assert!(Unclosed.contains("unclosed"));

	let Invalid = Substitute::Fn("x {{bad name}}", &[]).unwrap_err();

	assert!(Invalid.contains("invalid"));
}

#[test]
fn Template_Escape_And_Certificate_Render_For_Targets() {

	use Hosted::Template::{Certificate, Escape, Mode, Render};

	assert_eq!(Escape::Fn(&Mode::TemplateModeEnum::Raw, "a\"b"), "a\"b");

	assert_eq!(
		Escape::Fn(&Mode::TemplateModeEnum::Rust, "a\"b\\c\n"),

		"a\\\"b\\\\c\\n"
	);

	assert_eq!(
		Escape::Fn(&Mode::TemplateModeEnum::JSON, "a\"b\\c\n"),

		"a\\\"b\\\\c\\n"
	);

	let Rust = Render::Fn(
		"pub const LABEL: &str = \"{{Value}}\";\n",

		&[("Value", "a\"b\n")],

		&Mode::TemplateModeEnum::Rust,
	)
	.expect("rust");

	assert_eq!(Rust, "pub const LABEL: &str = \"a\\\"b\\n\";\n");

	let Certificate_Text =
		Certificate::Fn("{\"Name\":\"{{Name}}\"}", &[("Name", "a\"b")])
			.expect("certificate");

	assert_eq!(Certificate_Text, "{\"Name\":\"a\\\"b\"}\n");

	assert_eq!(
		Certificate::Fn("{\"Name\":\"{{Name}}\"}\n", &[("Name", "x")])
			.expect("trailing newline kept"),

		"{\"Name\":\"x\"}\n"
	);

	assert!(
		Render::Fn("{{Missing}}", &[], &Mode::TemplateModeEnum::Raw).is_err()
	);
}

#[test]
fn Template_Indent_Prefixes_NonEmpty_Lines() {

	use Hosted::Template::Indent;

	assert_eq!(Indent::Fn("a\n\nb\n", "  "), "  a\n\n  b\n");

	assert_eq!(Indent::Fn("a\nb", "\t"), "\ta\n\tb");

	assert_eq!(Indent::Fn("", "  "), "");

	assert_eq!(Indent::Fn("a\nb", ""), "a\nb");

	assert_eq!(Indent::Fn("\n", "  "), "\n");
}

#[test]
fn Regex_Escape_JavaScript_Quotes_Literal_Metacharacters() {

	use Hosted::Regex::Escape_JavaScript;

	assert_eq!(
		Escape_JavaScript::Fn("a.b/c+d?e[f](g){h}|i^j$k*l"),

		"a\\.b\\/c\\+d\\?e\\[f\\]\\(g\\)\\{h\\}\\|i\\^j\\$k\\*l"
	);

	assert_eq!(Escape_JavaScript::Fn("plain-_:="), "plain-_:=");
}

#[test]
fn Template_JSON_Escape_Body_Parity_With_JSON_String_Literal() {

	use Hosted::Template::{Escape, Mode};

	for Sample in [
		"",

		"plain",

		"a\"b",

		"a\\b",

		"line\nbreak\ttab",

		"Zürich/ü",

		"control\u{0001}",
	] {
		let Body = Escape::Fn(&Mode::TemplateModeEnum::JSON, Sample);

		let Quoted = serde_json::to_string(Sample).expect("json string");

		assert_eq!(format!("\"{Body}\""), Quoted);
	}
}

#[test]
fn URL_QueryEncode_Reuses_PercentEncode_With_Plus_For_Space() {

	use Hosted::URL::{PercentEncode, QueryEncode};

	for Sample in [
		"",

		"plain",

		"a b",

		"a b&c=d/e?f#g",

		"a+b%20c",

		"Zürich / ü",

		"tab\tnewline\n",
	] {
		let Expected = PercentEncode::Fn(Sample).replace("%20", "+");

		assert_eq!(QueryEncode::Fn(Sample), Expected);
	}

	assert_eq!(QueryEncode::Fn("a b&c=d/ü"), "a+b%26c%3Dd%2F%C3%BC");
}

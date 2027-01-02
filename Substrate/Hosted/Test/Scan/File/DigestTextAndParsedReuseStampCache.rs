//! Hosted::Test::Scan::File::DigestTextAndParsedReuseStampCache: digest, text and parsed stamp cache reuse and invalidation
//!
//! ## Contract
//!
//! - `Scan::File::{Digest, Text, Parsed}` MUST cache per-file results by
//!   stamp, serve unchanged digest, text and parsed reads from process hits,
//!   and make `Digest` equal `Hosted::Digest::Bytes` and
//!   `Hosted::Digest::File`.
//! - A changed file MUST invalidate digest, text and parsed rows, and a
//!   removed file MUST NOT be served from the cache (`Digest` and `Text`
//!   refuse through `Result`).

/// `Scan::File` reuses stamp-cached digest, text and parsed metadata,
/// invalidates on change and refuses a removed file.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanDigest");

	Scan::Cache::Bind(&Root);

	let File = Root.join("alpha.txt");

	std::fs::write(&File, "alpha").unwrap();

	let (SHA, Bytes) = Scan::File::Digest(&File).expect("digest");

	assert_eq!(SHA, Digest::Bytes::Fn(b"alpha"));

	assert_eq!(Bytes, 5);

	assert_eq!(Digest::File::Fn(&File).expect("digest file"), SHA);

	let Text = Scan::File::Text(&File).expect("text");

	assert_eq!(&*Text, "alpha");

	let Parsed =
		Scan::File::Parsed::<usize>("scan-test-length", &File, |Each| {
			Each.len()
		})
		.expect("parsed");

	assert_eq!(*Parsed, 5);

	// A cached parse is returned without re-running the parser.
	let Cached = Scan::File::Parsed::<usize>("scan-test-length", &File, |_| {
		panic!("unchanged parsed metadata must come from the cache")
	})
	.expect("cached parsed");

	assert_eq!(*Cached, 5);

	let Before = Scan::Metrics::Snapshot();

	let _ = Scan::File::Digest(&File).expect("cached digest");

	let _ = Scan::File::Text(&File).expect("cached text");

	let _ = Scan::File::Parsed::<usize>("scan-test-length", &File, |_| {
		panic!("cached parsed")
	})
	.expect("cached parsed");

	let After = Scan::Metrics::Snapshot();

	assert!(After.File_Hits > Before.File_Hits);

	assert!(After.Text_Hits > Before.Text_Hits);

	assert!(After.Parsed_Hits > Before.Parsed_Hits);

	// A changed file invalidates digest, text and parsed metadata.
	std::fs::write(&File, "beta!!").unwrap();

	let (Changed, Changed_Bytes) =
		Scan::File::Digest(&File).expect("changed digest");

	assert_eq!(Changed, Digest::Bytes::Fn(b"beta!!"));

	assert_eq!(Changed_Bytes, 6);

	assert_ne!(Changed, SHA);

	assert_eq!(&*Scan::File::Text(&File).expect("changed text"), "beta!!");

	let Reparsed =
		Scan::File::Parsed::<usize>("scan-test-length", &File, |Each| {
			Each.len()
		})
		.expect("reparsed");

	assert_eq!(*Reparsed, 6);

	// A removed file is never served from the cache.
	std::fs::remove_file(&File).unwrap();

	assert!(Scan::File::Digest(&File).is_err());

	assert!(Scan::File::Text(&File).is_err());

	Scan::Cache::Unbind();

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{Digest, Scan};

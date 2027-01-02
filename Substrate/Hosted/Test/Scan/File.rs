//! # Hosted::Test::Scan::File: per-file digest, text and parsed-metadata caches
//!
//! ## Contract
//!
//! - `DigestDerivesFromCachedTextAndTextRefusesInvalidUTF8`: digest derives
//!   from cached text and invalid UTF-8 is refused.
//! - `DigestTextAndParsedReuseStampCache`: digest, text and parsed stamp cache
//!   reuse and invalidation.
//! - `FileReaderErrorsPreserveIoKind`: reader errors preserve the IO error
//!   kind.
//! - `LargeFileDigestCacheInvalidatesAndStreamErrorIsReported`: large-file
//!   digest cache invalidation and stream error reporting.
//! - `LargeFileDigestStreamsThroughBoundedChunks`: large and empty file digest
//!   through bounded streaming.
//! - `LargeTextReaderParsesPooledJSONAndInvalidates`: large pooled JSON text,
//!   parsed metadata and invalidation.
//! - `PersistentDigestEngineReusesAndInvalidates`: the persistent
//!   `Scan::File::Digest_With` engine preserves `Digest::Bytes` parity,
//!   records one `derivation-digest` entry, reuses it across a process memo
//!   clear, invalidates changed files, repairs in `Verify` mode and keeps the
//!   raw error and `Digest::File` message.
//! - `StampOwnerMatchesIncrementalView`: `Hosted::Scan::Stamp::Read` reads the
//!   one stamp value and preserves the `Hosted::Scan::Stamp` type across reads.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "File/DigestDerivesFromCachedTextAndTextRefusesInvalidUTF8.rs"]
pub mod DigestDerivesFromCachedTextAndTextRefusesInvalidUTF8;

#[path = "File/DigestTextAndParsedReuseStampCache.rs"]
pub mod DigestTextAndParsedReuseStampCache;

#[path = "File/FileReaderErrorsPreserveIoKind.rs"]
pub mod FileReaderErrorsPreserveIoKind;

#[path = "File/LargeFileDigestCacheInvalidatesAndStreamErrorIsReported.rs"]
pub mod LargeFileDigestCacheInvalidatesAndStreamErrorIsReported;

#[path = "File/LargeFileDigestStreamsThroughBoundedChunks.rs"]
pub mod LargeFileDigestStreamsThroughBoundedChunks;

#[path = "File/LargeTextReaderParsesPooledJSONAndInvalidates.rs"]
pub mod LargeTextReaderParsesPooledJSONAndInvalidates;

#[path = "File/PersistentDigestEngineReusesAndInvalidates.rs"]
pub mod PersistentDigestEngineReusesAndInvalidates;

#[path = "File/StampOwnerMatchesIncrementalView.rs"]
pub mod StampOwnerMatchesIncrementalView;

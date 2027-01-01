//! # Hosted::Digest: SHA-256 file and byte digests and their validators
//!
//! ## Contract
//!
//! - `File::Fn(<Path>) -> Result<String, String>`: returns the lowercase
//!   SHA-256 hex digest of the file's raw bytes (identical whether or not the
//!   opt-in metadata-validated memo in `Derivation::Incremental` is enabled);
//!   an unreadable path is refused as `<path>: read <path>: <error>`.
//! - `Bytes::Fn(<Bytes>) -> String`: returns the lowercase SHA-256 hex digest
//!   of the given bytes.
//! - `SHA512::Fn(<Bytes>) -> String`: returns the lowercase SHA-512 hex digest
//!   of the given bytes (the unkeyed SHA-512 sibling of `Bytes`).
//! - `Stream::DigestStream`: incremental SHA-256 over ordered chunks: `New() ->
//!   Struct`, `Update(<Bytes>) -> &mut Struct` and `Finish() -> String` (the
//!   same lowercase SHA-256 hex text as `Bytes::Fn` for the concatenated
//!   chunks).
//! - `Tree::{File, Directory, Glob}`: deterministic SHA-256 over one file, one
//!   pruned directory tree or one root-relative glob; the shared owner for
//!   certificate `File`/`Directory`/`Glob` rows and the provenance manifest.
//! - `Fnv32::Fn(<Bytes>) -> String`: lowercase 8-character FNV-1a 32-bit hex
//!   digest (non-cryptographic; the one owner for frame fingerprints and
//!   bounded previews).
//! - `Fnv64::Fn(<Bytes>) -> String`: lowercase 16-character FNV-1a 64-bit hex
//!   digest (non-cryptographic; the one owner for value identities and cache
//!   keys).
//! - `Fnv64::Value::Fn(<Bytes>) -> u64`: the raw 64-bit FNV-1a value behind
//!   that hex spelling, for numeric consumers.
//! - `HMAC::{Sign, Verify}(<Key>, <Bytes>[, <Tag>])`: RFC 2104 HMAC-SHA256 tag
//!   and its constant-time verification; the one keyed-MAC owner for IPC
//!   channels and signature helpers.
//! - `Is_Valid::Fn(<Value>) -> bool`: true exactly when `<Value>` is 64 ASCII
//!   hex characters, in either case.
//! - `Is_Canonical::Fn(<Value>) -> bool`: true exactly when `<Value>` is a
//!   canonical 64-character lowercase hex digest (the spelling `Bytes::Fn`
//!   emits).
//! - `Rows::Fn(<Rows>) -> String` / `Rows::Builder`: the canonical row digest
//!   over `(key, bytes)` pairs sorted by key (key, NUL, bytes, newline per
//!   row), streamed without cloning the table; the one owner for family tables,
//!   derived kinds and Kernel row digests.
//! - `MUST` produce the same text for the same bytes on every call.
//!
//! ## Limits
//!
//! - Digest only: callers compare the hex text; this module does not read JSON,
//!   normalize line endings or verify a file format.
//! - Hashing uses `sha2`; the unkeyed digests are not keyed or salted, and
//!   `HMAC` is the one keyed owner.
//! - The validators check shape only; they never hash or read files.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Bytes;

pub mod File;

pub mod Fnv32;

pub mod Fnv64;

pub mod HMAC;

pub mod Is_Canonical;

pub mod Is_Valid;

pub mod Rows;

pub mod SHA512;

pub mod Stream;

pub mod Tree;

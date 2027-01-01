//! # Kernel::Identity: digests, canonical text, sealing and validation
//!
//! ## Contract
//!
//! - `DigestOf::Fn(<Text>) -> <Digest::IdentityDigest>`: SHA-256 of UTF-8
//!   `<Text>`, 64 lowercase hex chars.
//! - `Hex::Fn(<Bytes>) -> <Text>`: one byte slice as lowercase hex.
//! - `DigestParts::Fn(<Parts>) -> <Digest::IdentityDigest>`:
//!   `Digest_Of(<Parts>.join("|"))`.
//! - `Canonical::Fn(<Text>) -> <Text>`: tabs, newlines and carriage returns
//!   MUST become spaces.
//! - `Verify::Fn(<Text>, <Digest>) -> bool`: true iff `Digest_Of(<Text>) ==
//!   <Digest>`.
//! - `Require::Fn(<Subject>, <Values>)`: MUST refuse `<Subject> needs a
//!   <Field>` when any `<Field>` value is empty.
//! - `OneOf::Fn(<Subject>, <ID>, <Field>, <Value>, <Allowed>)`: MUST refuse ``
//!   `<Subject>` `<ID>` has unknown `<Field>` `<Value>` `` when `<Value>` is
//!   not in `<Allowed>`.
//! - `Sealed::Fn(<Subject>, <ID>, <Stored>, <Computed>)`: MUST refuse ``
//!   `<Subject>` `<ID>` digest `<Stored>` != computed `<Computed>` `` when
//!   `<Stored> != <Computed>`.
//!
//! ## Limits
//!
//! - `Digest_Of` hashes `<Text>` as given; `Digest` joins with `|`;
//!   `Digest_Rows` sorts `(key, bytes)` pairs by key and hashes key, NUL, bytes
//!   and newline per row; callers MUST call `Canonical` first where whitespace
//!   matters.
//! - No I/O, redb, Tauri, syn/OXC or proc-macro tokens; primitives only.
//!
//! Schema index: this file declares its child modules and holds no definition
//! of its own.

#[path = "Identity/Digest.rs"]
pub mod Digest;

#[path = "Identity/DigestOf.rs"]
pub mod DigestOf;

#[path = "Identity/DigestParts.rs"]
pub mod DigestParts;

#[path = "Identity/DigestRows.rs"]
pub mod DigestRows;

#[path = "Identity/DigestBytes.rs"]
pub mod DigestBytes;

#[path = "Identity/Hex.rs"]
pub mod Hex;

#[path = "Identity/Verify.rs"]
pub mod Verify;

#[path = "Identity/Canonical.rs"]
pub mod Canonical;

#[path = "Identity/OneOf.rs"]
pub mod OneOf;

#[path = "Identity/Require.rs"]
pub mod Require;

#[path = "Identity/Sealed.rs"]
pub mod Sealed;

#[path = "Identity/Unique.rs"]
pub mod Unique;

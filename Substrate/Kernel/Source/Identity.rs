//! # Kernel::Identity: digests, canonical text, sealing and validation
//!
//! ## Contract
//!
//! - `DigestOf::Fn(<Text>) -> <Digest::Type>`: SHA-256 of UTF-8 `<Text>`, 64
//!   lowercase hex chars.
//! - `Hex::Fn(<Bytes>) -> <Text>`: one byte slice as lowercase hex.
//! - `DigestParts::Fn(<Parts>) -> <Digest::Type>`:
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
//! ## Categories
//!
//! - `Digests` groups `Digest`, `DigestOf`, `DigestParts`, `DigestRows`,
//!   `DigestBytes`, `Hex` and `Verify`.
//! - `Checks` groups `Canonical`, `OneOf`, `Require`, `Sealed` and `Unique`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Identity::<Child>`) remains valid.
//!
//! Schema index: this file declares its category routers and holds no
//! definition of its own.

pub mod Digests;

pub mod Checks;

pub use Digests::*;

pub use Checks::*;

//! # Kernel::Identity: digests, canonical text, sealing and validation
//!
//! ## Contract
//!
//! - `Digest_Of(<Text>) -> <Digest>`: SHA-256 of UTF-8 `<Text>`, 64 lowercase
//!   hex chars.
//! - `Digest(<Parts>) -> <Digest>`: `Digest_Of(<Parts>.join("|"))`.
//! - `Canonical(<Text>) -> <Text>`: tabs, newlines and carriage returns MUST
//!   become spaces.
//! - `Verify(<Text>, <Digest>) -> bool`: true iff `Digest_Of(<Text>) ==
//!   <Digest>`.
//! - `Require(<Subject>, <Values>)`: MUST refuse `<Subject> needs a <Field>`
//!   when any `<Field>` value is empty.
//! - `One_Of(<Subject>, <Id>, <Field>, <Value>, <Allowed>)`: MUST refuse ``
//!   `<Subject>` `<Id>` has unknown `<Field>` `<Value>` `` when `<Value>` is
//!   not in `<Allowed>`.
//! - `Sealed(<Subject>, <Id>, <Stored>, <Computed>)`: MUST refuse ``
//!   `<Subject>` `<Id>` digest `<Stored>` != computed `<Computed>` `` when
//!   `<Stored> != <Computed>`.
//!
//! ## Limits
//!
//! - `Digest_Of` hashes `<Text>` as given; callers MUST call `Canonical` first
//!   where whitespace matters.
//! - No I/O, redb, Tauri, syn/OXC or proc-macro tokens; primitives only.

use sha2::Digest as _;

/// A stable lowercase hex digest.
pub type Digest = String;

/// SHA-256 of UTF-8 text as lowercase hex.
pub fn Digest_Of(Text:&str) -> Digest {
	let Bytes = sha2::Sha256::digest(Text.as_bytes());

	let mut Out = String::with_capacity(Bytes.len() * 2);

	for Byte in Bytes {
		Out.push_str(&format!("{Byte:02x}"));
	}

	Out
}

/// Fold text into one canonical line: tabs, newlines and carriage returns
/// become spaces.
pub fn Canonical(Value:&str) -> String { ::Evidential::Clean(Value) }

/// Whether a digest matches the SHA-256 of the given text.
pub fn Verify(Text:&str, Digest:&str) -> bool { Digest_Of(Text) == Digest }

/// Join the parts with `|` and hash them: the family digest convention.
pub fn Digest(Parts:&[&str]) -> Digest { Digest_Of(&Parts.join("|")) }

/// Require every named field to be non-empty:
/// `<Subject> needs a <Field>`.
pub fn Require(Subject:&str, Values:&[(&str, &str)]) -> Result<(), String> {
	for (Field, Value) in Values {
		if Value.is_empty() {
			return Err(format!("{Subject} needs a {Field}"));
		}
	}

	Ok(())
}

/// Require a value to be one of the allowed names:
/// `` `<Subject>` `<Id>` has unknown `<Field>` `<Value>` ``.
pub fn One_Of(
	Subject:&str,

	Id:&str,

	Field:&str,

	Value:&str,

	Allowed:&[&str],
) -> Result<(), String> {
	if Allowed.contains(&Value) {
		return Ok(());
	}

	Err(format!("{Subject} `{Id}` has unknown {Field} `{Value}`"))
}

/// Verify a self-sealing row: the stored digest equals the computed one.
pub fn Sealed(
	Subject:&str,

	Id:&str,

	Stored:&str,

	Computed:&str,
) -> Result<(), String> {
	if Stored == Computed {
		return Ok(());
	}

	Err(format!("{Subject} `{Id}` digest `{Stored}` != computed `{Computed}`"))
}

//! # Kernel::Identity: digests, canonical text, sealing and validation
//!
//! ## Contract
//!
//! - `Digest_Of(<Text>) -> <Digest>`: SHA-256 of UTF-8 `<Text>`, 64 lowercase
//!   hex chars.
//! - `Hex(<Bytes>) -> <Text>`: one byte slice as lowercase hex.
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
//! - `Digest_Of` hashes `<Text>` as given; `Digest` joins with `|`;
//!   `Digest_Rows` sorts `(key, bytes)` pairs by key and hashes key, NUL, bytes
//!   and newline per row; callers MUST call `Canonical` first where whitespace
//!   matters.
//! - No I/O, redb, Tauri, syn/OXC or proc-macro tokens; primitives only.

use sha2::Digest as _;

/// A stable lowercase hex digest.
pub type Digest = String;

/// One byte slice as lowercase hex.
pub fn Hex(Bytes:&[u8]) -> String {
	let mut Out = String::with_capacity(Bytes.len() * 2);

	for Byte in Bytes {
		Out.push_str(&format!("{Byte:02x}"));
	}

	Out
}

/// SHA-256 of UTF-8 text as lowercase hex.
pub fn Digest_Of(Text:&str) -> Digest {
	Hex(&sha2::Sha256::digest(Text.as_bytes()))
}

/// SHA-256 of raw bytes as lowercase hex.
pub fn Digest_Bytes(Bytes:&[u8]) -> Digest {
	Hex(&sha2::Sha256::digest(Bytes))
}

/// Fold text into one canonical line: tabs, newlines and carriage returns
/// become spaces.
pub fn Canonical(Value:&str) -> String { Evidential::Clean(Value) }

/// Whether a digest matches the SHA-256 of the given text.
pub fn Verify(Text:&str, Digest:&str) -> bool { Digest_Of(Text) == Digest }

/// Join the parts with `|` and hash them: the family digest convention.
pub fn Digest(Parts:&[&str]) -> Digest { Digest_Of(&Parts.join("|")) }

/// SHA-256 over `(key, bytes)` pairs sorted by key: the canonical row digest.
pub fn Digest_Rows(mut Rows:Vec<(String, Vec<u8>)>) -> Digest {
	Rows.sort_by(|A, B| A.0.cmp(&B.0));

	let mut Hasher = sha2::Sha256::new();

	for (Key, Bytes) in &Rows {
		Hasher.update(Key.as_bytes());

		Hasher.update([0u8]);

		Hasher.update(Bytes);

		Hasher.update([b'\n']);
	}

	let Bytes = Hasher.finalize();

	let mut Out = String::with_capacity(Bytes.len() * 2);

	for Byte in Bytes {
		Out.push_str(&format!("{Byte:02x}"));
	}

	Out
}

/// The single item whose id matches, `None` when empty, or a refusal naming
/// the subject, noun and matching ids when more than one matches.
pub fn Unique<'a, T>(
	Items:&'a [T],

	Id:impl Fn(&T) -> &str,

	Subject:&str,

	Noun:&str,
) -> Result<Option<&'a T>, String> {
	match Items {
		[] => Ok(None),

		[One] => Ok(Some(One)),

		Many => {
			let Ids:Vec<&str> = Many.iter().map(|Each| Id(Each)).collect();

			Err(format!(
				"{Subject} has {} {Noun}: {}",
				Many.len(),
				Ids.join(", ")
			))
		},
	}
}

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

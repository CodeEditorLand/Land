//! # LibraryStore::Cache::FactScan::Record: typed binary record envelope
//!
//! ## Contract
//!
//! - `Envelope`: the typed identity of one cached record plus the producer's
//!   opaque payload bytes: `Schema`, `Key`, `Version`, `Relative`,
//!   `Content_SHA256`, `Kinds_SHA256`, `Enums_SHA256` and `Payload`.
//! - `Encode(<Envelope>) -> Result<Vec<u8>, String>` refuses an envelope whose
//!   `Schema` is not `Hosted::FactScan::Schema` or whose `Key` is empty, then
//!   writes the `LFC1` magic, the seven identity fields as length-prefixed
//!   UTF-8 and the payload bytes.
//! - `Decode(<Bytes>, <Key>) -> Option<Envelope>` accepts only the `LFC1`
//!   magic, `Hosted::FactScan::Schema`, a record key equal to the lookup key,
//!   no trailing bytes and a bounded payload length; anything else is `None`, a
//!   cache miss.
//! - `Record_Version(<Bytes>, <Key>) -> Option<&str>` returns the stored
//!   envelope `Version` when the magic, schema and key match, borrowed from the
//!   record bytes without decoding the payload; anything else is `None`.
//! - `Wrap(<Record_Bytes>, <Written_Millis>)` and `Unwrap(<Value>)` own the
//!   stored value layout: an eight-byte little-endian write timestamp followed
//!   by the record bytes. `Record_Bytes(<Value>)` returns the record bytes
//!   without the timestamp, or `None` when the value is shorter than the
//!   header.
//! - `MUST` never panic on decoded bytes: a corrupt or foreign record is
//!   rejected, not trusted.
//!
//! ## Limits
//!
//! - Store owns the envelope, table and identity checks; the payload codec is
//!   producer-owned (`Rest::Fact::Scan::Cache::Record::Codec`) because only the
//!   producer knows its payload type.
//! - Lengths are `u32` little-endian; a payload larger than `u32::MAX` bytes is
//!   refused.

const Magic:&[u8; 4] = b"LFC1";

/// Bytes of the stored write timestamp header.
pub const Header_Bytes:usize = 8;

/// One typed cache record: identity fields plus the producer's payload bytes.
pub struct Envelope {

	/// Record schema tag (`Hosted::FactScan::Schema`).
	pub Schema:String,

	/// The content-addressed key that names this record.
	pub Key:String,

	/// The collector version the value was produced with.
	pub Version:String,

	/// The walk-relative path of the file.
	pub Relative:String,

	/// The SHA-256 of the file content the value was produced from.
	pub Content_SHA256:String,

	/// The digest of the declared fact kinds (contributions only).
	pub Kinds_SHA256:String,

	/// The digest of the merged enum/const table (contributions only).
	pub Enums_SHA256:String,

	/// The producer-encoded payload bytes.
	pub Payload:Vec<u8>,
}

/// Encode one typed record envelope.
pub fn Encode(Record:&Envelope) -> Result<Vec<u8>, String> {

	if Record.Schema != Hosted::FactScan::Schema {
		return Err(format!(
			"cache record {} has schema {} not {}",

			Record.Key,

			Record.Schema,

			Hosted::FactScan::Schema
		));
	}

	if Record.Key.is_empty() {
		return Err(String::from("cache record needs a key"));
	}

	let mut Out:Vec<u8> = Vec::with_capacity(64 + Record.Payload.len());

	Out.extend_from_slice(Magic);

	Put_Text(&mut Out, &Record.Schema)?;

	Put_Text(&mut Out, &Record.Key)?;

	Put_Text(&mut Out, &Record.Version)?;

	Put_Text(&mut Out, &Record.Relative)?;

	Put_Text(&mut Out, &Record.Content_SHA256)?;

	Put_Text(&mut Out, &Record.Kinds_SHA256)?;

	Put_Text(&mut Out, &Record.Enums_SHA256)?;

	Put_Count(&mut Out, Record.Payload.len())?;

	Out.extend_from_slice(&Record.Payload);

	Ok(Out)
}

/// Decode one typed record envelope, or miss on any structural failure.
pub fn Decode(Bytes:&[u8], Key:&str) -> Option<Envelope> {

	let (mut Cursor, Version) = Header(Bytes, Key)?;

	let Relative = Cursor.Text().ok()?;

	let Content_SHA256 = Cursor.Text().ok()?;

	let Kinds_SHA256 = Cursor.Text().ok()?;

	let Enums_SHA256 = Cursor.Text().ok()?;

	let Payload_Length = Cursor.Count().ok()?;

	let Payload = Cursor.Take(Payload_Length).ok()?.to_vec();

	if Cursor.Remaining() != 0 {
		return None;
	}

	Some(Envelope {
		Schema:Hosted::FactScan::Schema.to_string(),

		Key:Key.to_string(),

		Version:Version.to_string(),

		Relative,

		Content_SHA256,

		Kinds_SHA256,

		Enums_SHA256,

		Payload,
	})
}

/// The stored envelope `Version` of one record when its magic, schema and key
/// match, borrowed from the record bytes without decoding the payload.
pub fn Record_Version<'a>(Bytes:&'a [u8], Key:&str) -> Option<&'a str> {

	Header(Bytes, Key).map(|(_, Version)| Version)
}

/// Parse the shared `LFC1` prefix (magic, schema, stored key, version) and
/// return the cursor positioned after the version plus the borrowed version.
fn Header<'a>(Bytes:&'a [u8], Key:&str) -> Option<(Cursor<'a>, &'a str)> {

	let mut Cursor = Cursor::New(Bytes);

	if Cursor.Take(4).ok()? != Magic.as_slice() {
		return None;
	}

	if Cursor.Slice().ok()? != Hosted::FactScan::Schema.as_bytes() {
		return None;
	}

	if Cursor.Slice().ok()? != Key.as_bytes() {
		return None;
	}

	let Version = std::str::from_utf8(Cursor.Slice().ok()?).ok()?;

	Some((Cursor, Version))
}

/// Prefix record bytes with the stored write timestamp.
pub fn Wrap(Record_Bytes:&[u8], Written_Millis:u64) -> Vec<u8> {

	let mut Out:Vec<u8> = Vec::with_capacity(Header_Bytes + Record_Bytes.len());

	Out.extend_from_slice(&Written_Millis.to_le_bytes());

	Out.extend_from_slice(Record_Bytes);

	Out
}

/// Split one stored value into its write timestamp and record bytes.
pub fn Unwrap(Value:&[u8]) -> Option<(u64, &[u8])> {

	if Value.len() < Header_Bytes {
		return None;
	}

	let mut Stamp = [0u8; Header_Bytes];

	Stamp.copy_from_slice(&Value[..Header_Bytes]);

	Some((u64::from_le_bytes(Stamp), &Value[Header_Bytes..]))
}

/// The record bytes of one stored value, without the timestamp header.
pub fn Record_Bytes(Value:&[u8]) -> Option<&[u8]> {

	Unwrap(Value).map(|(_, Bytes)| Bytes)
}

fn Put_Count(Out:&mut Vec<u8>, Count:usize) -> Result<(), String> {

	let Count = u32::try_from(Count)
		.map_err(|_| String::from("cache record: length exceeds u32"))?;

	Out.extend_from_slice(&Count.to_le_bytes());

	Ok(())
}

fn Put_Text(Out:&mut Vec<u8>, Text:&str) -> Result<(), String> {

	Put_Count(Out, Text.len())?;

	Out.extend_from_slice(Text.as_bytes());

	Ok(())
}

struct Cursor<'a> {

	Bytes:&'a [u8],

	Position:usize,
}

impl<'a> Cursor<'a> {

	fn New(Bytes:&'a [u8]) -> Self { Cursor { Bytes, Position:0 } }

	fn Remaining(&self) -> usize { self.Bytes.len() - self.Position }

	fn Take(&mut self, Count:usize) -> Result<&'a [u8], ()> {
		let End = self.Position.checked_add(Count).ok_or(())?;

		if End > self.Bytes.len() {
			return Err(());
		}

		let Slice = &self.Bytes[self.Position..End];

		self.Position = End;

		Ok(Slice)
	}

	fn U32(&mut self) -> Result<u32, ()> {
		let Slice = self.Take(4)?;

		Ok(u32::from_le_bytes([Slice[0], Slice[1], Slice[2], Slice[3]]))
	}

	fn Count(&mut self) -> Result<usize, ()> {
		let Count = self.U32()? as usize;

		if Count > self.Remaining() {
			return Err(());
		}

		Ok(Count)
	}

	fn Slice(&mut self) -> Result<&'a [u8], ()> {
		let Count = self.Count()?;

		self.Take(Count)
	}

	fn Text(&mut self) -> Result<String, ()> {
		String::from_utf8(self.Slice()?.to_vec()).map_err(|_| ())
	}
}

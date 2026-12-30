//! # LibraryStore::Derived::Codec: versioned compact binary row encoding
//!
//! ## Contract
//!
//! - `Encode(<Row>) -> Result<Vec<u8>, String>` MUST validate the row, write
//!   the `LDK1` magic, the kind tag, the key, every typed column in order, the
//!   provenance and the source digest, all lengths as little-endian `u32`.
//! - `Decode(<Bytes>) -> Result<Row::Type, String>` MUST refuse a wrong magic,
//!   unknown kind or value tag, truncated input, invalid UTF-8, trailing bytes
//!   and a row failing `Row::Validate`.
//! - The encoding MUST NOT be JSON; it is a compact typed binary record.
//!
//! ## Limits
//!
//! - One row per value; no compression and no schema evolution beyond the
//!   `LDK1` magic.
//! - String lengths and list counts are bounded by `u32` and by the input
//!   length on decode.

const Magic:&[u8; 4] = b"LDK1";

/// Encode one typed row to its versioned binary value.
pub fn Encode(Row:&Row::Type) -> Result<Vec<u8>, String> {

	Row.Validate()?;

	let mut Out:Vec<u8> = Vec::with_capacity(64);

	Out.extend_from_slice(Magic);

	Out.push(Kind_Tag(Row.Kind));

	Put_Text(&mut Out, &Row.Key)?;

	Put_Count(&mut Out, Row.Values.len())?;

	for Column in &Row.Values {
		Put_Text(&mut Out, &Column.Name)?;

		match &Column.Value {
			Value::Enum::Text(Text) => {
				Out.push(1);

				Put_Text(&mut Out, Text)?;
			},

			Value::Enum::Flag(Flag) => {
				Out.push(2);

				Out.push(u8::from(*Flag));
			},

			Value::Enum::Unsigned(Number) => {
				Out.push(3);

				Out.extend_from_slice(&Number.to_le_bytes());
			},

			Value::Enum::TextList(Items) => {
				Out.push(4);

				Put_Count(&mut Out, Items.len())?;

				for Item in Items {
					Put_Text(&mut Out, Item)?;
				}
			},
		}
	}

	Put_Text(&mut Out, &Row.Provenance)?;

	Put_Text(&mut Out, &Row.Source_Digest)?;

	Ok(Out)
}

/// Decode one typed row from its versioned binary value.
pub fn Decode(Bytes:&[u8]) -> Result<Row::Type, String> {

	let mut Cursor = Cursor::New(Bytes);

	if Cursor.Take(4)? != Magic.as_slice() {
		return Err(String::from("derived row: bad magic, expected LDK1"));
	}

	let Kind = Kind_From_Tag(Cursor.Byte()?)?;

	let Key = Cursor.Text()?;

	let Count = Cursor.Count()?;

	let mut Values:Vec<Column::Type> = Vec::with_capacity(Count.min(1024));

	for _ in 0..Count {
		let Name = Cursor.Text()?;

		let Value = match Cursor.Byte()? {
			1 => Value::Enum::Text(Cursor.Text()?),

			2 => {
				Value::Enum::Flag(match Cursor.Byte()? {
					0 => false,

					1 => true,

					Other => {
						return Err(format!(
							"derived row: flag tag value {Other} is not 0 or 1"
						));
					},
				})
			},

			3 => Value::Enum::Unsigned(Cursor.U64()?),

			4 => {
				let Items = Cursor.Count()?;

				let mut List:Vec<String> = Vec::with_capacity(Items.min(1024));

				for _ in 0..Items {
					List.push(Cursor.Text()?);
				}

				Value::Enum::TextList(List)
			},

			Other => {
				return Err(format!("derived row: unknown value tag {Other}"));
			},
		};

		Values.push(Column::Type { Name, Value });
	}

	let Provenance = Cursor.Text()?;

	let Source_Digest = Cursor.Text()?;

	if Cursor.Remaining() != 0 {
		return Err(format!(
			"derived row: {} trailing byte(s)",

			Cursor.Remaining()
		));
	}

	let Row = Row::Type { Kind, Key, Values, Provenance, Source_Digest };

	Row.Validate()?;

	Ok(Row)
}

fn Kind_Tag(Kind:Kind::Enum) -> u8 {

	match Kind {
		Kind::Enum::DecisionPolicy => 1,

		Kind::Enum::StateAuthority => 2,

		Kind::Enum::CrossLanguage => 3,

		Kind::Enum::MainThreadProtocol => 4,

		Kind::Enum::ConfigurationModel => 5,

		Kind::Enum::FeatureGraph => 6,

		Kind::Enum::KnowledgeDCEPlan => 7,

		Kind::Enum::KnowledgeDCEState => 8,

		Kind::Enum::ContributionGraphReport => 9,

		Kind::Enum::ProvenanceLedger => 10,

		Kind::Enum::IdentifierVocabulary => 11,

		Kind::Enum::ContributionRegistry => 12,

		Kind::Enum::ImplementationState => 13,

		Kind::Enum::ReactorConformanceCertificate => 15,

		Kind::Enum::GenerationRegistry => 16,

		Kind::Enum::Protocol => 17,

		Kind::Enum::Surface => 18,
	}
}

fn Kind_From_Tag(Tag:u8) -> Result<Kind::Enum, String> {

	match Tag {
		1 => Ok(Kind::Enum::DecisionPolicy),

		2 => Ok(Kind::Enum::StateAuthority),

		3 => Ok(Kind::Enum::CrossLanguage),

		4 => Ok(Kind::Enum::MainThreadProtocol),

		5 => Ok(Kind::Enum::ConfigurationModel),

		6 => Ok(Kind::Enum::FeatureGraph),

		7 => Ok(Kind::Enum::KnowledgeDCEPlan),

		8 => Ok(Kind::Enum::KnowledgeDCEState),

		9 => Ok(Kind::Enum::ContributionGraphReport),

		10 => Ok(Kind::Enum::ProvenanceLedger),

		11 => Ok(Kind::Enum::IdentifierVocabulary),

		12 => Ok(Kind::Enum::ContributionRegistry),

		13 => Ok(Kind::Enum::ImplementationState),

		15 => Ok(Kind::Enum::ReactorConformanceCertificate),

		16 => Ok(Kind::Enum::GenerationRegistry),

		17 => Ok(Kind::Enum::Protocol),

		18 => Ok(Kind::Enum::Surface),

		Other => Err(format!("derived row: unknown kind tag {Other}")),
	}
}

fn Put_Count(Out:&mut Vec<u8>, Count:usize) -> Result<(), String> {

	let Count = u32::try_from(Count)
		.map_err(|_| String::from("derived row: count exceeds u32"))?;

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

	fn Take(&mut self, Count:usize) -> Result<&'a [u8], String> {
		let End = self
			.Position
			.checked_add(Count)
			.ok_or_else(|| String::from("derived row: length overflow"))?;

		if End > self.Bytes.len() {
			return Err(String::from("derived row: truncated"));
		}

		let Slice = &self.Bytes[self.Position..End];

		self.Position = End;

		Ok(Slice)
	}

	fn Byte(&mut self) -> Result<u8, String> { Ok(self.Take(1)?[0]) }

	fn U32(&mut self) -> Result<u32, String> {
		let Slice = self.Take(4)?;

		Ok(u32::from_le_bytes([Slice[0], Slice[1], Slice[2], Slice[3]]))
	}

	fn U64(&mut self) -> Result<u64, String> {
		let Slice = self.Take(8)?;

		let mut Bytes = [0u8; 8];

		Bytes.copy_from_slice(Slice);

		Ok(u64::from_le_bytes(Bytes))
	}

	fn Count(&mut self) -> Result<usize, String> {
		let Count = self.U32()? as usize;

		if Count > self.Remaining() {
			return Err(String::from(
				"derived row: count exceeds remaining bytes",
			));
		}

		Ok(Count)
	}

	fn Text(&mut self) -> Result<String, String> {
		let Count = self.Count()?;

		let Slice = self.Take(Count)?;

		String::from_utf8(Slice.to_vec())
			.map_err(|_| String::from("derived row: invalid UTF-8"))
	}
}

use super::{Column, Kind, Row, Value};

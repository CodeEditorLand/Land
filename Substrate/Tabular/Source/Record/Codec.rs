//! # Tabular::Record::Codec: canonical typed binary row encoding for family rows
//!
//! ## Contract
//!
//! - `Row { Key, Slots: Vec<Slot> }` is the canonical typed family row:
//!   identity plus ordered named typed slots; `Value::Enum` is closed: Text,
//!   Flag, Unsigned, Signed, TextList, Struct and Null.
//! - `Encode` MUST validate key/slot names (non-empty, unique) and write the
//!   `LTF1` magic, the key, the slot count and every typed slot as
//!   little-endian lengths.
//! - `Decode` MUST refuse a wrong magic, unknown tag, truncated input, trailing
//!   bytes, invalid UTF-8, an invalid flag tag, duplicate/empty slot names, an
//!   empty key and nesting deeper than 64.
//! - `From_Value`/`To_Value` convert between typed rows and JSON values only at
//!   the external wire boundary (`Record::JSON`); internal table/digest
//!   encoding is `Encode`/`Decode`, never JSON text.
//!
//! ## Limits
//! - One row per value; no compression and no schema evolution beyond the
//!   `LTF1` magic.

const Magic: &[u8; 4] = b"LTF1";

/// Closed typed slot value of one family row.
pub mod Value {
	/// One typed slot value.
	#[derive(Debug, Clone, PartialEq, Eq)]
	pub enum Enum {
		/// Text value.
		Text(String),

		/// Boolean flag.
		Flag(bool),

		/// Unsigned integer.
		Unsigned(u64),

		/// Signed integer.
		Signed(i64),

		/// Ordered list of text values.
		TextList(Vec<String>),

		/// Nested typed struct.
		Struct(Vec<super::Slot>),

		/// Absent optional value.
		Null,
	}
}

/// One named typed slot of a family row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
	/// Slot name, unique within its row or struct.
	pub Name: String,

	/// Typed slot value.
	pub Value: Value::Enum,
}

/// One canonical typed binary family row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
	/// Semantic row identity.
	pub Key: String,

	/// Ordered typed slots.
	pub Slots: Vec<Slot>,
}

/// Encode one typed family row to its canonical binary value.
pub fn Encode(Row: &Row) -> Result<Vec<u8>, String> {
	Validate_Row(Row)?;

	let mut Out: Vec<u8> = Vec::with_capacity(32);

	Out.extend_from_slice(Magic);

	Put_Text(&mut Out, &Row.Key, "family row")?;

	Put_Slots(&mut Out, &Row.Slots, 0)?;

	Ok(Out)
}

/// Decode one typed family row from its canonical binary value.
pub fn Decode(Bytes: &[u8]) -> Result<Row, String> {
	let mut Cursor = Cursor::New(Bytes);

	if Cursor.Take(4)? != Magic.as_slice() {
		return Err(String::from("family row: bad magic, expected LTF1"));
	}

	let Key = Cursor.Text()?;

	let Slots = Cursor.Slots(0)?;

	if Cursor.Remaining() != 0 {
		return Err(format!(
			"family row: {} trailing byte(s)",
			Cursor.Remaining()
		));
	}

	let Row = Row { Key, Slots };

	Validate_Row(&Row)?;

	Ok(Row)
}

/// Encode one external JSON object row as canonical typed binary `LTF1` bytes
/// (boundary bridge).
pub fn Encode_Value(
	Key: &str,

	Value: &serde_json::Value,
) -> Result<Vec<u8>, String> {
	Encode(&From_Value(Key, Value)?)
}

/// Decode canonical `LTF1` bytes back to an external JSON value; legacy JSON
/// bytes stay readable.
pub fn Decode_Value(Bytes: &[u8]) -> Result<serde_json::Value, String> {
	if Bytes.starts_with(b"LTF1") {
		Ok(To_Value(&Decode(Bytes)?))
	} else {
		serde_json::from_slice::<serde_json::Value>(Bytes)
			.map_err(|Problem| Problem.to_string())
	}
}

/// Project one external JSON row value into the canonical typed row (boundary
/// only).
pub fn From_Value(Key: &str, Value: &serde_json::Value) -> Result<Row, String> {
	let Some(Map) = Value.as_object() else {
		return Err(String::from(
			"family row: an external row must be an object",
		));
	};

	let mut Slots: Vec<Slot> = Vec::with_capacity(Map.len());

	for (Name, Each) in Map {
		Slots.push(Slot { Name: Name.clone(), Value: Value_Of(Each, 0)? });
	}

	let Row = Row { Key: Key.to_string(), Slots };

	Validate_Row(&Row)?;

	Ok(Row)
}

/// Project one canonical typed row to an external JSON value (boundary only).
pub fn To_Value(Row: &Row) -> serde_json::Value {
	let mut Map = serde_json::Map::new();

	for Each in &Row.Slots {
		Map.insert(Each.Name.clone(), Json_Of(&Each.Value));
	}

	serde_json::Value::Object(Map)
}

fn Validate_Row(Row: &Row) -> Result<(), String> {
	if Row.Key.is_empty() {
		return Err(String::from("a family row needs a non-empty key"));
	}

	Validate_Slots(&Row.Slots)
}

fn Validate_Slots(Slots: &[Slot]) -> Result<(), String> {
	for (Index, Each) in Slots.iter().enumerate() {
		if Each.Name.is_empty() {
			return Err(String::from("a family row has an unnamed slot"));
		}

		if Slots[..Index].iter().any(|Previous| Previous.Name == Each.Name) {
			return Err(format!("a family row repeats slot `{}`", Each.Name));
		}

		if let Value::Enum::Struct(Inner) = &Each.Value {
			Validate_Slots(Inner)?;
		}
	}

	Ok(())
}

fn Value_Of(
	Value: &serde_json::Value,

	Depth: u8,
) -> Result<Value::Enum, String> {
	if Depth > 64 {
		return Err(String::from("family row: nesting exceeds 64 levels"));
	}

	match Value {
		serde_json::Value::Null => Ok(Value::Enum::Null),

		serde_json::Value::Bool(Flag) => Ok(Value::Enum::Flag(*Flag)),

		serde_json::Value::Number(Number) => {
			if let Some(Unsigned) = Number.as_u64() {
				Ok(Value::Enum::Unsigned(Unsigned))
			} else if let Some(Signed) = Number.as_i64() {
				Ok(Value::Enum::Signed(Signed))
			} else {
				Ok(Value::Enum::Text(Number.to_string()))
			}
		},

		serde_json::Value::String(Text) => Ok(Value::Enum::Text(Text.clone())),

		serde_json::Value::Array(Items) => {
			if Items.iter().all(|Each| Each.is_string()) {
				Ok(Value::Enum::TextList(
					Items
						.iter()
						.map(|Each| Each.as_str().unwrap_or("").to_string())
						.collect(),
				))
			} else {
				let mut Slots: Vec<Slot> = Vec::with_capacity(Items.len());

				for (Index, Each) in Items.iter().enumerate() {
					Slots.push(Slot {
						Name: Index.to_string(),

						Value: Value_Of(Each, Depth + 1)?,
					});
				}

				Ok(Value::Enum::Struct(Slots))
			}
		},

		serde_json::Value::Object(Map) => {
			let mut Slots: Vec<Slot> = Vec::with_capacity(Map.len());

			for (Name, Each) in Map {
				Slots.push(Slot {
					Name: Name.clone(),

					Value: Value_Of(Each, Depth + 1)?,
				});
			}

			Ok(Value::Enum::Struct(Slots))
		},
	}
}

fn Json_Of(Value: &Value::Enum) -> serde_json::Value {
	match Value {
		Value::Enum::Text(Text) => serde_json::Value::String(Text.clone()),

		Value::Enum::Flag(Flag) => serde_json::Value::Bool(*Flag),

		Value::Enum::Unsigned(Number) => serde_json::Value::from(*Number),

		Value::Enum::Signed(Number) => serde_json::Value::from(*Number),

		Value::Enum::TextList(Items) => {
			serde_json::Value::Array(
				Items.iter().cloned().map(serde_json::Value::String).collect(),
			)
		},

		Value::Enum::Struct(Slots) => {
			let Indexed = !Slots.is_empty()
				&& Slots
					.iter()
					.enumerate()
					.all(|(Index, Each)| Each.Name == Index.to_string());

			if Indexed {
				serde_json::Value::Array(
					Slots.iter().map(|Each| Json_Of(&Each.Value)).collect(),
				)
			} else {
				let mut Map = serde_json::Map::new();

				for Each in Slots {
					Map.insert(Each.Name.clone(), Json_Of(&Each.Value));
				}

				serde_json::Value::Object(Map)
			}
		},

		Value::Enum::Null => serde_json::Value::Null,
	}
}

fn Put_Text(Out: &mut Vec<u8>, Text: &str, What: &str) -> Result<(), String> {
	let Length = u32::try_from(Text.len())
		.map_err(|_| format!("{What}: text longer than u32 bytes"))?;

	Out.extend_from_slice(&Length.to_le_bytes());

	Out.extend_from_slice(Text.as_bytes());

	Ok(())
}

fn Put_Slots(
	Out: &mut Vec<u8>,

	Slots: &[Slot],

	Depth: u8,
) -> Result<(), String> {
	if Depth > 64 {
		return Err(String::from("family row: nesting exceeds 64 levels"));
	}

	let Count = u32::try_from(Slots.len())
		.map_err(|_| String::from("family row: too many slots"))?;

	Out.extend_from_slice(&Count.to_le_bytes());

	for Each in Slots {
		Put_Text(Out, &Each.Name, "family row")?;

		match &Each.Value {
			Value::Enum::Text(Text) => {
				Out.push(1);

				Put_Text(Out, Text, "family row")?;
			},

			Value::Enum::Flag(Flag) => {
				Out.push(2);

				Out.push(u8::from(*Flag));
			},

			Value::Enum::Unsigned(Number) => {
				Out.push(3);

				Out.extend_from_slice(&Number.to_le_bytes());
			},

			Value::Enum::Signed(Number) => {
				Out.push(4);

				Out.extend_from_slice(&Number.to_le_bytes());
			},

			Value::Enum::TextList(Items) => {
				Out.push(5);

				let Count = u32::try_from(Items.len()).map_err(|_| {
					String::from("family row: too many list items")
				})?;

				Out.extend_from_slice(&Count.to_le_bytes());

				for Item in Items {
					Put_Text(Out, Item, "family row")?;
				}
			},

			Value::Enum::Struct(Inner) => {
				Out.push(6);

				Put_Slots(Out, Inner, Depth + 1)?;
			},

			Value::Enum::Null => {
				Out.push(7);
			},
		}
	}

	Ok(())
}

struct Cursor<'a> {
	Bytes: &'a [u8],

	Position: usize,
}

impl<'a> Cursor<'a> {
	fn New(Bytes: &'a [u8]) -> Self { Self { Bytes, Position: 0 } }

	fn Remaining(&self) -> usize {
		self.Bytes.len().saturating_sub(self.Position)
	}

	fn Take(&mut self, Count: usize) -> Result<&'a [u8], String> {
		if self.Remaining() < Count {
			return Err(String::from("family row: truncated input"));
		}

		let Slice = &self.Bytes[self.Position..self.Position + Count];

		self.Position += Count;

		Ok(Slice)
	}

	fn Byte(&mut self) -> Result<u8, String> { Ok(self.Take(1)?[0]) }

	fn U32(&mut self) -> Result<u32, String> {
		let Raw = self.Take(4)?;

		Ok(u32::from_le_bytes([Raw[0], Raw[1], Raw[2], Raw[3]]))
	}

	fn U64(&mut self) -> Result<u64, String> {
		let Raw = self.Take(8)?;

		Ok(u64::from_le_bytes([
			Raw[0], Raw[1], Raw[2], Raw[3], Raw[4], Raw[5], Raw[6], Raw[7],
		]))
	}

	fn Text(&mut self) -> Result<String, String> {
		let Length = self.U32()? as usize;

		let Raw = self.Take(Length)?;

		String::from_utf8(Raw.to_vec())
			.map_err(|_| String::from("family row: invalid UTF-8 text"))
	}

	fn Slots(&mut self, Depth: u8) -> Result<Vec<Slot>, String> {
		if Depth > 64 {
			return Err(String::from("family row: nesting exceeds 64 levels"));
		}

		let Count = self.U32()? as usize;

		let mut Out: Vec<Slot> = Vec::with_capacity(Count.min(1024));

		for _ in 0..Count {
			let Name = self.Text()?;

			let Value = match self.Byte()? {
				1 => Value::Enum::Text(self.Text()?),

				2 => {
					Value::Enum::Flag(match self.Byte()? {
						0 => false,

						1 => true,

						Other => {
							return Err(format!(
								"family row: flag tag value {Other} is not 0 or 1"
							));
						},
					})
				},

				3 => Value::Enum::Unsigned(self.U64()?),

				4 => Value::Enum::Signed(self.U64()? as i64),

				5 => {
					let Items = self.U32()? as usize;

					let mut List: Vec<String> =
						Vec::with_capacity(Items.min(1024));

					for _ in 0..Items {
						List.push(self.Text()?);
					}

					Value::Enum::TextList(List)
				},

				6 => Value::Enum::Struct(self.Slots(Depth + 1)?),

				7 => Value::Enum::Null,

				Other => {
					return Err(format!(
						"family row: unknown value tag {Other}"
					));
				},
			};

			Out.push(Slot { Name, Value });
		}

		Ok(Out)
	}
}

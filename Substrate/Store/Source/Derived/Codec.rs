//! # LibraryStore::Derived::Codec: versioned compact binary row encoding
//!
//! ## Contract
//!
//! - `Encode(<Row>) -> Result<Vec<u8>, String>` MUST validate the row, write
//!   the `LDK1` magic, the Container subject kind tag, the canonical `NoticeID`
//!   (`Key`), every typed Body slot in order, the Origin provenance and source
//!   digest, all lengths as little-endian `u32`.
//! - `Decode(<Bytes>) -> Result<Row::DerivedRowType, String>` MUST refuse a
//!   wrong magic, unknown kind or value tag, truncated input, invalid UTF-8,
//!   trailing bytes and a row failing `Row::Validate`.
//! - `Decode_View(<Bytes>) -> Result<View, String>` MUST decode the same row
//!   shape as a borrowed view over the bytes without allocating text, applying
//!   the same validation in `View::Validate`.
//! - The encoding MUST NOT be JSON; it is a compact typed binary record.
//!
//! ## Limits
//!
//! - One row per value; no compression and no schema evolution beyond the
//!   `LDK1` magic.
//! - String lengths and list counts are bounded by `u32` and by the input
//!   length on decode.

const Magic: &[u8; 4] = b"LDK1";

/// Encode one typed row to its versioned binary value.
pub fn Encode(Row: &Row::DerivedRowType) -> Result<Vec<u8>, String> {
	Row.Validate()?;

	let mut Capacity = 21usize
		.saturating_add(Row.Key.len())
		.saturating_add(Row.Provenance.len())
		.saturating_add(Row.Source_Digest.len());

	for Column in &Row.Values {
		Capacity = Capacity.saturating_add(5).saturating_add(Column.Name.len());

		match &Column.Value {
			Value::DerivedValueEnum::Text(Text) => {
				Capacity =
					Capacity.saturating_add(4).saturating_add(Text.len());
			},

			Value::DerivedValueEnum::Flag(_) => {
				Capacity = Capacity.saturating_add(1);
			},

			Value::DerivedValueEnum::Unsigned(_) => {
				Capacity = Capacity.saturating_add(8);
			},

			Value::DerivedValueEnum::TextList(Items) => {
				Capacity = Capacity.saturating_add(4);

				for Item in Items {
					Capacity =
						Capacity.saturating_add(4).saturating_add(Item.len());
				}
			},
		}
	}

	let mut Out: Vec<u8> = Vec::with_capacity(Capacity);

	Out.extend_from_slice(Magic);

	Out.push(Kind_Tag(Row.Kind));

	Put_Text(&mut Out, &Row.Key, "derived row")?;

	Put_Count(&mut Out, Row.Values.len(), "derived row")?;

	for Column in &Row.Values {
		Put_Text(&mut Out, &Column.Name, "derived row")?;

		match &Column.Value {
			Value::DerivedValueEnum::Text(Text) => {
				Out.push(1);

				Put_Text(&mut Out, Text, "derived row")?;
			},

			Value::DerivedValueEnum::Flag(Flag) => {
				Out.push(2);

				Out.push(u8::from(*Flag));
			},

			Value::DerivedValueEnum::Unsigned(Number) => {
				Out.push(3);

				Out.extend_from_slice(&Number.to_le_bytes());
			},

			Value::DerivedValueEnum::TextList(Items) => {
				Out.push(4);

				Put_Count(&mut Out, Items.len(), "derived row")?;

				for Item in Items {
					Put_Text(&mut Out, Item, "derived row")?;
				}
			},
		}
	}

	Put_Text(&mut Out, &Row.Provenance, "derived row")?;

	Put_Text(&mut Out, &Row.Source_Digest, "derived row")?;

	Ok(Out)
}

/// Decode one typed row from its versioned binary value.
pub fn Decode(Bytes: &[u8]) -> Result<Row::DerivedRowType, String> {
	let mut Cursor = Cursor::New(Bytes, "derived row");

	if Cursor.Take(4)? != Magic.as_slice() {
		return Err(String::from("derived row: bad magic, expected LDK1"));
	}

	let Kind = Kind_From_Tag(Cursor.Byte()?)?;

	let Key = Cursor.Text()?;

	let Count = Cursor.Count()?;

	let mut Values: Vec<Column::DerivedColumn> =
		Vec::with_capacity(Count.min(1024));

	for _ in 0..Count {
		let Name = Cursor.Text()?;

		let Value = match Cursor.Byte()? {
			1 => Value::DerivedValueEnum::Text(Cursor.Text()?),

			2 => {
				Value::DerivedValueEnum::Flag(match Cursor.Byte()? {
					0 => false,

					1 => true,

					Other => {
						return Err(format!(
							"derived row: flag tag value {Other} is not 0 or 1"
						));
					},
				})
			},

			3 => Value::DerivedValueEnum::Unsigned(Cursor.U64()?),

			4 => {
				let Items = Cursor.Count()?;

				let mut List: Vec<String> = Vec::with_capacity(Items.min(1024));

				for _ in 0..Items {
					List.push(Cursor.Text()?);
				}

				Value::DerivedValueEnum::TextList(List)
			},

			Other => {
				return Err(format!("derived row: unknown value tag {Other}"));
			},
		};

		Values.push(Column::DerivedColumn { Name, Value });
	}

	let Provenance = Cursor.Text()?;

	let Source_Digest = Cursor.Text()?;

	if Cursor.Remaining() != 0 {
		return Err(format!(
			"derived row: {} trailing byte(s)",
			Cursor.Remaining()
		));
	}

	let Row =
		Row::DerivedRowType { Kind, Key, Values, Provenance, Source_Digest };

	Row.Validate()?;

	Ok(Row)
}

/// One borrowed column of a decoded derived row.
pub struct Column_View<'a> {
	/// The column name, borrowed from the encoded bytes.
	pub Name: &'a str,

	/// The borrowed typed value.
	pub Value: Value_View<'a>,
}

/// One borrowed column value.
pub enum Value_View<'a> {
	/// One text value.
	Text(&'a str),

	/// One boolean flag.
	Flag(bool),

	/// One unsigned 64-bit count.
	Unsigned(u64),

	/// An ordered list of borrowed text values.
	TextList(Vec<&'a str>),
}

/// One borrowed decoded derived row: every text points into the encoded bytes.
pub struct View<'a> {
	/// The derivation kind that owns the row.
	pub Kind: Kind::DerivedKindEnum,

	/// The semantic identity of the row within its kind.
	pub Key: &'a str,

	/// The typed columns of the row.
	pub Values: Vec<Column_View<'a>>,

	/// The producing verb or binary.
	pub Provenance: &'a str,

	/// SHA-256 of the derivation inputs, or empty.
	pub Source_Digest: &'a str,
}

impl<'a> View<'a> {
	/// Validate identity, provenance, digest shape and unique column names
	/// without allocating.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Key.is_empty() {
			return Err(format!(
				"a derived `{}` row needs a key",
				self.Kind.Name()
			));
		}

		if self.Provenance.is_empty() {
			return Err(format!(
				"derived row `{}` needs a provenance",
				self.Key
			));
		}

		if !self.Source_Digest.is_empty()
			&& (self.Source_Digest.len() != 64
				|| !self
					.Source_Digest
					.bytes()
					.all(|Each| Each.is_ascii_hexdigit()))
		{
			return Err(format!(
				"derived row `{}` source digest must be 64 hex characters or empty",
				self.Key
			));
		}

		for (Index, Each) in self.Values.iter().enumerate() {
			if Each.Name.is_empty() {
				return Err(format!(
					"derived row `{}` has an unnamed column",
					self.Key
				));
			}

			if self.Values[..Index]
				.iter()
				.any(|Previous| Previous.Name == Each.Name)
			{
				return Err(format!(
					"derived row `{}` repeats column `{}`",
					self.Key, Each.Name
				));
			}
		}

		Slot::Validate_View(self)?;

		Ok(())
	}
}

/// Decode one typed row as a borrowed view over its encoded bytes.
pub fn Decode_View(Bytes: &[u8]) -> Result<View<'_>, String> {
	let mut Cursor = Cursor::New(Bytes, "derived row");

	if Cursor.Take(4)? != Magic.as_slice() {
		return Err(String::from("derived row: bad magic, expected LDK1"));
	}

	let Kind = Kind_From_Tag(Cursor.Byte()?)?;

	let Key = Cursor.Borrowed_Text()?;

	let Count = Cursor.Count()?;

	let mut Values: Vec<Column_View> = Vec::with_capacity(Count.min(1024));

	for _ in 0..Count {
		let Name = Cursor.Borrowed_Text()?;

		let Value = match Cursor.Byte()? {
			1 => Value_View::Text(Cursor.Borrowed_Text()?),

			2 => {
				Value_View::Flag(match Cursor.Byte()? {
					0 => false,

					1 => true,

					Other => {
						return Err(format!(
							"derived row: flag tag value {Other} is not 0 or 1"
						));
					},
				})
			},

			3 => Value_View::Unsigned(Cursor.U64()?),

			4 => {
				let Items = Cursor.Count()?;

				let mut List: Vec<&str> = Vec::with_capacity(Items.min(1024));

				for _ in 0..Items {
					List.push(Cursor.Borrowed_Text()?);
				}

				Value_View::TextList(List)
			},

			Other => {
				return Err(format!("derived row: unknown value tag {Other}"));
			},
		};

		Values.push(Column_View { Name, Value });
	}

	let Provenance = Cursor.Borrowed_Text()?;

	let Source_Digest = Cursor.Borrowed_Text()?;

	if Cursor.Remaining() != 0 {
		return Err(format!(
			"derived row: {} trailing byte(s)",
			Cursor.Remaining()
		));
	}

	let Row = View { Kind, Key, Values, Provenance, Source_Digest };

	Row.Validate()?;

	Ok(Row)
}

fn Kind_Tag(Kind: Kind::DerivedKindEnum) -> u8 {
	match Kind {
		Kind::DerivedKindEnum::DecisionPolicy => 1,

		Kind::DerivedKindEnum::StateAuthority => 2,

		Kind::DerivedKindEnum::CrossLanguage => 3,

		Kind::DerivedKindEnum::MainThreadProtocol => 4,

		Kind::DerivedKindEnum::ConfigurationModel => 5,

		Kind::DerivedKindEnum::FeatureGraph => 6,

		Kind::DerivedKindEnum::KnowledgeDCEPlan => 7,

		Kind::DerivedKindEnum::KnowledgeDCEState => 8,

		Kind::DerivedKindEnum::ContributionGraphReport => 9,

		Kind::DerivedKindEnum::ProvenanceLedger => 10,

		Kind::DerivedKindEnum::IdentifierVocabulary => 11,

		Kind::DerivedKindEnum::ContributionRegistry => 12,

		Kind::DerivedKindEnum::ImplementationState => 13,

		Kind::DerivedKindEnum::ReactorConformanceCertificate => 15,

		Kind::DerivedKindEnum::GenerationRegistry => 16,

		Kind::DerivedKindEnum::Protocol => 17,

		Kind::DerivedKindEnum::Surface => 18,

		Kind::DerivedKindEnum::Container => 19,

		Kind::DerivedKindEnum::Process => 20,

		Kind::DerivedKindEnum::SelfSolutionCertificate => 21,

		Kind::DerivedKindEnum::AlembicFlow => 22,

		Kind::DerivedKindEnum::AlembicBenchmarkReport => 23,

		Kind::DerivedKindEnum::FunctionalityRegistry => 24,

		Kind::DerivedKindEnum::TypeDescriptor => 25,

		Kind::DerivedKindEnum::FeatureArea => 26,

		Kind::DerivedKindEnum::FeatureCoverage => 27,

		Kind::DerivedKindEnum::SourceInventory => 28,
	}
}

fn Kind_From_Tag(Tag: u8) -> Result<Kind::DerivedKindEnum, String> {
	match Tag {
		1 => Ok(Kind::DerivedKindEnum::DecisionPolicy),

		2 => Ok(Kind::DerivedKindEnum::StateAuthority),

		3 => Ok(Kind::DerivedKindEnum::CrossLanguage),

		4 => Ok(Kind::DerivedKindEnum::MainThreadProtocol),

		5 => Ok(Kind::DerivedKindEnum::ConfigurationModel),

		6 => Ok(Kind::DerivedKindEnum::FeatureGraph),

		7 => Ok(Kind::DerivedKindEnum::KnowledgeDCEPlan),

		8 => Ok(Kind::DerivedKindEnum::KnowledgeDCEState),

		9 => Ok(Kind::DerivedKindEnum::ContributionGraphReport),

		10 => Ok(Kind::DerivedKindEnum::ProvenanceLedger),

		11 => Ok(Kind::DerivedKindEnum::IdentifierVocabulary),

		12 => Ok(Kind::DerivedKindEnum::ContributionRegistry),

		13 => Ok(Kind::DerivedKindEnum::ImplementationState),

		15 => Ok(Kind::DerivedKindEnum::ReactorConformanceCertificate),

		16 => Ok(Kind::DerivedKindEnum::GenerationRegistry),

		17 => Ok(Kind::DerivedKindEnum::Protocol),

		18 => Ok(Kind::DerivedKindEnum::Surface),

		19 => Ok(Kind::DerivedKindEnum::Container),

		20 => Ok(Kind::DerivedKindEnum::Process),

		21 => Ok(Kind::DerivedKindEnum::SelfSolutionCertificate),

		22 => Ok(Kind::DerivedKindEnum::AlembicFlow),

		23 => Ok(Kind::DerivedKindEnum::AlembicBenchmarkReport),

		24 => Ok(Kind::DerivedKindEnum::FunctionalityRegistry),

		25 => Ok(Kind::DerivedKindEnum::TypeDescriptor),

		26 => Ok(Kind::DerivedKindEnum::FeatureArea),

		27 => Ok(Kind::DerivedKindEnum::FeatureCoverage),

		28 => Ok(Kind::DerivedKindEnum::SourceInventory),

		Other => Err(format!("derived row: unknown kind tag {Other}")),
	}
}

use super::{Column, Kind, Row, Slot, Value};
use crate::Foundation::Codec::{Cursor, Put_Count, Put_Text};

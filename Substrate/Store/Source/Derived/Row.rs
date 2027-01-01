//! # LibraryStore::Derived::Row: one typed Container row of derived knowledge
//!
//! ## Contract
//!
//! - `DerivedRowType` MUST be one Container row: the Container subject `Kind`,
//!   the canonical `NoticeID` (`Key`), the typed Body slots (`Values`), and the
//!   producing origin (`Provenance`, optional 64-hex `Source_Digest`) projected
//!   as `Carrier::OriginFields`; `NoticeID`/`Subject`/`Slots`/`Origin` are the
//!   canonical Container accessors.
//! - `Validate` MUST refuse an empty key or provenance, a malformed source
//!   digest, an unnamed column and a duplicate column name.
//!
//! ## Limits
//!
//! - A Container row is a flat typed slot record; relations are expressed by
//!   shared keys or text-list values, not nested objects.

/// One derived-knowledge row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DerivedRowType {
	/// The derivation kind that owns the row.
	pub Kind: Kind::DerivedKindEnum,

	/// The semantic identity of the row within its kind.
	pub Key: String,

	/// The typed columns of the row.
	pub Values: Vec<Column::DerivedColumn>,

	/// The producing verb or binary (`Maintain.StateAuthority@...`).
	pub Provenance: String,

	/// SHA-256 of the derivation inputs, or empty when the derivation has
	/// none.
	pub Source_Digest: String,
}

impl DerivedRowType {
	/// Validate identity, provenance, digest shape and unique column names.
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

		Slot::Validate(self)?;

		Ok(())
	}

	/// The typed column value named `Name`, if present.
	pub fn Column(&self, Name: &str) -> Option<&Value::DerivedValueEnum> {
		self.Values
			.iter()
			.find(|Each| Each.Name == Name)
			.map(|Each| &Each.Value)
	}

	/// The text column named `Name`, or the empty string when absent or not
	/// text.
	pub fn Column_Text(&self, Name: &str) -> String {
		match self.Column(Name) {
			Some(Value::DerivedValueEnum::Text(Text)) => Text.clone(),

			_ => String::new(),
		}
	}

	/// The unsigned column named `Name` as `usize`, or zero when absent or not
	/// unsigned.
	pub fn Column_Unsigned(&self, Name: &str) -> usize {
		match self.Column(Name) {
			Some(Value::DerivedValueEnum::Unsigned(Number)) => *Number as usize,

			_ => 0,
		}
	}

	/// The text-list column named `Name`, or an empty list when absent or not a
	/// list.
	pub fn Column_List(&self, Name: &str) -> Vec<String> {
		match self.Column(Name) {
			Some(Value::DerivedValueEnum::TextList(Items)) => Items.clone(),

			_ => Vec::new(),
		}
	}

	/// The flag column named `Name`, if present and a flag.
	pub fn Column_Flag(&self, Name: &str) -> Option<bool> {
		match self.Column(Name) {
			Some(Value::DerivedValueEnum::Flag(Flag)) => Some(*Flag),

			_ => None,
		}
	}

	/// The canonical Container identity (NoticeID) of this row.
	pub fn NoticeID(&self) -> &str { &self.Key }

	/// The Container subject Kind that owns this row.
	pub fn Subject(&self) -> Kind::DerivedKindEnum { self.Kind }

	/// The typed Body slots of this Container row.
	pub fn Slots(&self) -> &[Column::DerivedColumn] { &self.Values }

	/// The canonical Origin slot row projected from provenance and source
	/// digest.
	pub fn Origin(&self) -> Carrier::OriginFields {
		Carrier::OriginFields {
			Generator: self.Provenance.clone(),

			Upstream_Version: String::new(),

			Upstream_Digest: self.Source_Digest.clone(),

			Certificate: String::new(),

			Source: String::new(),
		}
	}

	/// The typed Body row of this derived Container row.
	pub fn Body(&self) -> Body::RowBodyRow {
		Body::RowBodyRow { Slots: self.Values.clone() }
	}

	/// The closed lifecycle status projected from the Status/State column,
	/// defaulting to Declared.
	pub fn Status(&self) -> Carrier::NoticeStatus::Enum {
		for Name in ["Status", "State"] {
			let Text = self.Column_Text(Name);

			if let Some(Status) = Carrier::NoticeStatus::From_Str(Text.as_str())
			{
				return Status;
			}
		}

		Carrier::NoticeStatus::Enum::Declared
	}

	/// The typed facet rows projected from columns named by the closed
	/// NoticeFacet catalog.
	pub fn Facets(&self) -> Vec<Carrier::FacetRow::Struct> {
		let mut Out: Vec<Carrier::FacetRow::Struct> = Vec::new();

		for Facet in Carrier::NoticeFacet::Enum::ALL {
			let Name = Facet.As_Str();

			let Prefixed = format!("Facets.{Name}");

			if self.Column(Name).is_none()
				&& self.Column(Prefixed.as_str()).is_none()
			{
				continue;
			}

			let Value = match self.Column(Name) {
				Some(_) => self.Column_Text(Name),

				None => self.Column_Text(Prefixed.as_str()),
			};

			if Value.is_empty() {
				continue;
			}

			Out.push(Carrier::FacetRow::Struct {
				ID: format!("{}/{}", self.Key, Name),

				Facet: *Facet,

				Subject: self.Key.clone(),

				Name: Name.to_string(),

				Value,

				Source: self.Kind.Name().to_string(),

				Provenance: self.Provenance.clone(),

				Weight: 1,
			});
		}

		Out
	}

	/// The canonical Container row projected from this row's subject, identity,
	/// Body slots, Origin and canonical slot columns.
	pub fn Container(&self) -> DerivedContainer { Slot::Decode(self) }

	/// Project a canonical Container row back to one derived row of `Kind`.
	pub fn From_Container(
		Kind: Kind::DerivedKindEnum,

		Container: &DerivedContainer,
	) -> DerivedRowType {
		DerivedRowType {
			Kind,

			Key: Container.NoticeID.clone(),

			Values: Slot::Encode(Container),

			Provenance: Container.Origin.Generator.clone(),

			Source_Digest: Container.Origin.Upstream_Digest.clone(),
		}
	}

	/// Build one canonical derived row from identity, Body payload slots and
	/// Origin.
	pub fn From_Slots(
		Kind: Kind::DerivedKindEnum,

		NoticeID: String,

		Slots: Vec<Column::DerivedColumn>,

		Provenance: String,

		Source_Digest: String,
	) -> DerivedRowType {
		let Container = DerivedContainer::From_Parts(
			NoticeID,
			Body::RowBodyRow { Slots },
			Carrier::NoticeStatus::Enum::Declared,
			String::new(),
			Carrier::RuleFields::default(),
			Carrier::OriginFields {
				Generator: Provenance,

				Upstream_Version: String::new(),

				Upstream_Digest: Source_Digest,

				Certificate: String::new(),

				Source: String::new(),
			},
			Carrier::ContainerMeasure::default(),
			Carrier::ContextFields::default(),
			Carrier::LinkFields::default(),
			Carrier::AbilityFields::default(),
			Carrier::ViewFields::default(),
			Carrier::StoreFields::default(),
			Carrier::LayoutFields::default(),
			Carrier::WireFields::default(),
			Carrier::ShapeFields::default(),
			Carrier::Channel::default(),
			Vec::new(),
		);

		DerivedRowType::From_Container(Kind, &Container)
	}
}

/// Typed body of one derived Container row: the ordered typed slots.
pub mod Body {
	/// One derived Container body: ordered typed slot values.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct RowBodyRow {
		/// Typed Body slots of the derived Container row.
		pub Slots: Vec<super::super::Column::DerivedColumn>,
	}
}

/// Container subject Kind of one derived Container row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DerivedSubject;

impl Carrier::Kind for DerivedSubject {
	type Body = Body::RowBodyRow;

	type Status = Carrier::NoticeStatus::Enum;

	type Authority = String;

	type Rule = Carrier::RuleFields;

	type Origin = Carrier::OriginFields;

	type Measure = Carrier::ContainerMeasure;

	type Context = Carrier::ContextFields;

	type Link = Carrier::LinkFields;

	type Ability = Carrier::AbilityFields;

	type View = Carrier::ViewFields;

	type Store = Carrier::StoreFields;

	type Layout = Carrier::LayoutFields;

	type Wire = Carrier::WireFields;

	type Shape = Carrier::ShapeFields;

	type Channel = Carrier::Channel;

	type Facets = Vec<Carrier::FacetRow::Struct>;

	const Name: &'static str = "Derived";
}

/// Canonical Container row of derived knowledge: `Container<DerivedSubject>`.
pub type DerivedContainer = Carrier::Container<DerivedSubject>;

#[cfg(test)]
mod Tests {
	use Carrier::{FacetRow, NoticeFacet, NoticeStatus};

	use super::DerivedRowType;
	use crate::Derived::{Column, Kind, Value};

	fn Row() -> DerivedRowType {
		DerivedRowType {
			Kind: Kind::DerivedKindEnum::Protocol,

			Key: String::from("row-1"),

			Values: vec![
				Column::DerivedColumn {
					Name: String::from("Text"),

					Value: Value::DerivedValueEnum::Text(String::from("hello")),
				},
				Column::DerivedColumn {
					Name: String::from("Number"),

					Value: Value::DerivedValueEnum::Unsigned(42),
				},
				Column::DerivedColumn {
					Name: String::from("Flag"),

					Value: Value::DerivedValueEnum::Flag(true),
				},
				Column::DerivedColumn {
					Name: String::from("List"),

					Value: Value::DerivedValueEnum::TextList(vec![
						String::from("a"),
						String::from("b"),
					]),
				},
				Column::DerivedColumn {
					Name: String::from("Status"),

					Value: Value::DerivedValueEnum::Text(String::from(
						"Verified",
					)),
				},
				Column::DerivedColumn {
					Name: String::from("Metadata"),

					Value: Value::DerivedValueEnum::Text(String::from(
						"kind=protocol",
					)),
				},
			],

			Provenance: String::from("Maintain.Test"),

			Source_Digest: String::new(),
		}
	}

	#[test]
	fn Round_Trip_Container_Row_And_Preserve_Typed_Slots() {
		let Row = Row();

		assert!(Row.Validate().is_ok());

		let Container = Row.Container();

		assert_eq!(Container.NoticeID, Row.NoticeID());

		assert_eq!(Container.Body.Slots.as_slice(), Row.Slots());

		assert_eq!(Container.Origin.Generator, Row.Provenance);

		assert_eq!(Container.Origin.Upstream_Digest, Row.Source_Digest);

		assert_eq!(Container.Status, NoticeStatus::Enum::Verified);

		let Round = DerivedRowType::From_Container(Row.Kind, &Container);

		assert!(Round.Validate().is_ok());

		assert_eq!(Round.Column_Text("NoticeID"), "row-1");

		assert_eq!(Round.Column_Text("Status"), "Verified");

		assert_eq!(Round.Column_Text("Body.Status"), "Verified");

		assert_eq!(Round.Container().Status, NoticeStatus::Enum::Verified);

		assert_eq!(Round.Container().Origin.Generator, "Maintain.Test");

		assert!(
			Container
				.Facets
				.iter()
				.any(|Facet| Facet.Facet == NoticeFacet::Enum::Metadata)
		);

		for Facet in &Container.Facets {
			assert_eq!(Facet.Facet.As_Str(), Facet.Name);

			assert_eq!(Facet.Subject, Container.NoticeID);

			assert!(Facet.ID.starts_with(&Container.NoticeID));
		}

		let mut No_Status = Row.clone();

		No_Status.Values.retain(|Each| Each.Name != "Status");

		assert_eq!(No_Status.Container().Status, NoticeStatus::Enum::Declared);
	}

	#[test]
	fn Refuse_Invalid_Row_Bodies() {
		let Base = Row();

		let mut Empty_Key = Base.clone();

		Empty_Key.Key.clear();

		assert!(Empty_Key.Validate().is_err());

		let mut Empty_Provenance = Base.clone();

		Empty_Provenance.Provenance.clear();

		assert!(Empty_Provenance.Validate().is_err());

		let mut Malformed_Digest = Base.clone();

		Malformed_Digest.Source_Digest = String::from("xyz");

		assert!(Malformed_Digest.Validate().is_err());

		let mut Unnamed = Base.clone();

		Unnamed.Values[0].Name.clear();

		assert!(Unnamed.Validate().is_err());

		let mut Duplicate = Base.clone();

		Duplicate.Values.push(Duplicate.Values[0].clone());

		assert!(Duplicate.Validate().is_err());

		let mut Valid_Digest = Base.clone();

		Valid_Digest.Source_Digest = "a".repeat(64);

		assert!(Valid_Digest.Validate().is_ok());
	}

	#[test]
	fn Read_Typed_Slots_With_Absence_Law() {
		let Row = Row();

		assert_eq!(Row.Column_Text("Text"), "hello");

		assert_eq!(Row.Column_Text("Number"), "");

		assert_eq!(Row.Column_Text("Missing"), "");

		assert_eq!(Row.Column_Unsigned("Number"), 42);

		assert_eq!(Row.Column_Unsigned("Text"), 0);

		assert_eq!(Row.Column_Unsigned("Missing"), 0);

		assert_eq!(Row.Column_Flag("Flag"), Some(true));

		assert_eq!(Row.Column_Flag("Text"), None);

		assert_eq!(Row.Column_Flag("Missing"), None);

		assert_eq!(
			Row.Column_List("List"),
			vec![String::from("a"), String::from("b")]
		);

		assert!(Row.Column_List("Text").is_empty());

		assert!(Row.Column_List("Missing").is_empty());

		assert!(matches!(
			Row.Column("Text"),
			Some(Value::DerivedValueEnum::Text(_))
		));

		assert!(Row.Column("Missing").is_none());
	}

	#[test]
	fn Key_Facets_By_Closed_Family_And_Replace_By_Key() {
		for Facet in NoticeFacet::Enum::ALL {
			assert_eq!(
				NoticeFacet::Enum::From_Str(Facet.As_Str()),
				Some(*Facet)
			);
		}

		assert!(NoticeFacet::Enum::From_Str("Unknown").is_none());

		let mut Collection = Carrier::Facets::New();

		assert!(Collection.Is_Empty());

		for Value in ["one", "two"] {
			let Row = Carrier::Facet::From_Body(
				String::from("facet/metadata"),
				FacetRow::Struct {
					ID: String::from("facet/metadata"),
					Facet: NoticeFacet::Enum::Metadata,
					Subject: String::from("row-1"),
					Name: String::from("Metadata"),
					Value: String::from(Value),
					Source: String::from("test"),
					Provenance: String::from("test"),
					Weight: 1,
				},
			);

			Collection.Insert(Row);
		}

		assert_eq!(Collection.Len(), 1);

		assert_eq!(
			Collection
				.Get(NoticeFacet::Enum::Metadata)
				.expect("metadata facet")
				.Body
				.Value,
			"two"
		);

		assert!(Collection.Get(NoticeFacet::Enum::Observation).is_none());
	}
}

use super::{Column, Kind, Slot, Value};

//! # LibraryStore::Derived::Kind::Table: the generated descriptor rows for every derived kind
//!
//! ## Contract
//!
//! - Define_Derived_Kind_Table! in
//!   Tabular::Storage::Table::Derived::Declarations is the one authored row list;
//!   Rows, Declarations and Steps are generated from it and expose kind
//!   identity/doc/name/table/producer/version/codec tag/columns/slots and
//!   migration spec for Kind, Schema, Codec and Migration.
//! - Validate refuses duplicate kind/name/table/tag, reserved tag 14, empty
//!   columns/slots, invalid version or migration and empty producer/doc. Covers
//!   refuses a descriptor list that does not match the given kind order
//!   one-for-one (missing, extra, duplicate or reordered kinds).
//! - Migration defaults to 1 -> 2 CanonicalSlots Canonicalize; a row may
//!   override it with Migration: (From, To, "Change", Apply).
//!
//! ## Limits
//!
//! - Descriptor and migration data generation only; schema lookup, codec tag
//!   lookup and migration application live in the sibling modules.

/// One migration specification generated for a derived kind.
#[derive(Clone, Copy)]
pub struct MigrationSpec {
	/// Schema version the step starts at.
	pub From: u32,

	/// Schema version the step ends at.
	pub To: u32,

	/// Stable change name reported by migration diagnostics.
	pub Change: &'static str,

	/// Row transform applied to every row of the kind.
	pub Apply: fn(&mut crate::Derived::Row::DerivedRowType) -> Result<(), String>,
}

/// One generated descriptor for a derived kind.
#[derive(Clone, Copy)]
pub struct Descriptor {
	/// Closed kind variant.
	pub Kind: super::DerivedKindEnum,

	/// Portable kind documentation.
	pub Doc: &'static str,

	/// Stable kind label.
	pub Name: &'static str,

	/// Redb table name.
	pub Table: &'static str,

	/// Owning producer id.
	pub Producer: &'static str,

	/// Declared schema version.
	pub Version: u32,

	/// Stable codec wire tag.
	pub Tag: u8,

	/// Declared schema columns in stable order.
	pub Columns: &'static [crate::Derived::Schema::Column::SchemaColumnType],

	/// Canonical Container slot set.
	pub Slots: &'static [Carrier::Slot::Enum],

	/// Migration specification for the kind.
	pub Migration: MigrationSpec,
}

/// Validates descriptor identity, uniqueness, columns, slots and migration.
pub fn Validate(Entries: &[Descriptor]) -> Result<(), String> {
	if Entries.is_empty() {
		return Err(String::from("derived kind table has no descriptors"));
	}

	let mut Kinds: Vec<super::DerivedKindEnum> = Vec::new();
	let mut Names: Vec<&str> = Vec::new();
	let mut Tables: Vec<&str> = Vec::new();
	let mut Tags: Vec<u8> = Vec::new();

	for Row in Entries {
		if Row.Doc.trim().is_empty() {
			return Err(format!("derived kind {} needs a Doc", Row.Name));
		}

		if Row.Name.trim().is_empty() {
			return Err(String::from("derived kind descriptor needs a non-empty Name"));
		}

		if Row.Table.trim().is_empty() {
			return Err(format!("derived kind {} needs a non-empty Table", Row.Name));
		}

		if Row.Producer.trim().is_empty() {
			return Err(format!("derived kind {} needs a non-empty Producer", Row.Name));
		}

		if Row.Version == 0 {
			return Err(format!("derived kind {} needs a positive Version", Row.Name));
		}

		if Row.Tag == 0 {
			return Err(format!("derived kind {} needs a positive codec Tag", Row.Name));
		}

		if Row.Tag == 14 {
			return Err(format!("derived kind {} uses reserved codec tag 14", Row.Name));
		}

		if Kinds.contains(&Row.Kind) {
			return Err(format!("derived kind {} has a duplicate descriptor", Row.Name));
		}
		Kinds.push(Row.Kind);

		if Names.contains(&Row.Name) {
			return Err(format!("derived kind name {} is declared twice", Row.Name));
		}
		Names.push(Row.Name);

		if Tables.contains(&Row.Table) {
			return Err(format!("derived table {} is declared twice", Row.Table));
		}
		Tables.push(Row.Table);

		if Tags.contains(&Row.Tag) {
			return Err(format!("derived codec tag {} is declared twice", Row.Tag));
		}
		Tags.push(Row.Tag);

		if Row.Columns.is_empty() {
			return Err(format!("derived kind {} declares no columns", Row.Name));
		}

		let mut Seen_Columns: Vec<&str> = Vec::new();

		for Column in Row.Columns {
			if Column.Name.trim().is_empty() {
				return Err(format!("derived kind {} has an unnamed column", Row.Name));
			}

			if Column.Shapes.is_empty() {
				return Err(format!(
					"derived kind {} column {} declares no shape",
					Row.Name, Column.Name
				));
			}

			if Seen_Columns.contains(&Column.Name) {
				return Err(format!(
					"derived kind {} repeats column {}",
					Row.Name, Column.Name
				));
			}

			Seen_Columns.push(Column.Name);
		}

		if Row.Slots.is_empty() {
			return Err(format!("derived kind {} declares no slots", Row.Name));
		}

		if Row.Migration.From >= Row.Migration.To {
			return Err(format!(
				"derived kind {} migration must move forward ({} -> {})",
				Row.Name, Row.Migration.From, Row.Migration.To
			));
		}

		if Row.Migration.Change.trim().is_empty() {
			return Err(format!("derived kind {} migration needs a Change", Row.Name));
		}
	}

	Ok(())
}

/// Validates that one descriptor list covers the given kind order exactly once.
pub fn Covers(
	Kinds: &[super::DerivedKindEnum],
	Entries: &[Descriptor],
) -> Result<(), String> {
	if Kinds.len() != Entries.len() {
		return Err(format!(
			"derived kind table has {} descriptor(s) for {} kind(s)",
			Entries.len(),
			Kinds.len()
		));
	}

	let mut Seen: Vec<super::DerivedKindEnum> = Vec::new();

	for (Index, Kind) in Kinds.iter().enumerate() {
		if Seen.contains(Kind) {
			return Err(format!("derived kind table repeats kind {}", Kind.Name()));
		}

		Seen.push(*Kind);

		if Entries[Index].Kind != *Kind {
			return Err(format!(
				"derived kind table descriptor {} is {}, expected {}",
				Index,
				Entries[Index].Kind.Name(),
				Kind.Name()
			));
		}
	}

	Ok(())
}

const Slots_Core: &[Carrier::Slot::Enum] = &[
	Carrier::Slot::Enum::Identity,
	Carrier::Slot::Enum::Body,
	Carrier::Slot::Enum::Status,
	Carrier::Slot::Enum::Origin,
];

const Slots_StateAuthority: &[Carrier::Slot::Enum] = &[
	Carrier::Slot::Enum::Identity,
	Carrier::Slot::Enum::Body,
	Carrier::Slot::Enum::Status,
	Carrier::Slot::Enum::Authority,
	Carrier::Slot::Enum::Origin,
	Carrier::Slot::Enum::Measure,
	Carrier::Slot::Enum::Context,
	Carrier::Slot::Enum::Channel,
	Carrier::Slot::Enum::Link,
	Carrier::Slot::Enum::Facets,
];

const Slots_Shape: &[Carrier::Slot::Enum] = &[
	Carrier::Slot::Enum::Identity,
	Carrier::Slot::Enum::Body,
	Carrier::Slot::Enum::Status,
	Carrier::Slot::Enum::Origin,
	Carrier::Slot::Enum::Shape,
];

const Slots_ContextShape: &[Carrier::Slot::Enum] = &[
	Carrier::Slot::Enum::Identity,
	Carrier::Slot::Enum::Body,
	Carrier::Slot::Enum::Status,
	Carrier::Slot::Enum::Origin,
	Carrier::Slot::Enum::Context,
	Carrier::Slot::Enum::Shape,
];

const Slots_MeasuredShape: &[Carrier::Slot::Enum] = &[
	Carrier::Slot::Enum::Identity,
	Carrier::Slot::Enum::Body,
	Carrier::Slot::Enum::Status,
	Carrier::Slot::Enum::Origin,
	Carrier::Slot::Enum::Measure,
	Carrier::Slot::Enum::Context,
	Carrier::Slot::Enum::Shape,
];

const Slots_Certificate: &[Carrier::Slot::Enum] = &[
	Carrier::Slot::Enum::Identity,
	Carrier::Slot::Enum::Body,
	Carrier::Slot::Enum::Status,
	Carrier::Slot::Enum::Origin,
	Carrier::Slot::Enum::Measure,
	Carrier::Slot::Enum::Context,
	Carrier::Slot::Enum::Facets,
];

const Slots_AlembicFlow: &[Carrier::Slot::Enum] = &[
	Carrier::Slot::Enum::Identity,
	Carrier::Slot::Enum::Body,
	Carrier::Slot::Enum::Status,
	Carrier::Slot::Enum::Origin,
	Carrier::Slot::Enum::Context,
	Carrier::Slot::Enum::Link,
	Carrier::Slot::Enum::Shape,
];

const Slots_Full: &[Carrier::Slot::Enum] = &[
	Carrier::Slot::Enum::Identity,
	Carrier::Slot::Enum::Body,
	Carrier::Slot::Enum::Status,
	Carrier::Slot::Enum::Authority,
	Carrier::Slot::Enum::Rule,
	Carrier::Slot::Enum::Origin,
	Carrier::Slot::Enum::Measure,
	Carrier::Slot::Enum::Context,
	Carrier::Slot::Enum::Channel,
	Carrier::Slot::Enum::Link,
	Carrier::Slot::Enum::Ability,
	Carrier::Slot::Enum::View,
	Carrier::Slot::Enum::Store,
	Carrier::Slot::Enum::Layout,
	Carrier::Slot::Enum::Wire,
	Carrier::Slot::Enum::Shape,
	Carrier::Slot::Enum::Facets,
];

macro_rules! Slot_Set_Value {
	(Core) => { Slots_Core };
	(StateAuthority) => { Slots_StateAuthority };
	(Shape) => { Slots_Shape };
	(ContextShape) => { Slots_ContextShape };
	(MeasuredShape) => { Slots_MeasuredShape };
	(Certificate) => { Slots_Certificate };
	(AlembicFlow) => { Slots_AlembicFlow };
	(Full) => { Slots_Full };
}

macro_rules! Migration_Spec {
	() => {
		MigrationSpec {
			From: 1,
			To: 2,
			Change: "CanonicalSlots",
			Apply: crate::Derived::Migration::Canonicalize::Fn,
		}
	};
	($From:literal, $To:literal, $Change:literal, $Apply:ident) => {
		MigrationSpec {
			From: $From,
			To: $To,
			Change: $Change,
			Apply: $Apply,
		}
	};
}

macro_rules! Migration_Step {
	($Variant:ident) => {
		crate::Derived::Migration::Step::MigrationStepType {
			Kind: super::DerivedKindEnum::$Variant,
			From: 1,
			To: 2,
			Change: "CanonicalSlots",
			Apply: crate::Derived::Migration::Canonicalize::Fn,
		}
	};
	($Variant:ident, $From:literal, $To:literal, $Change:literal, $Apply:ident) => {
		crate::Derived::Migration::Step::MigrationStepType {
			Kind: super::DerivedKindEnum::$Variant,
			From: $From,
			To: $To,
			Change: $Change,
			Apply: $Apply,
		}
	};
}

macro_rules! Table_Rows {
	(
		$(
			$Variant:ident {
				Doc: $Doc:literal,
				Name: $Name:literal,
				Table: $Table:literal,
				Producer: $Producer:literal,
				Version: $Version:literal,
				Tag: $Tag:literal,
				Columns: [ $( $Shape:ident ( $Col:literal ) ),* ],
				Slots: $Slots:ident
				$(, Migration: ( $From:literal, $To:literal, $Change:literal, $Apply:ident ) )?
			}
		),* $(,)?
	) => {
		/// Generated descriptor rows in declaration order.
		pub static Rows: &[Descriptor] = &[
			$(
				Descriptor {
					Kind: super::DerivedKindEnum::$Variant,
					Doc: $Doc,
					Name: $Name,
					Table: $Table,
					Producer: $Producer,
					Version: $Version,
					Tag: $Tag,
					Columns: &[ $( crate::Derived::Schema::Column::$Shape($Col) ),* ],
					Slots: Slot_Set_Value!($Slots),
					Migration: Migration_Spec!($( $From, $To, $Change, $Apply )?),
				},
			)*
		];

		/// Generated schema declarations in declaration order.
		pub static Declarations: &[crate::Derived::Schema::Declaration::SchemaDeclaration] = &[
			$(
				crate::Derived::Schema::Declaration::SchemaDeclaration {
					Kind: super::DerivedKindEnum::$Variant,
					Producer: $Producer,
					Version: $Version,
					Columns: &[ $( crate::Derived::Schema::Column::$Shape($Col) ),* ],
				},
			)*
		];

		/// Generated migration steps in declaration order.
		pub static Steps: &[crate::Derived::Migration::Step::MigrationStepType] = &[
			$(
				Migration_Step!($Variant $(, $From, $To, $Change, $Apply )?),
			)*
		];
	};
}

Tabular::Define_Derived_Kind_Table!(Table_Rows);

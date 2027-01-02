//! # Carrier::Ontology::Migration::Registry: typed migration registry, summary and descriptor bridge
//!
//! ## Contract
//!
//! - `MigrationRegistry::Struct` is the typed join of the canonical
//!   `TypeRegistry` (descriptors keyed by `TypeID`) and the resolved curated
//!   overrides; it stores no parallel `MigrationEntryRow` table.
//!   `MigrationEntryRow` rows are computed on demand from that join.
//! - `MigrationSummary::Struct` aggregates additive counts per status, family,
//!   category, declaration kind, compatibility requirement and origin from the
//!   same computed rows.
//! - `MigrationRegistry::Struct::Join` resolves curated rows against a supplied
//!   `Inventory::Snapshot`, builds `MigrationEntryRow` rows and reports
//!   derived-only declarations as `InventoryOnly`;
//!   `MigrationRegistry::Struct::From_Curated_And_Inventory` joins the current
//!   curated projection.
//! - `Type_Registry` returns the joined canonical `TypeRegistry` directly and
//!   `Descriptors` projects its descriptors (Ontology bridge).
//!
//! ## Limits
//!
//! - In-memory typed view only; persistence lives in Store::Derived, generation
//!   in Maintain.

/// Structured result of joining curated metadata with a derived inventory.
pub mod JoinReport {
	/// One join report.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// Number of curated rows considered.
		pub Curated: usize,

		/// Number of curated rows resolved to a derived declaration.
		pub Resolved: usize,

		/// Number of unresolved Removed/Deprecated rows (skipped, not in Rows).
		pub Removed: usize,

		/// Derived declaration TypeIDs not claimed by any curated row.
		pub InventoryOnly: Vec<String>,
	}
}

/// Additive migration summary computed from registry rows.
pub mod MigrationSummary {
	/// One additive migration summary.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// Total number of registry rows.
		pub Total: usize,

		/// Counts indexed by `MigrationStatus::Enum::Rank`.
		pub Statuses: Vec<usize>,

		/// Counts indexed by `TypeFamily::Enum::ALL` position.
		pub Families: Vec<usize>,

		/// Counts indexed by `TypeCategory::Enum::ALL` position.
		pub Categories: Vec<usize>,

		/// Counts indexed by `DeclarationKind::Enum::Rank`.
		pub Declarations: Vec<usize>,

		/// Counts indexed by `CompatibilityRequirement::Enum::Rank`.
		pub Compatibilities: Vec<usize>,

		/// Counts indexed by `DeclarationOrigin::Enum::Rank`.
		pub Origins: Vec<usize>,

		/// Rows whose canonical name differs from the old name.
		pub Aliased: usize,

		/// Rows recording field transitions.
		pub WithFields: usize,

		/// Rows recording dependencies.
		pub WithDependencies: usize,
	}

	impl Struct {
		/// Builds an empty zeroed summary.
		pub fn New() -> Self {
			Self {
				Total: 0,

				Statuses: vec![0; crate::Ontology::Migration::Status::MigrationStatus::Enum::ALL.len()],

				Families: vec![0; crate::Ontology::Classification::TypeFamily::Enum::ALL.len()],

				Categories: vec![0; crate::Ontology::Classification::TypeCategory::Enum::ALL.len()],

				Declarations: vec![0; crate::Ontology::Migration::Entry::DeclarationKind::Enum::ALL.len()],

				Compatibilities: vec![0; crate::Ontology::Migration::Compatibility::CompatibilityRequirement::Enum::ALL.len()],

				Origins: vec![0; crate::Ontology::Migration::Entry::DeclarationOrigin::Enum::ALL.len()],

				Aliased: 0, WithFields: 0, WithDependencies: 0,
			}
		}

		/// Computes the summary of one registry view.
		pub fn Of(
			Registry:&crate::Ontology::Migration::Registry::MigrationRegistry::Struct,
		) -> Self {
			let mut Summary = Self::New();

			for Row in Registry.Entries() {
				Summary.Total += 1;

				Summary.Statuses[Row.Status.Rank()] += 1;

				Summary.Families
					[crate::Ontology::Migration::Validation::Family_Rank(
						Row.Family,
					)] += 1;

				Summary.Categories
					[crate::Ontology::Migration::Validation::Category_Rank(
						Row.Category,
					)] += 1;

				Summary.Declarations[Row.Declaration.Rank()] += 1;

				Summary.Compatibilities[Row.Compatibility.Rank()] += 1;

				Summary.Origins[Row.Origin.Rank()] += 1;

				if Row.Is_Renamed() {
					Summary.Aliased += 1;
				}

				if Row.Has_Field_Changes() {
					Summary.WithFields += 1;
				}

				if !Row.Dependencies.is_empty() {
					Summary.WithDependencies += 1;
				}
			}

			Summary
		}

		/// Count of rows in one status.
		pub fn Status_Count(
			&self,
			Status: crate::Ontology::Migration::Status::MigrationStatus::Enum,
		) -> usize {
			self.Statuses.get(Status.Rank()).copied().unwrap_or(0)
		}

		/// Count of rows in one family.
		pub fn Family_Count(
			&self,
			Family: crate::Ontology::Classification::TypeFamily::Enum,
		) -> usize {
			self.Families
				.get(crate::Ontology::Migration::Validation::Family_Rank(
					Family,
				))
				.copied()
				.unwrap_or(0)
		}

		/// Count of rows in one category.
		pub fn Category_Count(
			&self,
			Category: crate::Ontology::Classification::TypeCategory::Enum,
		) -> usize {
			self.Categories
				.get(crate::Ontology::Migration::Validation::Category_Rank(
					Category,
				))
				.copied()
				.unwrap_or(0)
		}

		/// Count of rows in one declaration kind.
		pub fn Declaration_Count(
			&self,
			Kind: crate::Ontology::Migration::Entry::DeclarationKind::Enum,
		) -> usize {
			self.Declarations.get(Kind.Rank()).copied().unwrap_or(0)
		}

		/// Count of rows in one compatibility requirement.
		pub fn Compatibility_Count(
			&self,
			Compatibility:crate::Ontology::Migration::Compatibility::CompatibilityRequirement::Enum,
		) -> usize {
			self.Compatibilities.get(Compatibility.Rank()).copied().unwrap_or(0)
		}

		/// Count of rows in one origin.
		pub fn Origin_Count(
			&self,
			Origin: crate::Ontology::Migration::Entry::DeclarationOrigin::Enum,
		) -> usize {
			self.Origins.get(Origin.Rank()).copied().unwrap_or(0)
		}

		/// Whether the manifest covers at least one row and leaves nothing
		/// Unclassified.
		pub fn Is_Complete(&self) -> bool {
			self.Total > 0 && self.Status_Count(crate::Ontology::Migration::Status::MigrationStatus::Enum::Unclassified) == 0
		}

		/// Whether every per-dimension count vector sums to Total.
		pub fn Additive(&self) -> bool {
			self.Statuses.iter().sum::<usize>() == self.Total
				&& self.Families.iter().sum::<usize>() == self.Total
				&& self.Categories.iter().sum::<usize>() == self.Total
				&& self.Declarations.iter().sum::<usize>() == self.Total
				&& self.Compatibilities.iter().sum::<usize>() == self.Total
				&& self.Origins.iter().sum::<usize>() == self.Total
		}
	}
}

/// Canonical typed migration registry view keyed by `TypeID`: the join of the
/// canonical `TypeRegistry` and the resolved curated overrides.
pub mod MigrationRegistry {
	/// One resolved curated override: genuine migration intent plus the derived
	/// declaration facts used to resolve paths/modules at lookup time.
	#[derive(Debug, Clone)]
	struct Resolved {
		Entry: crate::Ontology::Migration::CuratedEntry::Struct,

		Declaration: crate::Ontology::Migration::Inventory::DeclarationRow::Struct,
	}

	/// One typed migration registry: canonical `TypeRegistry` + curated overrides.
	#[derive(Debug, Clone)]
	pub struct Struct {
		/// Canonical descriptors keyed by `TypeID` (the registry view).
		pub Types: crate::Ontology::Registry::TypeRegistry,

		/// Resolved curated overrides keyed by stable legacy `TypeID`;
		/// old/new paths and module rows are derived from the declaration facts,
		/// never stored as a parallel authored table.
		Overrides: bbtree::unsync::BBTreeMap<
			crate::Ontology::Identity::TypeID,
			Resolved,
		>,

		/// Derived declaration TypeIDs not claimed by any curated row.
		pub InventoryOnly: Vec<String>,
	}

	impl Struct {
		/// Builds an empty registry.
		pub fn New() -> Self {
			Self {
				Types: crate::Ontology::Registry::TypeRegistry::New(),

				Overrides: bbtree::unsync::BBTreeMap::new(),

				InventoryOnly: Vec::new(),
			}
		}

		/// Builds the registry by joining the current curated projection with a
		/// supplied derived inventory snapshot.
		pub fn From_Curated_And_Inventory(
			Snapshot: &crate::Ontology::Migration::Inventory::Snapshot::Struct,
		) -> Result<Self, String> {
			let Curated = crate::Ontology::Migration::Manifest::Curated();

			crate::Ontology::Migration::Validation::Validate_Curated_Rows(&Curated)?;

			let (Registry, _Report) = Self::Join(&Curated, Snapshot)?;

			Ok(Registry)
		}

		/// Joins one curated row slice with one derived inventory snapshot,
		/// failing on unresolved curated rows unless their status is
		/// Removed/Deprecated, and reports derived-only inventory rows.
		pub fn Join(
			Curated: &[crate::Ontology::Migration::CuratedEntry::Struct],
			Snapshot: &crate::Ontology::Migration::Inventory::Snapshot::Struct,
		) -> Result<(Self, crate::Ontology::Migration::Registry::JoinReport::Struct), String> {
			Snapshot.Validate()?;

			for Entry in Curated {
				crate::Ontology::Migration::Validation::Validate_Curated_Entry(Entry)?;
			}

			let Resolved =
				crate::Ontology::Migration::Inventory::Resolve::Fn(Curated, Snapshot)?;

			let mut Registry = Self::New();

			let mut Claimed: Vec<bool> = vec![false; Snapshot.Declarations.len()];

			let mut Resolved_Count = 0usize;

			let mut Removed = 0usize;

			for (Index, Match) in Resolved.iter().enumerate() {
				match Match {
					Some(Declaration_Index) => {
						Registry.Register(
							&Curated[Index],
							&Snapshot.Declarations[*Declaration_Index],
						)?;

						Claimed[*Declaration_Index] = true;

						Resolved_Count += 1;
					},

					None => Removed += 1,
				}
			}

			let mut Inventory_Only: Vec<String> = Snapshot
				.Declarations
				.iter()
				.enumerate()
				.filter(|Pair| !Claimed[Pair.0])
				.map(|Pair| Pair.1.TypeID.clone())
				.collect();

			Inventory_Only.sort();

			Registry.InventoryOnly = Inventory_Only.clone();

			let Report = crate::Ontology::Migration::Registry::JoinReport::Struct {
				Curated: Curated.len(),
				Resolved: Resolved_Count,
				Removed,
				InventoryOnly: Inventory_Only,
			};

			Ok((Registry, Report))
		}

		/// Derived declaration TypeIDs not claimed by any curated row.
		pub fn Inventory_Only(&self) -> &[String] { &self.InventoryOnly }

		/// Registers one curated override against its resolved derived declaration,
		/// validating the computed joined row and storing the canonical descriptor
		/// plus the resolved curated override (not a parallel entry table).
		pub fn Register(
			&mut self,
			Entry: &crate::Ontology::Migration::CuratedEntry::Struct,
			Declaration: &crate::Ontology::Migration::Inventory::DeclarationRow::Struct,
		) -> Result<(), String> {
			if self.Overrides.get(&Entry.ID.to_string()).is_some() {
				return Err(format!(
					"migration entry {} is registered twice",
					Entry.ID
				));
			}

			let Row = Self::Row_Of(Entry, Declaration)?;

			self.Types.Register(Self::Descriptor_Of(&Row));

			let _ = self.Overrides.insert(
				Row.ID.clone(),
				Resolved { Entry: *Entry, Declaration: Declaration.clone() },
			);

			Ok(())
		}

		/// Computes one joined row from a curated override and its derived declaration.
		fn Row_Of(
			Entry: &crate::Ontology::Migration::CuratedEntry::Struct,
			Declaration: &crate::Ontology::Migration::Inventory::DeclarationRow::Struct,
		) -> Result<crate::Ontology::Migration::Entry::MigrationEntryRow::Struct, String> {
			let Group = crate::Ontology::Migration::Classification::Get(
				Entry.Classification,
			)
			.ok_or_else(|| {
				format!(
					"migration entry {} references unknown classification {}",
					Entry.ID, Entry.Classification
				)
			})?;

			let Row =
				crate::Ontology::Migration::Entry::MigrationEntryRow::Struct {
					ID: Entry.ID.to_string(),

					OldName: Entry.Old_Name().to_string(),

					CanonicalName: Entry.CanonicalName.to_string(),

					Family: Group.Family,

					Category: Group.Category,

					MetaType: Group.MetaType,

					Roles: Group.Roles.to_vec(),

					Capabilities: Group.Capabilities.to_vec(),

					Declaration: Declaration.Declaration,

					Origin: Declaration.Origin,

					Module: Declaration.Module.clone(),

					OldPath: Declaration.Path.clone(),

					NewPath: Entry
						.NewPath
						.unwrap_or(Declaration.Path.as_str())
						.to_string(),

					Fields: Entry.Fields.to_vec(),

					Compatibility: Group.Compatibility,

					Dependencies: Entry
						.Dependencies
						.iter()
						.map(|Each| Each.to_string())
						.collect(),

					Rationale: Group.Rationale.to_string(),

					Status: Group.Status,
				};

			crate::Ontology::Migration::Validation::Validate_Entry_Row(&Row)?;

			Ok(Row)
		}

		/// Projects one computed joined row into its canonical descriptor.
		fn Descriptor_Of(
			Row: &crate::Ontology::Migration::Entry::MigrationEntryRow::Struct,
		) -> crate::Ontology::Descriptor::TypeDescriptor {
			let Fields:Vec<crate::Ontology::Descriptor::TypeField> = Row.Fields.iter().filter(|Each| !Each.NewName.is_empty()).map(|Each| crate::Ontology::Descriptor::TypeField { Name: Each.NewName.to_string(), Type: if Each.NewType.is_empty() { String::from("Unknown") } else { Each.NewType.to_string() }, Role: crate::Ontology::Classification::TypeRole::Enum::Contained, Required: true, Cardinality: 0, Facet: crate::NoticeFacet::Enum::Metadata }).collect();

			let Aliases: Vec<String> = if Row.CanonicalName != Row.OldName {
				vec![Row.OldName.clone()]
			} else {
				Vec::new()
			};

			let Module = Row.Module.clone();

			crate::Ontology::Descriptor::TypeDescriptor::From_Body(
				Row.ID.clone(),
				crate::Ontology::Descriptor::TypeDescriptorRow::Struct {
					TypeID: Row.ID.clone(),
					Name: Row.CanonicalName.clone(),
					Family: Row.Family,
					Category: Row.Category,
					MetaType: Row.MetaType,
					Roles: Row.Roles.clone(),
					Capabilities: Row.Capabilities.clone(),
					Parents: Vec::new(),
					Aliases,
					Fields,
					Slots: Vec::new(),
					Relations: Vec::new(),
					Module,
					Source: Row.OldPath.clone(),
				},
			)
		}

		/// Computes one joined row by old type identity.
		pub fn Get(
			&self,
			ID: &str,
		) -> Option<crate::Ontology::Migration::Entry::MigrationEntryRow::Struct>
		{
			let Resolved = self.Overrides.get(&ID.to_string())?;

			Self::Row_Of(&Resolved.Entry, &Resolved.Declaration).ok()
		}

		/// Whether one old type identity exists in the registry.
		pub fn Contains(&self, ID: &str) -> bool { self.Get(ID).is_some() }

		/// Number of registry rows.
		pub fn Len(&self) -> usize { self.Overrides.len() }

		/// Whether the registry holds no rows.
		pub fn Is_Empty(&self) -> bool { self.Overrides.is_empty() }

		/// Every computed row in ordered `TypeID` order.
		pub fn Entries(
			&self,
		) -> Vec<crate::Ontology::Migration::Entry::MigrationEntryRow::Struct> {
			self.Overrides
				.values()
				.map(|Each| {
					Self::Row_Of(&Each.Entry, &Each.Declaration)
						.expect("registered migration override must project")
				})
				.collect()
		}

		/// Every old declared type name in ordered order.
		pub fn Old_Names(&self) -> Vec<String> {
			self.Entries().into_iter().map(|Each| Each.OldName).collect()
		}

		/// Rows whose old declared name matches.
		pub fn Find_By_Old_Name(
			&self,
			Name: &str,
		) -> Vec<crate::Ontology::Migration::Entry::MigrationEntryRow::Struct> {
			self.Entries().into_iter().filter(|Each| Each.OldName == Name).collect()
		}

		/// Rows whose canonical target name matches.
		pub fn Find_By_Canonical_Name(
			&self,
			Name: &str,
		) -> Vec<crate::Ontology::Migration::Entry::MigrationEntryRow::Struct> {
			self.Entries()
				.into_iter()
				.filter(|Each| Each.CanonicalName == Name)
				.collect()
		}

		/// Rows in one status.
		pub fn By_Status(
			&self,
			Status: crate::Ontology::Migration::Status::MigrationStatus::Enum,
		) -> Vec<crate::Ontology::Migration::Entry::MigrationEntryRow::Struct> {
			self.Entries().into_iter().filter(|Each| Each.Status == Status).collect()
		}

		/// Rows in one family.
		pub fn By_Family(
			&self,
			Family: crate::Ontology::Classification::TypeFamily::Enum,
		) -> Vec<crate::Ontology::Migration::Entry::MigrationEntryRow::Struct> {
			self.Entries().into_iter().filter(|Each| Each.Family == Family).collect()
		}

		/// Rows in one category.
		pub fn By_Category(
			&self,
			Category: crate::Ontology::Classification::TypeCategory::Enum,
		) -> Vec<crate::Ontology::Migration::Entry::MigrationEntryRow::Struct> {
			self.Entries().into_iter().filter(|Each| Each.Category == Category).collect()
		}

		/// Rows in one declaration kind.
		pub fn By_Declaration(
			&self,
			Kind: crate::Ontology::Migration::Entry::DeclarationKind::Enum,
		) -> Vec<crate::Ontology::Migration::Entry::MigrationEntryRow::Struct> {
			self.Entries().into_iter().filter(|Each| Each.Declaration == Kind).collect()
		}

		/// Rows in one compatibility requirement.
		pub fn By_Compatibility(
			&self,
			Compatibility:crate::Ontology::Migration::Compatibility::CompatibilityRequirement::Enum,
		) -> Vec<crate::Ontology::Migration::Entry::MigrationEntryRow::Struct> {
			self.Entries()
				.into_iter()
				.filter(|Each| Each.Compatibility == Compatibility)
				.collect()
		}

		/// Rows in one origin.
		pub fn By_Origin(
			&self,
			Origin: crate::Ontology::Migration::Entry::DeclarationOrigin::Enum,
		) -> Vec<crate::Ontology::Migration::Entry::MigrationEntryRow::Struct> {
			self.Entries().into_iter().filter(|Each| Each.Origin == Origin).collect()
		}

		/// Computes the additive migration summary.
		pub fn Summary(
			&self,
		) -> crate::Ontology::Migration::Registry::MigrationSummary::Struct
		{
			crate::Ontology::Migration::Registry::MigrationSummary::Struct::Of(
				self,
			)
		}

		/// Validates every row and the summary additivity.
		pub fn Validate(&self) -> Result<(), String> {
			crate::Ontology::Migration::Validation::Validate_Registry(self)
		}

		/// Projects the canonical registry descriptors (Ontology bridge).
		pub fn Descriptors(
			&self,
		) -> Vec<crate::Ontology::Descriptor::TypeDescriptor> {
			self.Types.Descriptors().into_iter().cloned().collect()
		}

		/// Returns the canonical `TypeRegistry` view (Ontology bridge).
		pub fn Type_Registry(&self) -> crate::Ontology::Registry::TypeRegistry {
			self.Types.clone()
		}
	}

	/// Joins one curated row slice with one derived inventory snapshot.
	pub fn Join(
		Curated: &[crate::Ontology::Migration::CuratedEntry::Struct],
		Snapshot: &crate::Ontology::Migration::Inventory::Snapshot::Struct,
	) -> Result<(Struct, crate::Ontology::Migration::Registry::JoinReport::Struct), String> {
		Struct::Join(Curated, Snapshot)
	}

	/// Builds the registry by joining the current curated projection with a
	/// supplied derived inventory snapshot.
	pub fn From_Curated_And_Inventory(
		Snapshot: &crate::Ontology::Migration::Inventory::Snapshot::Struct,
	) -> Result<Struct, String> {
		Struct::From_Curated_And_Inventory(Snapshot)
	}
}

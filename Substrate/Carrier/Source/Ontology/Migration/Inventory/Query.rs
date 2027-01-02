//! # Carrier::Ontology::Migration::Inventory::Query: typed lookups over one derived snapshot
//!
//! ## Contract
//!
//! - Typed lookups over `Snapshot::Struct` so validators, gates and anchors
//!   read parsed facts instead of source text or regexes: file owners and crate
//!   files, Cargo crates/features/targets/test-targets, module declarations and
//!   out-of-line targets, declarations and items by kind/crate/path, imports
//!   and exporters/importers, exports, tests and test anchors.
//! - `Anchors` derives every `<Path>#<Symbol>` anchor from declarations, items
//!   and tests; `Resolve_Anchor` succeeds only for exactly one match and fails
//!   closed with a typed message for a missing or ambiguous anchor.
//! - Rows stay in the deterministic order written by Maintain (files/modules/
//!   declarations/tests/items/imports/exports/crates/features/targets are
//!   sorted before validation), so every lookup returns deterministic order.
//!
//! ## Limits
//!
//! - Read-only lookups only; derivation, publication and validation live in
//!   Maintain and the Inventory siblings.

impl super::Snapshot::Struct {
	/// The owning crate of one derived file row.
	pub fn Owner(&self, Path: &str) -> Option<&str> {
		self.File(Path).map(|Each| Each.Crate.as_str())
	}

	/// Every derived file row of one crate, in path order.
	pub fn Files_Of_Crate(&self, Crate: &str) -> Vec<&super::FileRow::Struct> {
		self.Files
			.iter()
			.filter(|Each| Each.Crate.as_str() == Crate)
			.collect()
	}

	/// Every derived file row equal to or under one path prefix.
	pub fn Files_Under(&self, Prefix: &str) -> Vec<&super::FileRow::Struct> {
		let Base = match Prefix.ends_with('/') {
			true => Prefix.to_string(),

			false => format!("{Prefix}/"),
		};

		self.Files
			.iter()
			.filter(|Each| Each.Path.as_str() == Prefix || Each.Path.starts_with(&Base))
			.collect()
	}

	/// One crate owner row by package name.
	pub fn Crate(&self, Name: &str) -> Option<&super::CrateRow::Struct> {
		self.Crates.iter().find(|Each| Each.Name.as_str() == Name)
	}

	/// Every feature row of one crate, in name order.
	pub fn Features_Of(&self, Crate: &str) -> Vec<&super::CargoFeatureRow::Struct> {
		self.Features
			.iter()
			.filter(|Each| Each.Crate.as_str() == Crate)
			.collect()
	}

	/// One feature row by crate and feature name.
	pub fn Feature(
		&self,
		Crate: &str,
		Name: &str,
	) -> Option<&super::CargoFeatureRow::Struct> {
		self.Features
			.iter()
			.find(|Each| Each.Crate.as_str() == Crate && Each.Name.as_str() == Name)
	}

	/// Names of the features one crate enables by default.
	pub fn Default_Features(&self, Crate: &str) -> Vec<&str> {
		self.Features_Of(Crate)
			.into_iter()
			.filter(|Each| Each.Default)
			.map(|Each| Each.Name.as_str())
			.collect()
	}

	/// Every Cargo target row of one crate.
	pub fn Targets_Of(&self, Crate: &str) -> Vec<&super::CargoTargetRow::Struct> {
		self.Targets
			.iter()
			.filter(|Each| Each.Crate.as_str() == Crate)
			.collect()
	}

	/// Cargo test targets of one crate.
	pub fn Test_Targets_Of(&self, Crate: &str) -> Vec<&super::CargoTargetRow::Struct> {
		self.Targets
			.iter()
			.filter(|Each| {
				Each.Crate.as_str() == Crate
					&& Each.Kind == super::CargoTargetKind::Enum::Test
			})
			.collect()
	}

	/// One Cargo target of one crate by kind and name.
	pub fn Target(
		&self,
		Crate: &str,
		Kind: super::CargoTargetKind::Enum,
		Name: &str,
	) -> Option<&super::CargoTargetRow::Struct> {
		self.Targets.iter().find(|Each| {
			Each.Crate.as_str() == Crate
				&& Each.Kind == Kind
				&& Each.Name.as_str() == Name
		})
	}

	/// Module declaration rows owned by one source file.
	pub fn Modules_At(&self, Path: &str) -> Vec<&super::ModuleRow::Struct> {
		self.Modules
			.iter()
			.filter(|Each| Each.Path.as_str() == Path)
			.collect()
	}

	/// Module declaration rows carrying one full module path.
	pub fn Modules_Of(&self, ModulePath: &str) -> Vec<&super::ModuleRow::Struct> {
		self.Modules
			.iter()
			.filter(|Each| Each.ModulePath.as_str() == ModulePath)
			.collect()
	}

	/// Out-of-line target file of module `Name` declared in `Path`.
	pub fn Module_Target(&self, Path: &str, Name: &str) -> Option<&str> {
		self.Modules
			.iter()
			.find(|Each| Each.Path.as_str() == Path && Each.Name.as_str() == Name)
			.and_then(|Each| Each.Target.as_deref())
	}

	/// Declarations of one closed declaration kind.
	pub fn Declarations_Of_Kind(
		&self,
		Kind: DeclarationKind::Enum,
	) -> Vec<&super::DeclarationRow::Struct> {
		self.Declarations
			.iter()
			.filter(|Each| Each.Declaration == Kind)
			.collect()
	}

	/// Declarations owned by one crate.
	pub fn Declarations_Of_Crate(
		&self,
		Crate: &str,
	) -> Vec<&super::DeclarationRow::Struct> {
		self.Declarations
			.iter()
			.filter(|Each| Each.Crate.as_str() == Crate)
			.collect()
	}

	/// Index of one derived declaration by current TypeID.
	pub fn Declaration_Index(&self, TypeID: &str) -> Option<usize> {
		self.Declarations
			.iter()
			.position(|Each| Each.TypeID.as_str() == TypeID)
	}

	/// Indices of declarations in `Path` whose name is one of `Names`.
	pub fn Declaration_Indices_At(&self, Path: &str, Names: &[&str]) -> Vec<usize> {
		self.Declarations
			.iter()
			.enumerate()
			.filter(|Pair| {
				let Each = Pair.1;

				Each.Path.as_str() == Path
					&& Names.iter().any(|Name| Each.Name.as_str() == *Name)
			})
			.map(|Pair| Pair.0)
			.collect()
	}

	/// Derived item rows owned by one source file.
	pub fn Items_At(&self, Path: &str) -> Vec<&super::ItemRow::Struct> {
		self.Items
			.iter()
			.filter(|Each| Each.Path.as_str() == Path)
			.collect()
	}

	/// One derived item row by TypeID.
	pub fn Item(&self, TypeID: &str) -> Option<&super::ItemRow::Struct> {
		self.Items.iter().find(|Each| Each.TypeID.as_str() == TypeID)
	}

	/// Derived item rows of one closed item kind.
	pub fn Items_Of_Kind(&self, Kind: super::ItemKind::Enum) -> Vec<&super::ItemRow::Struct> {
		self.Items
			.iter()
			.filter(|Each| Each.Item == Kind)
			.collect()
	}

	/// Derived import rows owned by one source file.
	pub fn Imports_At(&self, Path: &str) -> Vec<&super::ImportRow::Struct> {
		self.Imports
			.iter()
			.filter(|Each| Each.Path.as_str() == Path)
			.collect()
	}

	/// Import rows whose source path or module specifier equals `Source`.
	pub fn Importers_Of(&self, Source: &str) -> Vec<&super::ImportRow::Struct> {
		self.Imports
			.iter()
			.filter(|Each| Each.Source.as_str() == Source)
			.collect()
	}

	/// Import rows whose local binding name equals `Name`.
	pub fn Imports_Named(&self, Name: &str) -> Vec<&super::ImportRow::Struct> {
		self.Imports
			.iter()
			.filter(|Each| Each.Name.as_str() == Name)
			.collect()
	}

	/// Derived export rows owned by one source file.
	pub fn Exports_At(&self, Path: &str) -> Vec<&super::ExportRow::Struct> {
		self.Exports
			.iter()
			.filter(|Each| Each.Path.as_str() == Path)
			.collect()
	}

	/// Export rows carrying one exported name.
	pub fn Exports_Named(&self, Name: &str) -> Vec<&super::ExportRow::Struct> {
		self.Exports
			.iter()
			.filter(|Each| Each.Name.as_str() == Name)
			.collect()
	}

	/// Derived test rows owned by one source file.
	pub fn Tests_At(&self, Path: &str) -> Vec<&super::TestRow::Struct> {
		self.Tests
			.iter()
			.filter(|Each| Each.Path.as_str() == Path)
			.collect()
	}

	/// Test rows in `Path` carrying one test name.
	pub fn Find_Tests(&self, Path: &str, Name: &str) -> Vec<&super::TestRow::Struct> {
		self.Tests
			.iter()
			.filter(|Each| Each.Path.as_str() == Path && Each.Name.as_str() == Name)
			.collect()
	}

	/// Test rows equal to or under one path prefix.
	pub fn Tests_Under(&self, Prefix: &str) -> Vec<&super::TestRow::Struct> {
		let Base = match Prefix.ends_with('/') {
			true => Prefix.to_string(),

			false => format!("{Prefix}/"),
		};

		self.Tests
			.iter()
			.filter(|Each| Each.Path.as_str() == Prefix || Each.Path.starts_with(&Base))
			.collect()
	}

	/// Every derived anchor in declaration, item then test family order.
	pub fn Anchors(&self) -> Vec<super::Anchor::Struct> {
		let mut Out: Vec<super::Anchor::Struct> = Vec::new();

		for Each in &self.Declarations {
			Out.push(super::Anchor::Struct {
				Path: Each.Path.clone(),
				Symbol: Each.Name.clone(),
				Family: super::AnchorKind::Enum::Declaration,
				TypeID: Each.TypeID.clone(),
				Line: Each.Line,
				Digest: Each.Digest.clone(),
			});
		}

		for Each in &self.Items {
			Out.push(super::Anchor::Struct {
				Path: Each.Path.clone(),
				Symbol: Each.Name.clone(),
				Family: super::AnchorKind::Enum::Item,
				TypeID: Each.TypeID.clone(),
				Line: Each.Line,
				Digest: Each.Digest.clone(),
			});
		}

		for Each in &self.Tests {
			Out.push(super::Anchor::Struct {
				Path: Each.Path.clone(),
				Symbol: Each.Name.clone(),
				Family: super::AnchorKind::Enum::Test,
				TypeID: format!("{}#{}", Each.ModulePath, Each.Name),
				Line: Each.Line,
				Digest: Each.Digest.clone(),
			});
		}

		Out
	}

	/// Derived anchors owned by one source file.
	pub fn Anchors_At(&self, Path: &str) -> Vec<super::Anchor::Struct> {
		self.Anchors()
			.into_iter()
			.filter(|Each| Each.Path.as_str() == Path)
			.collect()
	}

	/// Resolve one `<Path>#<Symbol>` anchor to exactly one derived row.
	pub fn Resolve_Anchor(&self, Text: &str) -> Result<super::Anchor::Struct, String> {
		let Some((Path, Symbol)) = Text.split_once('#') else {
			return Err(format!(
				"anchor `{Text}` must be a `<Path>#<Symbol>` string"
			));
		};

		let Matches: Vec<super::Anchor::Struct> = self
			.Anchors()
			.into_iter()
			.filter(|Each| Each.Path.as_str() == Path && Each.Symbol.as_str() == Symbol)
			.collect();

		match Matches.len() {
			1 => Ok(Matches.into_iter().next().expect("one anchor")),

			0 => Err(format!(
				"anchor `{Text}` does not resolve to a derived declaration, item or test"
			)),

			Count => Err(format!(
				"anchor `{Text}` is ambiguous: {Count} derived rows declare it"
			)),
		}
	}
}

impl super::Snapshot::Struct {
    /// Every derived fact row of one closed family.
    pub fn Facts_Of(&self, Family: super::FactFamily::Enum) -> Vec<&super::FactRow::Struct> {
        self.Facts
            .iter()
            .filter(|Each| Each.Family == Family)
            .collect()
    }

    /// Every derived fact row owned by one entity.
    pub fn Facts_Owned_By(&self, Owner: &str) -> Vec<&super::FactRow::Struct> {
        self.Facts
            .iter()
            .filter(|Each| Each.Owner.as_str() == Owner)
            .collect()
    }

    /// One derived fact value by family, owner and attribute.
    pub fn Fact_Value(
        &self,
        Family: super::FactFamily::Enum,
        Owner: &str,
        Attribute: &str,
    ) -> Option<&str> {
        self.Facts
            .iter()
            .find(|Each| {
                Each.Family == Family
                    && Each.Owner.as_str() == Owner
                    && Each.Attribute.as_str() == Attribute
            })
            .map(|Each| Each.Value.as_str())
    }

    /// Every function and type signature view in deterministic family/owner order.
    pub fn Signatures(&self) -> Vec<super::Signature::Struct> {
        let mut Out: Vec<super::Signature::Struct> = Vec::new();

        for Family in [
            super::FactFamily::Enum::FunctionSignature,
            super::FactFamily::Enum::TypeSignature,
        ] {
            for Fact in self.Facts_Of(Family) {
                if Fact.Attribute.as_str() != "Signature" {
                    continue;
                }

                Out.push(super::Signature::Struct {
                    TypeID: Fact.Owner.clone(),
                    Signature: Fact.Value.clone(),
                    Family: Fact.Family,
                    Path: Fact.Path.clone(),
                    Crate: Fact.Crate.clone(),
                    Module: Fact.Module.clone(),
                    Origin: Fact.Origin,
                    Language: Fact.Language,
                    Line: Fact.Line,
                    Digest: Fact.Digest.clone(),
                });
            }
        }

        Out
    }

    /// One function or type signature view by owning TypeID.
    pub fn Signature(&self, TypeID: &str) -> Option<super::Signature::Struct> {
        self.Signatures()
            .into_iter()
            .find(|Each| Each.TypeID.as_str() == TypeID)
    }

    /// Every route view in route-id order.
    pub fn Routes(&self) -> Vec<super::Route::Struct> {
        let mut Owners: Vec<String> = Vec::new();

        for Fact in self.Facts_Of(super::FactFamily::Enum::Route) {
            if !Owners.contains(&Fact.Owner) {
                Owners.push(Fact.Owner.clone());
            }
        }

        Owners
            .into_iter()
            .filter_map(|Owner| self.Route_View(&Owner))
            .collect()
    }

    /// One route view by numbered route id (for example `R1`).
    pub fn Route(&self, ID: &str) -> Option<super::Route::Struct> {
        self.Route_View(&format!("Route/{ID}"))
    }

    /// Every IPC channel wire view.
    pub fn Channels(&self) -> Vec<super::Wire::Struct> {
        self.Wires_Of(super::FactFamily::Enum::IpcChannel)
    }

    /// Every IPC event wire view.
    pub fn Events(&self) -> Vec<super::Wire::Struct> {
        self.Wires_Of(super::FactFamily::Enum::IpcEvent)
    }

    /// Every IPC channel and event wire view (channels first).
    pub fn Wires(&self) -> Vec<super::Wire::Struct> {
        let mut Out = self.Channels();

        Out.extend(self.Events());

        Out
    }

    /// One IPC channel/event wire view by variant name.
    pub fn Wire(&self, Name: &str) -> Option<super::Wire::Struct> {
        self.Wires()
            .into_iter()
            .find(|Each| Each.Name.as_str() == Name)
    }

    /// Every derived-kind schema view in name order.
    pub fn Schemas(&self) -> Vec<super::Schema::Struct> {
        let mut Owners: Vec<String> = Vec::new();

        for Fact in self.Facts_Of(super::FactFamily::Enum::Schema) {
            if !Owners.contains(&Fact.Owner) {
                Owners.push(Fact.Owner.clone());
            }
        }

        Owners
            .into_iter()
            .filter_map(|Owner| self.Schema_View(&Owner))
            .collect()
    }

    /// One derived-kind schema view by kind name.
    pub fn Schema(&self, Name: &str) -> Option<super::Schema::Struct> {
        self.Schema_View(&format!("Schema/{Name}"))
    }

    /// Declared columns of one derived-kind schema in declaration order.
    pub fn Schema_Columns(&self, Name: &str) -> Vec<super::SchemaColumn::Struct> {
        self.Schema(Name).map(|Each| Each.Columns).unwrap_or_default()
    }

    /// Every generated artifact header/owner view in path order.
    pub fn Generated_Artifacts(&self) -> Vec<super::GeneratedArtifact::Struct> {
        let mut Owners: Vec<String> = Vec::new();

        for Fact in self.Facts_Of(super::FactFamily::Enum::GeneratedArtifact) {
            if !Owners.contains(&Fact.Owner) {
                Owners.push(Fact.Owner.clone());
            }
        }

        Owners
            .into_iter()
            .filter_map(|Owner| self.Artifact_View(&Owner))
            .collect()
    }

    /// One generated artifact header/owner view by file path.
    pub fn Artifact(&self, Path: &str) -> Option<super::GeneratedArtifact::Struct> {
        self.Artifact_View(&format!("Artifact/{Path}"))
    }

    /// Every cfg feature-gate view in fact order.
    pub fn Feature_Gates(&self) -> Vec<super::FeatureGate::Struct> {
        let mut Out: Vec<super::FeatureGate::Struct> = Vec::new();

        for Fact in self.Facts_Of(super::FactFamily::Enum::FeatureGate) {
            let Some(Feature) = Fact.Attribute.strip_prefix("GatedBy:") else {
                continue;
            };

            Out.push(super::FeatureGate::Struct {
                Owner: Fact.Owner.clone(),
                Feature: Feature.to_string(),
                Negated: Fact.Flag,
                Path: Fact.Path.clone(),
                Crate: Fact.Crate.clone(),
                Module: Fact.Module.clone(),
                Line: Fact.Line,
                Digest: Fact.Digest.clone(),
            });
        }

        Out
    }

    /// Feature-gate views for one crate feature name.
    pub fn Feature_Gates_Of(&self, Feature: &str) -> Vec<super::FeatureGate::Struct> {
        self.Feature_Gates()
            .into_iter()
            .filter(|Each| Each.Feature.as_str() == Feature)
            .collect()
    }

    /// Ownership views of every derived file.
    pub fn Ownership(&self) -> Vec<super::Ownership::Struct> {
        self.Files
            .iter()
            .map(|Each| super::Ownership::Struct {
                Path: Each.Path.clone(),
                Crate: Each.Crate.clone(),
                ModulePath: Each.ModulePath.clone(),
                Origin: Each.Origin,
                Language: Each.Language,
            })
            .collect()
    }

    /// Ownership view of one derived file.
    pub fn Ownership_Of(&self, Path: &str) -> Option<super::Ownership::Struct> {
        self.File(Path).map(|Each| super::Ownership::Struct {
            Path: Each.Path.clone(),
            Crate: Each.Crate.clone(),
            ModulePath: Each.ModulePath.clone(),
            Origin: Each.Origin,
            Language: Each.Language,
        })
    }

    /// Typed module-graph edges from module declarations, imports and exports.
    pub fn Module_Edges(&self) -> Vec<super::ModuleEdge::Struct> {
        let mut Out: Vec<super::ModuleEdge::Struct> = Vec::new();

        for Module in &self.Modules {
            Out.push(super::ModuleEdge::Struct {
                From: Module.ParentModule.clone(),
                To: Module.ModulePath.clone(),
                Kind: super::ModuleEdgeKind::Enum::Child,
                Path: Module.Path.clone(),
                Name: Module.Name.clone(),
                Line: Module.Line,
            });
        }

        for Import in &self.Imports {
            Out.push(super::ModuleEdge::Struct {
                From: Import.Module.clone(),
                To: Import.Source.clone(),
                Kind: super::ModuleEdgeKind::Enum::Import,
                Path: Import.Path.clone(),
                Name: Import.Name.clone(),
                Line: Import.Line,
            });
        }

        for Export in &self.Exports {
            Out.push(super::ModuleEdge::Struct {
                From: Export.Module.clone(),
                To: Export.Source.clone(),
                Kind: super::ModuleEdgeKind::Enum::Export,
                Path: Export.Path.clone(),
                Name: Export.Name.clone(),
                Line: Export.Line,
            });
        }

        Out
    }

    /// Child module edges of one parent module path.
    pub fn Module_Children(&self, ModulePath: &str) -> Vec<super::ModuleEdge::Struct> {
        self.Module_Edges()
            .into_iter()
            .filter(|Each| {
                Each.Kind == super::ModuleEdgeKind::Enum::Child
                    && Each.From.as_str() == ModulePath
            })
            .collect()
    }

    fn Route_View(&self, Owner: &str) -> Option<super::Route::Struct> {
        let Facts: Vec<&super::FactRow::Struct> = self
            .Facts
            .iter()
            .filter(|Each| {
                Each.Family == super::FactFamily::Enum::Route && Each.Owner.as_str() == Owner
            })
            .collect();

        let First = Facts.first()?;

        let Value = |Name: &str| -> String {
            Facts
                .iter()
                .find(|Each| Each.Attribute.as_str() == Name)
                .map(|Each| Each.Value.clone())
                .unwrap_or_default()
        };

        Some(super::Route::Struct {
            ID: Owner.strip_prefix("Route/").unwrap_or(Owner).to_string(),
            Shell: Value("Shell"),
            Workbench: Value("Workbench"),
            ExtensionHost: Value("ExtensionHost"),
            Transport: Value("Transport"),
            Policy: Value("Policy"),
            Status: Value("Status"),
            Title: Value("Title"),
            Path: First.Path.clone(),
            Line: First.Line,
            Digest: First.Digest.clone(),
        })
    }

    fn Wires_Of(&self, Family: super::FactFamily::Enum) -> Vec<super::Wire::Struct> {
        let mut Owners: Vec<String> = Vec::new();

        for Fact in self.Facts_Of(Family) {
            if !Owners.contains(&Fact.Owner) {
                Owners.push(Fact.Owner.clone());
            }
        }

        Owners
            .into_iter()
            .filter_map(|Owner| {
                let Facts: Vec<&super::FactRow::Struct> = self
                    .Facts
                    .iter()
                    .filter(|Each| {
                        Each.Family == Family && Each.Owner.as_str() == Owner.as_str()
                    })
                    .collect();

                let First = Facts.first()?;

                let Wire = Facts
                    .iter()
                    .find(|Each| Each.Attribute.as_str() == "Wire")
                    .map(|Each| Each.Value.clone())
                    .unwrap_or_default();

                let Name = Owner
                    .split_once('/')
                    .map(|(_, Tail)| Tail.to_string())
                    .unwrap_or_else(|| Owner.clone());

                Some(super::Wire::Struct {
                    Name,
                    Wire,
                    Family,
                    Path: First.Path.clone(),
                    Line: First.Line,
                    Digest: First.Digest.clone(),
                })
            })
            .collect()
    }

    fn Schema_View(&self, Owner: &str) -> Option<super::Schema::Struct> {
        let Facts: Vec<&super::FactRow::Struct> = self
            .Facts
            .iter()
            .filter(|Each| {
                Each.Family == super::FactFamily::Enum::Schema && Each.Owner.as_str() == Owner
            })
            .collect();

        let First = Facts.first()?;

        let Value = |Name: &str| -> String {
            Facts
                .iter()
                .find(|Each| Each.Attribute.as_str() == Name)
                .map(|Each| Each.Value.clone())
                .unwrap_or_default()
        };

        let Number = |Name: &str| -> u64 {
            Value(Name).parse::<u64>().unwrap_or(0)
        };

        let mut Columns: Vec<super::SchemaColumn::Struct> = Vec::new();

        for Fact in &Facts {
            let Some(Position) = Fact.Attribute.strip_prefix("Column.") else {
                continue;
            };

            let Some((Shape, Name)) = Fact.Value.split_once(':') else {
                continue;
            };

            Columns.push(super::SchemaColumn::Struct {
                Name: Name.to_string(),
                Shape: Shape.to_string(),
                Position: Position.parse::<u64>().unwrap_or(0),
            });
        }

        Columns.sort_by_key(|Each| Each.Position);

        Some(super::Schema::Struct {
            Variant: Value("Variant"),
            Name: Owner.strip_prefix("Schema/").unwrap_or(Owner).to_string(),
            Table: Value("Table"),
            Producer: Value("Producer"),
            Version: Number("Version"),
            Tag: Number("Tag"),
            Slots: Value("Slots"),
            Columns,
            Path: First.Path.clone(),
            Line: First.Line,
            Digest: First.Digest.clone(),
        })
    }

    fn Artifact_View(&self, Owner: &str) -> Option<super::GeneratedArtifact::Struct> {
        let Facts: Vec<&super::FactRow::Struct> = self
            .Facts
            .iter()
            .filter(|Each| {
                Each.Family == super::FactFamily::Enum::GeneratedArtifact
                    && Each.Owner.as_str() == Owner
            })
            .collect();

        let First = Facts.first()?;

        let Pick = |Name: &str| -> Option<String> {
            Facts
                .iter()
                .find(|Each| Each.Attribute.as_str() == Name)
                .map(|Each| Each.Value.clone())
        };

        Some(super::GeneratedArtifact::Struct {
            Path: Owner.strip_prefix("Artifact/").unwrap_or(Owner).to_string(),
            Owner: Pick("Owner"),
            Marker: Pick("Marker"),
            Source: Pick("Source"),
            Regenerate: Pick("Regenerate"),
            Crate: First.Crate.clone(),
            Language: First.Language,
            Origin: First.Origin,
            Line: First.Line,
            Digest: First.Digest.clone(),
        })
    }
}

impl super::Snapshot::Struct {
    /// Every tier-capability view in registry order (tier fact rows).
    pub fn Tiers(&self) -> Vec<super::Tier::Struct> {
        self.Owners_Of(super::FactFamily::Enum::Tier)
            .into_iter()
            .filter_map(|Owner| self.Tier_View(&Owner))
            .collect()
    }

    /// One tier-capability view by capability name.
    pub fn Tier(&self, Name: &str) -> Option<super::Tier::Struct> {
        self.Tier_View(&format!("Tier/{Name}"))
    }

    /// Every FeatureCore declared feature view.
    pub fn Declared_Features(&self) -> Vec<super::Feature::Struct> {
        self.Owners_Of(super::FactFamily::Enum::Feature)
            .into_iter()
            .filter_map(|Owner| self.Feature_View(&Owner))
            .collect()
    }

    /// One FeatureCore declared feature view by name.
    pub fn Declared_Feature(&self, Name: &str) -> Option<super::Feature::Struct> {
        self.Feature_View(&format!("Feature/{Name}"))
    }

    /// Every route preset/alias view in source order.
    pub fn Route_Presets(&self) -> Vec<super::RoutePreset::Struct> {
        self.Owners_Of(super::FactFamily::Enum::RoutePreset)
            .into_iter()
            .filter_map(|Owner| self.RoutePreset_View(&Owner))
            .collect()
    }

    /// One route preset/alias view by name.
    pub fn Route_Preset(&self, Name: &str) -> Option<super::RoutePreset::Struct> {
        self.RoutePreset_View(&format!("RoutePreset/{Name}"))
    }

    /// Every IPC route-policy tuple row view.
    pub fn Ipc_Routes(&self) -> Vec<super::IpcRoute::Struct> {
        self.Owners_Of(super::FactFamily::Enum::IpcRoute)
            .into_iter()
            .filter_map(|Owner| self.IpcRoute_View(&Owner))
            .collect()
    }

    /// IPC route-policy rows of one table.
    pub fn Ipc_Route_Table(&self, Table: &str) -> Vec<super::IpcRoute::Struct> {
        self.Ipc_Routes()
            .into_iter()
            .filter(|Each| Each.Table.as_str() == Table)
            .collect()
    }

    /// One IPC route-policy row by table and first field.
    pub fn Ipc_Route(&self, Table: &str, Key: &str) -> Option<super::IpcRoute::Struct> {
        self.Ipc_Route_Table(Table)
            .into_iter()
            .find(|Each| Each.Key.as_str() == Key)
    }

    /// Every Rest slot-preset macro view.
    pub fn Rest_Presets(&self) -> Vec<super::RestPreset::Struct> {
        self.Owners_Of(super::FactFamily::Enum::RestPreset)
            .into_iter()
            .filter_map(|Owner| self.RestPreset_View(&Owner))
            .collect()
    }

    /// One Rest slot-preset macro view by preset type name.
    pub fn Rest_Preset(&self, Name: &str) -> Option<super::RestPreset::Struct> {
        self.RestPreset_View(&format!("RestPreset/{Name}"))
    }

    /// Every Rest projection macro view.
    pub fn Rest_Projections(&self) -> Vec<super::RestProjection::Struct> {
        self.Owners_Of(super::FactFamily::Enum::RestProjection)
            .into_iter()
            .filter_map(|Owner| self.RestProjection_View(&Owner))
            .collect()
    }

    /// One Rest projection macro view by generated function name.
    pub fn Rest_Projection(&self, Name: &str) -> Option<super::RestProjection::Struct> {
        self.RestProjection_View(&format!("RestProjection/{Name}"))
    }

    /// Every Notice-kind macro view.
    pub fn Notice_Kinds(&self) -> Vec<super::NoticeKind::Struct> {
        self.Owners_Of(super::FactFamily::Enum::NoticeKind)
            .into_iter()
            .filter_map(|Owner| self.NoticeKind_View(&Owner))
            .collect()
    }

    /// One Notice-kind macro view by kind type name.
    pub fn Notice_Kind(&self, Name: &str) -> Option<super::NoticeKind::Struct> {
        self.NoticeKind_View(&format!("NoticeKind/{Name}"))
    }

    /// Every documentation heading anchor view.
    pub fn Doc_Anchors(&self) -> Vec<super::DocAnchor::Struct> {
        let mut Out: Vec<super::DocAnchor::Struct> = Vec::new();

        for Fact in self.Facts_Of(super::FactFamily::Enum::DocAnchor) {
            if !Fact.Attribute.starts_with("Heading.") {
                continue;
            }

            Out.push(super::DocAnchor::Struct {
                Path: Fact.Path.clone(),
                Text: Fact.Value.clone(),
                Line: Fact.Line,
                Digest: Fact.Digest.clone(),
            });
        }

        Out
    }

    /// Documentation heading anchor views owned by one source file.
    pub fn Doc_Headings(&self, Path: &str) -> Vec<super::DocAnchor::Struct> {
        self.Doc_Anchors()
            .into_iter()
            .filter(|Each| Each.Path.as_str() == Path)
            .collect()
    }

    /// Resolve one `<Path>#<Symbol>` anchor restricted to the test family.
    pub fn Test_Anchor(&self, Path: &str, Symbol: &str) -> Result<super::Anchor::Struct, String> {
        self.Family_Anchor(super::AnchorKind::Enum::Test, Path, Symbol)
    }

    /// Resolve one `<Path>#<Symbol>` anchor restricted to the declaration family.
    pub fn Declaration_Anchor(
        &self,
        Path: &str,
        Symbol: &str,
    ) -> Result<super::Anchor::Struct, String> {
        self.Family_Anchor(super::AnchorKind::Enum::Declaration, Path, Symbol)
    }

    /// Resolve one `<Path>#<Symbol>` anchor restricted to the item family.
    pub fn Item_Anchor(&self, Path: &str, Symbol: &str) -> Result<super::Anchor::Struct, String> {
        self.Family_Anchor(super::AnchorKind::Enum::Item, Path, Symbol)
    }

    fn Family_Anchor(
        &self,
        Family: super::AnchorKind::Enum,
        Path: &str,
        Symbol: &str,
    ) -> Result<super::Anchor::Struct, String> {
        let Matches: Vec<super::Anchor::Struct> = self
            .Anchors()
            .into_iter()
            .filter(|Each| {
                Each.Family == Family
                    && Each.Path.as_str() == Path
                    && Each.Symbol.as_str() == Symbol
            })
            .collect();

        match Matches.len() {
            1 => Ok(Matches.into_iter().next().expect("one anchor")),

            0 => Err(format!(
                "{} anchor `{Path}#{Symbol}` does not resolve to a derived row",
                Family.As_Str()
            )),

            Count => Err(format!(
                "{} anchor `{Path}#{Symbol}` is ambiguous: {Count} derived rows declare it",
                Family.As_Str()
            )),
        }
    }

    fn Owners_Of(&self, Family: super::FactFamily::Enum) -> Vec<String> {
        let mut Owners: Vec<String> = Vec::new();

        for Fact in self.Facts_Of(Family) {
            if !Owners.contains(&Fact.Owner) {
                Owners.push(Fact.Owner.clone());
            }
        }

        Owners
    }

    fn Family_Facts(
        &self,
        Family: super::FactFamily::Enum,
        Owner: &str,
    ) -> Vec<&super::FactRow::Struct> {
        self.Facts
            .iter()
            .filter(|Each| Each.Family == Family && Each.Owner.as_str() == Owner)
            .collect()
    }

    fn Attribute_Of(Facts: &[&super::FactRow::Struct], Name: &str) -> Option<String> {
        Facts
            .iter()
            .find(|Each| Each.Attribute.as_str() == Name)
            .map(|Each| Each.Value.clone())
    }

    fn Attribute_Or(Facts: &[&super::FactRow::Struct], Name: &str) -> String {
        Self::Attribute_Of(Facts, Name).unwrap_or_default()
    }

    fn List_Attribute(Facts: &[&super::FactRow::Struct], Name: &str) -> Vec<String> {
        Self::Attribute_Or(Facts, Name)
            .split(',')
            .filter(|Each| !Each.is_empty())
            .map(str::to_string)
            .collect()
    }

    fn Tier_View(&self, Owner: &str) -> Option<super::Tier::Struct> {
        let Facts = self.Family_Facts(super::FactFamily::Enum::Tier, Owner);

        let First = Facts.first()?;

        Some(super::Tier::Struct {
            Name: Owner.strip_prefix("Tier/").unwrap_or(Owner).to_string(),
            Domain: Self::Attribute_Or(&Facts, "Domain"),
            Default: Self::Attribute_Or(&Facts, "Default"),
            Values: Self::List_Attribute(&Facts, "Values"),
            Description: Self::Attribute_Or(&Facts, "Description"),
            Path: First.Path.clone(),
            Line: First.Line,
            Digest: First.Digest.clone(),
        })
    }

    fn Feature_View(&self, Owner: &str) -> Option<super::Feature::Struct> {
        let Facts = self.Family_Facts(super::FactFamily::Enum::Feature, Owner);

        let First = Facts.first()?;

        Some(super::Feature::Struct {
            Name: Owner.strip_prefix("Feature/").unwrap_or(Owner).to_string(),
            Owner: Self::Attribute_Or(&Facts, "Owner"),
            Domain: Self::Attribute_Or(&Facts, "Domain"),
            Strategy: Self::Attribute_Or(&Facts, "Strategy"),
            Policy: Self::Attribute_Or(&Facts, "Policy"),
            Description: Self::Attribute_Or(&Facts, "Description"),
            Requires: Self::List_Attribute(&Facts, "Requires"),
            Hooks: Self::List_Attribute(&Facts, "Hooks"),
            Workbenches: Self::List_Attribute(&Facts, "Workbenches"),
            Path: First.Path.clone(),
            Line: First.Line,
            Digest: First.Digest.clone(),
        })
    }

    fn RoutePreset_View(&self, Owner: &str) -> Option<super::RoutePreset::Struct> {
        let Facts = self.Family_Facts(super::FactFamily::Enum::RoutePreset, Owner);

        let First = Facts.first()?;

        Some(super::RoutePreset::Struct {
            Name: Owner.strip_prefix("RoutePreset/").unwrap_or(Owner).to_string(),
            Policy: Self::Attribute_Or(&Facts, "Policy"),
            Base: Self::Attribute_Or(&Facts, "Base"),
            Shell: Self::Attribute_Or(&Facts, "Shell"),
            Workbench: Self::Attribute_Or(&Facts, "Workbench"),
            ExtensionHost: Self::Attribute_Or(&Facts, "ExtensionHost"),
            Transport: Self::Attribute_Or(&Facts, "Transport"),
            Path: First.Path.clone(),
            Line: First.Line,
            Digest: First.Digest.clone(),
        })
    }

    fn IpcRoute_View(&self, Owner: &str) -> Option<super::IpcRoute::Struct> {
        let Facts = self.Family_Facts(super::FactFamily::Enum::IpcRoute, Owner);

        let First = Facts.first()?;

        let Tail = Owner.strip_prefix("IpcRoute/").unwrap_or(Owner);

        let Table = Tail
            .split_once('/')
            .map(|(Head, _)| Head.to_string())
            .unwrap_or_default();

        Some(super::IpcRoute::Struct {
            Table,
            Key: Self::Attribute_Or(&Facts, "Key"),
            Value: Self::Attribute_Or(&Facts, "Value"),
            Extra: Self::Attribute_Or(&Facts, "Extra"),
            Path: First.Path.clone(),
            Line: First.Line,
            Digest: First.Digest.clone(),
        })
    }

    fn RestPreset_View(&self, Owner: &str) -> Option<super::RestPreset::Struct> {
        let Facts = self.Family_Facts(super::FactFamily::Enum::RestPreset, Owner);

        let First = Facts.first()?;

        Some(super::RestPreset::Struct {
            Name: Owner.strip_prefix("RestPreset/").unwrap_or(Owner).to_string(),
            Capability: Self::Attribute_Or(&Facts, "Capability"),
            Tier: Self::Attribute_Or(&Facts, "Tier"),
            Generator: Self::Attribute_Or(&Facts, "Generator"),
            Guard: Self::Attribute_Of(&Facts, "Guard"),
            Path: First.Path.clone(),
            Line: First.Line,
            Digest: First.Digest.clone(),
        })
    }

    fn RestProjection_View(&self, Owner: &str) -> Option<super::RestProjection::Struct> {
        let Facts = self.Family_Facts(super::FactFamily::Enum::RestProjection, Owner);

        let First = Facts.first()?;

        Some(super::RestProjection::Struct {
            Name: Owner.strip_prefix("RestProjection/").unwrap_or(Owner).to_string(),
            Kind: Self::Attribute_Or(&Facts, "Kind"),
            Preset: Self::Attribute_Or(&Facts, "Preset"),
            Path: First.Path.clone(),
            Line: First.Line,
            Digest: First.Digest.clone(),
        })
    }

    fn NoticeKind_View(&self, Owner: &str) -> Option<super::NoticeKind::Struct> {
        let Facts = self.Family_Facts(super::FactFamily::Enum::NoticeKind, Owner);

        let First = Facts.first()?;

        Some(super::NoticeKind::Struct {
            Name: Owner.strip_prefix("NoticeKind/").unwrap_or(Owner).to_string(),
            Label: Self::Attribute_Or(&Facts, "Label"),
            Body: Self::Attribute_Or(&Facts, "Body"),
            Path: First.Path.clone(),
            Line: First.Line,
            Digest: First.Digest.clone(),
        })
    }
}

use crate::Ontology::Migration::Entry::DeclarationKind;

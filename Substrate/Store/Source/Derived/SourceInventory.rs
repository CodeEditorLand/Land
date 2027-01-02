//! # LibraryStore::Derived::SourceInventory: derived source-inventory rows in redb
//!
//! ## Contract
//!
//! - `Rows(Snapshot, Source_Digest)` projects one Carrier
//!   `Ontology::Migration::Inventory::Snapshot` into the single `SourceInventory`
//!   derived kind: one `File/<Path>` row per file, one `Module/<Path>#<Name>`
//!   row per module declaration, one `Declaration/<TypeID>` row per type
//!   declaration, one `Test/<Path>#<Name>` row per test declaration, one
//!   `Item/<TypeID>` row per item declaration, one
//!   `Import/<Path>#<Line>#<Name>@<Source>` row per import binding, one
//!   `Export/<Path>#<Line>#<Name>@<Source>` row per export, one `Crate/<Name>`
//!   row per crate owner, one `CrateFeature/<Crate>#<Name>` row per Cargo
//!   feature and one `CargoTarget/<Crate>#<Kind>#<Name>` row per Cargo target.
//!   Every value is a typed Text/Flag/Unsigned column declared in
//!   `Derived::Schema::All` (`RowKind` plus the row fields); no JSON blob is
//!   stored and the new families reuse the existing declared columns
//!   (`RowKind` is `Function`/`Const`/`Static`/`Import`/`Export`/`Crate`/
//!   `CrateFeature`/`Cargo<Kind>` for them).
//! - `Publish(Store_Path, Snapshot)` validates the inventory laws and replaces
//!   the `SourceInventory` kind through `Store::Derived::Publish::Fn` (declared
//!   columns, duplicate-key refusal, codec and sealed metadata).
//! - `Read(Store_Path)` verifies and decodes the published rows back into one
//!   `Inventory::Snapshot::Struct` and re-runs the Carrier inventory laws;
//!   `Files`/`Modules`/`Declarations`/`Tests`/`Items`/`Imports`/`Exports`/
//!   `Crates`/`Features`/`Targets` are the typed family accessors.
//! - `Check(Store_Path, Snapshot)` compares the freshly derived count and
//!   canonical row digest against the published redb rows/metadata and refuses
//!   missing, stale or tampered publication (a tampered metadata digest/count is
//!   refused by `Read`; an absent or different row set is refused by count and
//!   `Hosted::Digest::Rows`).
//!
//! ## Limits
//!
//! - Projection, transport and publication check only; the source scan lives in
//!   `Maintain.SourceInventory` and the row schema/laws live in Carrier.

/// Producer provenance stamped on every published SourceInventory row.
pub const Provenance: &str = "Maintain.SourceInventory";

/// Key of one derived file row.
pub fn File_Key(Path: &str) -> String { format!("File/{Path}") }

/// Key of one derived module declaration row.
pub fn Module_Key(Path: &str, Name: &str) -> String {
	format!("Module/{Path}#{Name}")
}

/// Key of one derived declaration row.
pub fn Declaration_Key(TypeID: &str) -> String {
	format!("Declaration/{TypeID}")
}

/// Key of one derived test declaration row.
pub fn Test_Key(Path: &str, Name: &str) -> String {
	format!("Test/{Path}#{Name}")
}

/// Key of one derived item declaration row.
pub fn Item_Key(TypeID: &str) -> String {
	format!("Item/{TypeID}")
}

/// Key of one derived import binding row.
pub fn Import_Key(Path: &str, Name: &str, Line: u64, Source: &str) -> String {
	format!("Import/{Path}#{Line}#{Name}@{Source}")
}

/// Key of one derived export row.
pub fn Export_Key(Path: &str, Name: &str, Line: u64, Source: &str) -> String {
	format!("Export/{Path}#{Line}#{Name}@{Source}")
}

/// Key of one derived crate owner row.
pub fn Crate_Key(Name: &str) -> String {
	format!("Crate/{Name}")
}

/// Key of one derived Cargo feature row.
pub fn Feature_Key(Crate: &str, Name: &str) -> String {
	format!("CrateFeature/{Crate}#{Name}")
}

/// Key of one derived Cargo target row.
pub fn Target_Key(Crate: &str, Kind: &str, Name: &str) -> String {
	format!("CargoTarget/{Crate}#{Kind}#{Name}")
}

/// Key of one derived typed fact row.
pub fn Fact_Key(Family: FactFamily::Enum, Owner: &str, Attribute: &str) -> String {
	format!("Fact/{}/{Owner}#{Attribute}", Family.As_Str())
}

/// Project one derived inventory snapshot into `SourceInventory` rows.
pub fn Rows(
	Snapshot: &Snapshot::Struct,

	Source_Digest: &str,
) -> Vec<Row::DerivedRowType> {
	let mut Out: Vec<Row::DerivedRowType> = Vec::new();

	for Each in &Snapshot.Files {
		Out.push(File_Row(Each, Source_Digest));
	}

	for Each in &Snapshot.Modules {
		Out.push(Module_Row(Each, Source_Digest));
	}

	for Each in &Snapshot.Declarations {
		Out.push(Declaration_Row(Each, Source_Digest));
	}

	for Each in &Snapshot.Tests {
		Out.push(Test_Row(Each, Source_Digest));
	}

	for Each in &Snapshot.Items {
		Out.push(Item_Row(Each, Source_Digest));
	}

	for Each in &Snapshot.Imports {
		Out.push(Import_Row(Each, Source_Digest));
	}

	for Each in &Snapshot.Exports {
		Out.push(Export_Row(Each, Source_Digest));
	}

	for Each in &Snapshot.Crates {
		Out.push(Crate_Row(Each, Source_Digest));
	}

	for Each in &Snapshot.Features {
		Out.push(Feature_Row(Each, Source_Digest));
	}

	for Each in &Snapshot.Targets {
		Out.push(Target_Row(Each, Source_Digest));
	}

	for Each in &Snapshot.Facts {
		Out.push(Fact_Row(Each, Source_Digest));
	}

	Out
}

/// Project one file row.
pub fn File_Row(
	Each: &FileRow::Struct,

	Source_Digest: &str,
) -> Row::DerivedRowType {
	Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::SourceInventory,

		Key: File_Key(&Each.Path),

		Values: vec![
			Text("RowKind", "File"),
			Text("Path", &Each.Path),
			Text("Crate", &Each.Crate),
			Text("ModulePath", &Each.ModulePath),
			Text("Language", Each.Language.As_Str()),
			Text("Origin", Each.Origin.As_Str()),
			Text("Digest", &Each.Digest),
			Unsigned("Bytes", Each.Bytes),
		],

		Provenance: Provenance.to_string(),

		Source_Digest: Source_Digest.to_string(),
	}
}

/// Project one module declaration row.
pub fn Module_Row(
	Each: &ModuleRow::Struct,

	Source_Digest: &str,
) -> Row::DerivedRowType {
	Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::SourceInventory,

		Key: Module_Key(&Each.Path, &Each.Name),

		Values: vec![
			Text("RowKind", "Module"),
			Text("Path", &Each.Path),
			Text("ParentModule", &Each.ParentModule),
			Text("Name", &Each.Name),
			Text("ModulePath", &Each.ModulePath),
			Flag("Inline", Each.Inline),
			Text("Target", Each.Target.as_deref().unwrap_or("")),
			Text("Origin", Each.Origin.As_Str()),
			Unsigned("Line", Each.Line),
		],

		Provenance: Provenance.to_string(),

		Source_Digest: Source_Digest.to_string(),
	}
}

/// Project one declaration row.
pub fn Declaration_Row(
	Each: &DeclarationRow::Struct,

	Source_Digest: &str,
) -> Row::DerivedRowType {
	Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::SourceInventory,

		Key: Declaration_Key(&Each.TypeID),

		Values: vec![
			Text("RowKind", "Declaration"),
			Text("TypeID", &Each.TypeID),
			Text("Name", &Each.Name),
			Text("Crate", &Each.Crate),
			Text("Module", &Each.Module),
			Text("Path", &Each.Path),
			Text("Declaration", Each.Declaration.As_Str()),
			Text("Origin", Each.Origin.As_Str()),
			Text("Language", Each.Language.As_Str()),
			Text("Digest", &Each.Digest),
			Unsigned("Line", Each.Line),
		],

		Provenance: Provenance.to_string(),

		Source_Digest: Source_Digest.to_string(),
	}
}

/// Project one test declaration row.
pub fn Test_Row(
	Each: &TestRow::Struct,

	Source_Digest: &str,
) -> Row::DerivedRowType {
	Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::SourceInventory,

		Key: Test_Key(&Each.Path, &Each.Name),

		Values: vec![
			Text("RowKind", "Test"),
			Text("Path", &Each.Path),
			Text("ModulePath", &Each.ModulePath),
			Text("Name", &Each.Name),
			Text("TestKind", Each.TestKind.As_Str()),
			Unsigned("Line", Each.Line),
			Text("Digest", &Each.Digest),
		],

		Provenance: Provenance.to_string(),

		Source_Digest: Source_Digest.to_string(),
	}
}

/// Project one item declaration row.
pub fn Item_Row(
	Each: &ItemRow::Struct,

	Source_Digest: &str,
) -> Row::DerivedRowType {
	Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::SourceInventory,

		Key: Item_Key(&Each.TypeID),

		Values: vec![
			Text("RowKind", Each.Item.As_Str()),
			Text("TypeID", &Each.TypeID),
			Text("Name", &Each.Name),
			Text("Crate", &Each.Crate),
			Text("Module", &Each.Module),
			Text("Path", &Each.Path),
			Text("Origin", Each.Origin.As_Str()),
			Text("Language", Each.Language.As_Str()),
			Text("Digest", &Each.Digest),
			Unsigned("Line", Each.Line),
		],

		Provenance: Provenance.to_string(),

		Source_Digest: Source_Digest.to_string(),
	}
}

/// Project one import binding row.
pub fn Import_Row(
	Each: &ImportRow::Struct,

	Source_Digest: &str,
) -> Row::DerivedRowType {
	Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::SourceInventory,

		Key: Import_Key(&Each.Path, &Each.Name, Each.Line, &Each.Source),

		Values: vec![
			Text("RowKind", "Import"),
			Text("Path", &Each.Path),
			Text("Crate", &Each.Crate),
			Text("Module", &Each.Module),
			Text("Language", Each.Language.As_Str()),
			Text("Origin", Each.Origin.As_Str()),
			Text("Name", &Each.Name),
			Text("Target", &Each.Source),
			Unsigned("Line", Each.Line),
			Text("Digest", &Each.Digest),
		],

		Provenance: Provenance.to_string(),

		Source_Digest: Source_Digest.to_string(),
	}
}

/// Project one export row.
pub fn Export_Row(
	Each: &ExportRow::Struct,

	Source_Digest: &str,
) -> Row::DerivedRowType {
	Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::SourceInventory,

		Key: Export_Key(&Each.Path, &Each.Name, Each.Line, &Each.Source),

		Values: vec![
			Text("RowKind", "Export"),
			Text("Path", &Each.Path),
			Text("Crate", &Each.Crate),
			Text("Module", &Each.Module),
			Text("Language", Each.Language.As_Str()),
			Text("Origin", Each.Origin.As_Str()),
			Text("Name", &Each.Name),
			Text("Target", &Each.Source),
			Unsigned("Line", Each.Line),
			Text("Digest", &Each.Digest),
		],

		Provenance: Provenance.to_string(),

		Source_Digest: Source_Digest.to_string(),
	}
}

/// Project one crate owner row.
pub fn Crate_Row(
	Each: &CrateRow::Struct,

	Source_Digest: &str,
) -> Row::DerivedRowType {
	Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::SourceInventory,

		Key: Crate_Key(&Each.Name),

		Values: vec![
			Text("RowKind", "Crate"),
			Text("Name", &Each.Name),
			Text("Path", &Each.Dir),
			Text("ModulePath", &Each.SourceRoot),
			Text("Target", Each.Lib.as_deref().unwrap_or("")),
		],

		Provenance: Provenance.to_string(),

		Source_Digest: Source_Digest.to_string(),
	}
}

/// Project one Cargo feature row.
pub fn Feature_Row(
	Each: &CargoFeatureRow::Struct,

	Source_Digest: &str,
) -> Row::DerivedRowType {
	Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::SourceInventory,

		Key: Feature_Key(&Each.Crate, &Each.Name),

		Values: vec![
			Text("RowKind", "CrateFeature"),
			Text("Crate", &Each.Crate),
			Text("Name", &Each.Name),
			Flag("Inline", Each.Default),
		],

		Provenance: Provenance.to_string(),

		Source_Digest: Source_Digest.to_string(),
	}
}

/// Project one Cargo target row.
pub fn Target_Row(
	Each: &CargoTargetRow::Struct,

	Source_Digest: &str,
) -> Row::DerivedRowType {
	Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::SourceInventory,

		Key: Target_Key(&Each.Crate, Each.Kind.As_Str(), &Each.Name),

		Values: vec![
			Text("RowKind", &format!("Cargo{}", Each.Kind.As_Str())),
			Text("Crate", &Each.Crate),
			Text("Name", &Each.Name),
			Text("Target", &Each.Path),
		],

		Provenance: Provenance.to_string(),

		Source_Digest: Source_Digest.to_string(),
	}
}

/// Project one typed fact row.
pub fn Fact_Row(
	Each: &FactRow::Struct,

	Source_Digest: &str,
) -> Row::DerivedRowType {
	Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::SourceInventory,

		Key: Fact_Key(Each.Family, &Each.Owner, &Each.Attribute),

		Values: vec![
			Text("RowKind", &format!("Fact{}", Each.Family.As_Str())),
			Text("TypeID", &Each.Owner),
			Text("Name", &Each.Attribute),
			Text("Target", &Each.Value),
			Text("Path", &Each.Path),
			Text("Crate", &Each.Crate),
			Text("Module", &Each.Module),
			Text("Origin", Each.Origin.As_Str()),
			Text("Language", Each.Language.As_Str()),
			Text("Digest", &Each.Digest),
			Unsigned("Line", Each.Line),
			Flag("Inline", Each.Flag),
		],

		Provenance: Provenance.to_string(),

		Source_Digest: Source_Digest.to_string(),
	}
}

/// Publish one derived inventory snapshot through `Store::Derived::Publish::Fn`.
pub fn Publish(
	Store_Path: &Path,

	Snapshot: &Snapshot::Struct,
) -> Result<usize, String> {
	Snapshot.Validate()?;

	let Rows = Rows(Snapshot, "");

	crate::Derived::Publish::Fn(Store_Path, &Rows)
}

/// Read and decode the published SourceInventory rows into one snapshot.
pub fn Read(Store_Path: &Path) -> Result<Snapshot::Struct, String> {
	let Stored = crate::Derived::Read::Fn(
		Store_Path,
		Kind::DerivedKindEnum::SourceInventory,
	)?;

	Snapshot_From_Rows(&Stored)
}

/// Decode already-read SourceInventory rows into one typed inventory snapshot.
pub fn Snapshot_From_Rows(
	Rows: &[Row::DerivedRowType],
) -> Result<Snapshot::Struct, String> {
	let mut Out = Snapshot::Struct::New();

	for Row in Rows {
		if Row.Kind != Kind::DerivedKindEnum::SourceInventory {
			return Err(format!(
				"source-inventory: derived row `{}` belongs to kind `{}`",
				Row.Key,
				Row.Kind.Name()
			));
		}

		match Row.Column_Text("RowKind").as_str() {
			"File" => {
				Out.Files.push(File_From_Row(Row)?);
			},

			"Module" => {
				Out.Modules.push(Module_From_Row(Row)?);
			},

			"Declaration" => {
				Out.Declarations.push(Declaration_From_Row(Row)?);
			},

			"Test" => {
				Out.Tests.push(Test_From_Row(Row)?);
			},

			"Function" => {
				Out.Items.push(Item_From_Row(Row, ItemKind::Enum::Function)?);
			},

			"Const" => {
				Out.Items.push(Item_From_Row(Row, ItemKind::Enum::Const)?);
			},

			"Static" => {
				Out.Items.push(Item_From_Row(Row, ItemKind::Enum::Static)?);
			},

			"Variable" => {
				Out.Items.push(Item_From_Row(Row, ItemKind::Enum::Variable)?);
			},

			"Import" => {
				Out.Imports.push(Import_From_Row(Row)?);
			},

			"Export" => {
				Out.Exports.push(Export_From_Row(Row)?);
			},

			"Crate" => {
				Out.Crates.push(Crate_From_Row(Row)?);
			},

			"CrateFeature" => {
				Out.Features.push(Feature_From_Row(Row)?);
			},

			"CargoLib" => {
				Out.Targets.push(Target_From_Row(Row, CargoTargetKind::Enum::Lib)?);
			},

			"CargoBin" => {
				Out.Targets.push(Target_From_Row(Row, CargoTargetKind::Enum::Bin)?);
			},

			"CargoTest" => {
				Out.Targets.push(Target_From_Row(Row, CargoTargetKind::Enum::Test)?);
			},

			"CargoBench" => {
				Out.Targets.push(Target_From_Row(Row, CargoTargetKind::Enum::Bench)?);
			},

			"CargoExample" => {
				Out.Targets.push(Target_From_Row(Row, CargoTargetKind::Enum::Example)?);
			},

			Other => {
				let Family = Other
					.strip_prefix("Fact")
					.and_then(FactFamily::Enum::From_Str);

				let Some(Family) = Family else {
					return Err(format!(
						"source-inventory: derived row `{}` has unknown RowKind `{Other}`",
						Row.Key
					));
				};

				Out.Facts.push(Fact_From_Row(Row, Family)?);
			},
		}
	}

	Out.Validate()?;

	Ok(Out)
}

/// Published file rows.
pub fn Files(Store_Path: &Path) -> Result<Vec<FileRow::Struct>, String> {
	Ok(Read(Store_Path)?.Files)
}

/// Published module rows.
pub fn Modules(Store_Path: &Path) -> Result<Vec<ModuleRow::Struct>, String> {
	Ok(Read(Store_Path)?.Modules)
}

/// Published declaration rows.
pub fn Declarations(
	Store_Path: &Path,
) -> Result<Vec<DeclarationRow::Struct>, String> {
	Ok(Read(Store_Path)?.Declarations)
}

/// Published test rows.
pub fn Tests(Store_Path: &Path) -> Result<Vec<TestRow::Struct>, String> {
	Ok(Read(Store_Path)?.Tests)
}

/// Published item rows.
pub fn Items(Store_Path: &Path) -> Result<Vec<ItemRow::Struct>, String> {
	Ok(Read(Store_Path)?.Items)
}

/// Published import rows.
pub fn Imports(Store_Path: &Path) -> Result<Vec<ImportRow::Struct>, String> {
	Ok(Read(Store_Path)?.Imports)
}

/// Published export rows.
pub fn Exports(Store_Path: &Path) -> Result<Vec<ExportRow::Struct>, String> {
	Ok(Read(Store_Path)?.Exports)
}

/// Published crate owner rows.
pub fn Crates(Store_Path: &Path) -> Result<Vec<CrateRow::Struct>, String> {
	Ok(Read(Store_Path)?.Crates)
}

/// Published Cargo feature rows.
pub fn Features(Store_Path: &Path) -> Result<Vec<CargoFeatureRow::Struct>, String> {
	Ok(Read(Store_Path)?.Features)
}

/// Published Cargo target rows.
pub fn Targets(Store_Path: &Path) -> Result<Vec<CargoTargetRow::Struct>, String> {
	Ok(Read(Store_Path)?.Targets)
}

/// Published typed fact rows.
pub fn Facts(Store_Path: &Path) -> Result<Vec<FactRow::Struct>, String> {
	Ok(Read(Store_Path)?.Facts)
}

/// Canonical `Hosted::Digest::Rows` digest of SourceInventory rows.
pub fn Rows_Digest(Rows: &[Row::DerivedRowType]) -> Result<String, String> {
	let mut Encoded: Vec<(String, Vec<u8>)> = Vec::with_capacity(Rows.len());

	for Row in Rows {
		Encoded.push((
			Row.Key.clone(),
			crate::Derived::Codec::Encode(Row)?,
		));
	}

	Ok(Hosted::Digest::Rows::Fn(&Encoded))
}

/// Compare one freshly derived snapshot count/digest and rows against the
/// published redb rows/metadata; fail closed on missing, stale or tampered
/// publication.
pub fn Check(
	Store_Path: &Path,

	Snapshot: &Snapshot::Struct,
) -> Result<(), String> {
	Snapshot.Validate()?;

	let Fresh = Rows(Snapshot, "");

	let Fresh_Digest = Rows_Digest(&Fresh)?;

	let Published = crate::Derived::Read::Fn(
		Store_Path,
		Kind::DerivedKindEnum::SourceInventory,
	)
	.map_err(|Why| format!("source-inventory: published rows are invalid: {Why}"))?;

	let Published_Digest = Rows_Digest(&Published)?;

	if Published.len() != Fresh.len() || Published_Digest != Fresh_Digest {
		return Err(format!(
			"source-inventory: published {} row(s) digest {Published_Digest} differ from freshly derived {} row(s) digest {Fresh_Digest}; run `Maintain SourceInventory`",
			Published.len(),
			Fresh.len()
		));
	}

	Ok(())
}

fn File_From_Row(Row: &Row::DerivedRowType) -> Result<FileRow::Struct, String> {
	Ok(FileRow::Struct {
		Path: Row.Column_Text("Path"),
		Crate: Row.Column_Text("Crate"),
		ModulePath: Row.Column_Text("ModulePath"),
		Language: Language_Of(Row)?,
		Origin: Origin_Of(Row)?,
		Digest: Row.Column_Text("Digest"),
		Bytes: Row.Column_Unsigned("Bytes") as u64,
	})
}

fn Module_From_Row(Row: &Row::DerivedRowType) -> Result<ModuleRow::Struct, String> {
	let Target = Row.Column_Text("Target");

	Ok(ModuleRow::Struct {
		Path: Row.Column_Text("Path"),
		ParentModule: Row.Column_Text("ParentModule"),
		Name: Row.Column_Text("Name"),
		ModulePath: Row.Column_Text("ModulePath"),
		Inline: Row.Column_Flag("Inline").unwrap_or(false),
		Target: match Target.is_empty() {
			true => None,
			false => Some(Target),
		},
		Origin: Origin_Of(Row)?,
		Line: Row.Column_Unsigned("Line") as u64,
	})
}

fn Declaration_From_Row(
	Row: &Row::DerivedRowType,
) -> Result<DeclarationRow::Struct, String> {
	let Declaration_Text = Row.Column_Text("Declaration");

	let Declaration = DeclarationKind::Enum::From_Str(&Declaration_Text)
		.ok_or_else(|| {
			format!(
				"source-inventory: row `{}` has unknown Declaration `{Declaration_Text}`",
				Row.Key
			)
		})?;

	Ok(DeclarationRow::Struct {
		TypeID: Row.Column_Text("TypeID"),
		Name: Row.Column_Text("Name"),
		Crate: Row.Column_Text("Crate"),
		Module: Row.Column_Text("Module"),
		Path: Row.Column_Text("Path"),
		Declaration,
		Origin: Origin_Of(Row)?,
		Language: Language_Of(Row)?,
		Digest: Row.Column_Text("Digest"),
		Line: Row.Column_Unsigned("Line") as u64,
	})
}

fn Test_From_Row(Row: &Row::DerivedRowType) -> Result<TestRow::Struct, String> {
	let TestKind_Text = Row.Column_Text("TestKind");

	let TestKind = TestKind::Enum::From_Str(&TestKind_Text).ok_or_else(|| {
		format!(
			"source-inventory: row `{}` has unknown TestKind `{TestKind_Text}`",
			Row.Key
		)
	})?;

	Ok(TestRow::Struct {
		Path: Row.Column_Text("Path"),
		ModulePath: Row.Column_Text("ModulePath"),
		Name: Row.Column_Text("Name"),
		TestKind,
		Line: Row.Column_Unsigned("Line") as u64,
		Digest: Row.Column_Text("Digest"),
	})
}

fn Item_From_Row(
	Row: &Row::DerivedRowType,

	Item: ItemKind::Enum,
) -> Result<ItemRow::Struct, String> {
	Ok(ItemRow::Struct {
		TypeID: Row.Column_Text("TypeID"),
		Name: Row.Column_Text("Name"),
		Crate: Row.Column_Text("Crate"),
		Module: Row.Column_Text("Module"),
		Path: Row.Column_Text("Path"),
		Item,
		Origin: Origin_Of(Row)?,
		Language: Language_Of(Row)?,
		Digest: Row.Column_Text("Digest"),
		Line: Row.Column_Unsigned("Line") as u64,
	})
}

fn Import_From_Row(Row: &Row::DerivedRowType) -> Result<ImportRow::Struct, String> {
	Ok(ImportRow::Struct {
		Path: Row.Column_Text("Path"),
		Crate: Row.Column_Text("Crate"),
		Module: Row.Column_Text("Module"),
		Language: Language_Of(Row)?,
		Origin: Origin_Of(Row)?,
		Name: Row.Column_Text("Name"),
		Source: Row.Column_Text("Target"),
		Line: Row.Column_Unsigned("Line") as u64,
		Digest: Row.Column_Text("Digest"),
	})
}

fn Export_From_Row(Row: &Row::DerivedRowType) -> Result<ExportRow::Struct, String> {
	Ok(ExportRow::Struct {
		Path: Row.Column_Text("Path"),
		Crate: Row.Column_Text("Crate"),
		Module: Row.Column_Text("Module"),
		Language: Language_Of(Row)?,
		Origin: Origin_Of(Row)?,
		Name: Row.Column_Text("Name"),
		Source: Row.Column_Text("Target"),
		Line: Row.Column_Unsigned("Line") as u64,
		Digest: Row.Column_Text("Digest"),
	})
}

fn Crate_From_Row(Row: &Row::DerivedRowType) -> Result<CrateRow::Struct, String> {
	let Lib = Row.Column_Text("Target");

	Ok(CrateRow::Struct {
		Name: Row.Column_Text("Name"),
		Dir: Row.Column_Text("Path"),
		SourceRoot: Row.Column_Text("ModulePath"),
		Lib: match Lib.is_empty() {
			true => None,
			false => Some(Lib),
		},
	})
}

fn Feature_From_Row(
	Row: &Row::DerivedRowType,
) -> Result<CargoFeatureRow::Struct, String> {
	Ok(CargoFeatureRow::Struct {
		Crate: Row.Column_Text("Crate"),
		Name: Row.Column_Text("Name"),
		Default: Row.Column_Flag("Inline").unwrap_or(false),
	})
}

fn Target_From_Row(
	Row: &Row::DerivedRowType,

	Kind: CargoTargetKind::Enum,
) -> Result<CargoTargetRow::Struct, String> {
	Ok(CargoTargetRow::Struct {
		Crate: Row.Column_Text("Crate"),
		Name: Row.Column_Text("Name"),
		Kind,
		Path: Row.Column_Text("Target"),
	})
}

fn Fact_From_Row(
	Row: &Row::DerivedRowType,

	Family: FactFamily::Enum,
) -> Result<FactRow::Struct, String> {
	Ok(FactRow::Struct {
		Family,
		Owner: Row.Column_Text("TypeID"),
		Attribute: Row.Column_Text("Name"),
		Value: Row.Column_Text("Target"),
		Path: Row.Column_Text("Path"),
		Crate: Row.Column_Text("Crate"),
		Module: Row.Column_Text("Module"),
		Origin: Origin_Of(Row)?,
		Language: Language_Of(Row)?,
		Line: Row.Column_Unsigned("Line") as u64,
		Digest: Row.Column_Text("Digest"),
		Flag: Row.Column_Flag("Inline").unwrap_or(false),
	})
}

fn Language_Of(Row: &Row::DerivedRowType) -> Result<Language::Enum, String> {
	let Text_Value = Row.Column_Text("Language");

	Language::Enum::From_Str(&Text_Value).ok_or_else(|| {
		format!(
			"source-inventory: row `{}` has unknown Language `{Text_Value}`",
			Row.Key
		)
	})
}

fn Origin_Of(
	Row: &Row::DerivedRowType,
) -> Result<DeclarationOrigin::Enum, String> {
	let Text_Value = Row.Column_Text("Origin");

	DeclarationOrigin::Enum::From_Str(&Text_Value).ok_or_else(|| {
		format!(
			"source-inventory: row `{}` has unknown Origin `{Text_Value}`",
			Row.Key
		)
	})
}

fn Text(Name: &str, Content: &str) -> Column::DerivedColumn {
	Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Value::DerivedValueEnum::Text(Content.to_string()),
	}
}

fn Flag(Name: &str, On: bool) -> Column::DerivedColumn {
	Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Value::DerivedValueEnum::Flag(On),
	}
}

fn Unsigned(Name: &str, Number: u64) -> Column::DerivedColumn {
	Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Value::DerivedValueEnum::Unsigned(Number),
	}
}

use std::path::Path;

use Carrier::Ontology::Migration::Entry::{DeclarationKind, DeclarationOrigin};
use Carrier::Ontology::Migration::Inventory::{
	CargoFeatureRow,
	CargoTargetKind,
	CargoTargetRow,
	CrateRow,
	DeclarationRow,
	ExportRow,
	FactFamily,
	FactRow,
	FileRow,
	ImportRow,
	ItemKind,
	ItemRow,
	Language,
	ModuleRow,
	Snapshot,
	TestKind,
	TestRow,
};

use super::{Column, Kind, Row, Value};

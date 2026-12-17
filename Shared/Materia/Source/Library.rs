//! # Materia: the pure material layer (M0)
//!
//! ## What this is
//!
//! The first Materia level: pure, domain-neutral materials with no I/O,
//! no product names. This crate provides `Seal`, `Coordinate`,
//! `Delta`, `Predicate` and the 12 Divisions x 4 Operations catalogue.
//!
//! ## Why it exists
//!
//! Materia describes what exists (Materials, Providers, Alloys, Assemblies);
//! the Backplane describes how it connects. Keeping M0 free of product names
//! lets every later assembly reuse the same pure materials without importing
//! a product crate.
//!
//! ## What it refuses
//!
//! - Any dependency on a product crate or element.
//! - Any I/O, clock, random source or environment read in M0.
//! - A non-deterministic digest: `Seal::Digest_Of` hashes canonical text only.

/// Deterministic sealing, digests and canonical text.
pub mod Seal {

	use sha2::Digest as _;

	/// A stable lowercase hex digest.
	pub type Digest = String;

	/// SHA-256 of UTF-8 text as lowercase hex.
	pub fn Digest_Of(Text:&str) -> Digest {
		let Bytes = sha2::Sha256::digest(Text.as_bytes());

		let mut Out = String::with_capacity(Bytes.len() * 2);

		for Byte in Bytes {
			Out.push_str(&format!("{Byte:02x}"));
		}

		Out
	}

	/// Fold text into one canonical line: tabs, newlines and carriage returns
	/// become spaces.
	pub fn Canonical(Value:&str) -> String { ::Report::Clean(Value) }

	/// Whether a digest matches the SHA-256 of the given text.
	pub fn Verify(Text:&str, Digest:&str) -> bool { Digest_Of(Text) == Digest }
}

/// Structural, parametric and operational coordinates.
pub mod Coordinate {

	/// One address in Materia's three-address model.
	#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
	pub struct Coordinate {
		/// Path segments from the root to the addressed material.
		pub Segments:Vec<String>,
	}

	impl Coordinate {
		/// Whether two coordinates share the same path.
		pub fn Equals(&self, Other:&Coordinate) -> bool {
			self.Segments == Other.Segments
		}

		/// Number of path segments.
		pub fn Len(&self) -> usize { self.Segments.len() }

		/// Whether the coordinate is the root.
		pub fn Is_Root(&self) -> bool { self.Segments.is_empty() }

		/// The coordinate's stable digest over its text form.
		pub fn Digest(&self) -> crate::Seal::Digest {
			crate::Seal::Digest_Of(&self.Text())
		}

		/// Build a coordinate from segments.
		pub fn New(Segments:Vec<String>) -> Self { Self { Segments } }

		/// Parse a slash-separated coordinate.
		pub fn Parse(Text:&str) -> Self {
			Self {
				Segments:Text
					.split('/')
					.filter(|Each| !Each.is_empty())
					.map(ToString::to_string)
					.collect(),
			}
		}

		/// Render the coordinate as slash-separated text.
		pub fn Text(&self) -> String { self.Segments.join("/") }

		/// Number of segments.
		pub fn Depth(&self) -> usize { self.Segments.len() }

		/// Whether the coordinate addresses nothing.
		pub fn Is_Empty(&self) -> bool { self.Segments.is_empty() }

		/// A child coordinate with one segment appended.
		pub fn Join(&self, Segment:&str) -> Self {
			let mut Segments = self.Segments.clone();

			Segments.push(Segment.to_string());

			Self { Segments }
		}

		/// The parent coordinate, or `None` for the root.
		pub fn Parent(&self) -> Option<Self> {
			if self.Segments.len() <= 1 {
				return None;
			}

			Some(Self {
				Segments:self.Segments[..self.Segments.len() - 1].to_vec(),
			})
		}

		/// Whether this coordinate begins with every segment of a prefix.
		pub fn Starts_With(&self, Prefix:&Coordinate) -> bool {
			self.Segments.len() >= Prefix.Segments.len()
				&& Prefix
					.Segments
					.iter()
					.zip(self.Segments.iter())
					.all(|(Left, Right)| Left == Right)
		}

		/// Check that no segment is empty or contains a slash or line break.
		pub fn Validate(&self) -> Result<(), String> {
			for Segment in &self.Segments {
				if Segment.is_empty() {
					return Err(String::from(
						"materia coordinate has an empty segment",
					));
				}

				if Segment.contains('/') {
					return Err(format!(
						"materia coordinate segment `{Segment}` contains a \
						 slash"
					));
				}

				if !::Report::Single_Line(Segment) {
					return Err(format!(
						"materia coordinate segment `{Segment}` contains a \
						 line break or tab"
					));
				}
			}

			Ok(())
		}
	}
}

/// One reversible change between two values.
pub mod Delta {

	/// A pure change record.
	#[derive(Debug, Clone, PartialEq, Eq)]
	pub enum Delta<T> {
		/// The value did not change.
		Unchanged,

		/// The value was replaced.
		Replaced {
			/// The value before the change.
			Before:T,

			/// The value after the change.
			After:T,
		},

		/// A value was added.
		Added(T),

		/// A value was removed.
		Removed(T),
	}

	impl<T> Delta<T> {
		/// Whether this delta changes anything.
		pub fn Changed(&self) -> bool { !matches!(self, Delta::Unchanged) }

		/// Whether this delta leaves the value unchanged.
		pub fn Is_Unchanged(&self) -> bool { !self.Changed() }

		/// Build a delta from two comparable values.
		pub fn Between(Before:T, After:T) -> Self
		where
			T: PartialEq, {
			if Before == After {
				Delta::Unchanged
			} else {
				Delta::Replaced { Before, After }
			}
		}

		/// The inverse delta, with before and after swapped.
		pub fn Reverse(self) -> Self {
			match self {
				Delta::Unchanged => Delta::Unchanged,

				Delta::Replaced { Before, After } => {
					Delta::Replaced { Before:After, After:Before }
				},

				Delta::Added(Value) => Delta::Removed(Value),

				Delta::Removed(Value) => Delta::Added(Value),
			}
		}
	}
}

/// Pure predicates over string values.
pub mod Predicate {

	/// A predicate over one value.
	pub trait Predicate {
		/// Whether the value matches.
		fn Matches(&self, Value:&str) -> bool;
	}

	/// Exact equality.
	pub struct Equals(pub String);

	impl Predicate for Equals {
		fn Matches(&self, Value:&str) -> bool { Value == self.0 }
	}

	/// Substring containment.
	pub struct Contains(pub String);

	impl Predicate for Contains {
		fn Matches(&self, Value:&str) -> bool { Value.contains(&self.0) }
	}

	/// Prefix match.
	pub struct Prefix(pub String);

	impl Predicate for Prefix {
		fn Matches(&self, Value:&str) -> bool { Value.starts_with(&self.0) }
	}

	/// Suffix match.
	pub struct Suffix(pub String);

	impl Predicate for Suffix {
		fn Matches(&self, Value:&str) -> bool { Value.ends_with(&self.0) }
	}

	/// Every predicate must match.
	pub struct All(pub Vec<Box<dyn Predicate>>);

	impl Predicate for All {
		fn Matches(&self, Value:&str) -> bool {
			self.0.iter().all(|Each| Each.Matches(Value))
		}
	}

	/// At least one predicate must match.
	pub struct Any(pub Vec<Box<dyn Predicate>>);

	impl Predicate for Any {
		fn Matches(&self, Value:&str) -> bool {
			self.0.iter().any(|Each| Each.Matches(Value))
		}
	}

	/// Negate a predicate.
	pub struct Not(pub Box<dyn Predicate>);

	impl Predicate for Not {
		fn Matches(&self, Value:&str) -> bool { !self.0.Matches(Value) }
	}
}

/// The 12 Divisions and their 4 Operations each (48 total).
pub mod Catalogue {

	/// One Materia Division.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
	pub enum Division {
		Survey,

		Notation,

		Archive,

		Reason,

		Formation,

		Fabrication,

		Motion,

		Continuity,

		Exchange,

		Custody,

		Interaction,

		Evidence,
	}

	impl Division {
		/// Every Division in numbered order.
		pub fn All() -> [Division; 12] {
			[
				Division::Survey,
				Division::Notation,
				Division::Archive,
				Division::Reason,
				Division::Formation,
				Division::Fabrication,
				Division::Motion,
				Division::Continuity,
				Division::Exchange,
				Division::Custody,
				Division::Interaction,
				Division::Evidence,
			]
		}

		/// The two-digit division number.
		pub fn Number(self) -> &'static str {
			match self {
				Division::Survey => "01",

				Division::Notation => "02",

				Division::Archive => "03",

				Division::Reason => "04",

				Division::Formation => "05",

				Division::Fabrication => "06",

				Division::Motion => "07",

				Division::Continuity => "08",

				Division::Exchange => "09",

				Division::Custody => "10",

				Division::Interaction => "11",

				Division::Evidence => "12",
			}
		}

		/// The division's name.
		pub fn Name(self) -> &'static str {
			match self {
				Division::Survey => "Survey",

				Division::Notation => "Notation",

				Division::Archive => "Archive",

				Division::Reason => "Reason",

				Division::Formation => "Formation",

				Division::Fabrication => "Fabrication",

				Division::Motion => "Motion",

				Division::Continuity => "Continuity",

				Division::Exchange => "Exchange",

				Division::Custody => "Custody",

				Division::Interaction => "Interaction",

				Division::Evidence => "Evidence",
			}
		}

		/// The four Operations of this Division.
		pub fn Operations(self) -> [&'static str; 4] {
			match self {
				Division::Survey => ["Locate", "Inventory", "Watch", "Acquire"],

				Division::Notation => ["Encode", "Seal", "Resolve", "Convert"],

				Division::Archive => ["Store", "Index", "Project", "Recover"],

				Division::Reason => ["Parse", "Extract", "Query", "Infer"],

				Division::Formation => {
					["Bind", "Constrain", "Resolve", "Specialise"]
				},

				Division::Fabrication => ["Lower", "Emit", "Patch", "Compile"],

				Division::Motion => ["Enqueue", "Schedule", "Invoke", "Cancel"],

				Division::Continuity => {
					["Transition", "Replicate", "Merge", "Reconcile"]
				},

				Division::Exchange => ["Route", "Stream", "Batch", "Deliver"],

				Division::Custody => ["Grant", "Acquire", "Isolate", "Release"],

				Division::Interaction => ["Edit", "Render", "Input", "Present"],

				Division::Evidence => {
					["Measure", "Verify", "Explain", "Publish"]
				},
			}
		}

		/// Every Operation in this Division as `Division/Operation`.
		pub fn Addresses(self) -> [String; 4] {
			let Operations = self.Operations();

			[
				format!("{}/{}", self.Name(), Operations[0]),
				format!("{}/{}", self.Name(), Operations[1]),
				format!("{}/{}", self.Name(), Operations[2]),
				format!("{}/{}", self.Name(), Operations[3]),
			]
		}

		/// Whether the Division owns the given Operation.
		pub fn Has_Operation(self, Operation:&str) -> bool {
			self.Operations().into_iter().any(|Each| Each == Operation)
		}

		/// The Division with the given name.
		pub fn Find(Name:&str) -> Option<Division> {
			Division::All().into_iter().find(|Each| Each.Name() == Name)
		}

		/// The Division with the given two-digit number.
		pub fn From_Number(Number:&str) -> Option<Division> {
			Division::All().into_iter().find(|Each| Each.Number() == Number)
		}
	}

	/// All 48 operation addresses in Division order.
	pub fn All_Addresses() -> Vec<String> {
		let mut Out = Vec::with_capacity(48);

		for Division in Division::All() {
			Out.extend(Division.Addresses());
		}

		Out
	}

	/// Whether a `Division/Operation` address exists.
	pub fn Has(Address:&str) -> bool { Resolve(Address).is_some() }

	/// Number of declared addresses.
	pub fn Count() -> usize { All_Addresses().len() }

	/// Resolve a `Division/Operation` address to its Division and Operation.
	pub fn Resolve(Address:&str) -> Option<(Division, &'static str)> {
		let (Division_Name, Operation) = Address.split_once('/')?;

		let Division = Division::Find(Division_Name)?;

		Division
			.Operations()
			.into_iter()
			.find(|Each| *Each == Operation)
			.map(|Each| (Division, Each))
	}

	/// Build the address for a Division and one of its Operations.
	pub fn Address(Division:Division, Operation:&str) -> Option<String> {
		if !Division.Has_Operation(Operation) {
			return None;
		}

		Some(format!("{}/{Operation}", Division.Name()))
	}

	/// Check the catalogue shape: twelve Divisions, four Operations each and
	/// forty-eight unique addresses.
	pub fn Validate() -> Result<(), String> {
		let Divisions = Division::All();

		if Divisions.len() != 12 {
			return Err(format!(
				"Materia catalogue has {} Divisions, expected 12",
				Divisions.len()
			));
		}

		let mut Seen = std::collections::BTreeSet::new();

		for Division in Divisions {
			let Addresses = Division.Addresses();

			if Addresses.len() != 4 {
				return Err(format!(
					"Division `{}` has {} Operations, expected 4",
					Division.Name(),
					Addresses.len()
				));
			}

			for Address in Addresses {
				if !Seen.insert(Address.clone()) {
					return Err(format!(
						"Materia address `{Address}` is declared twice"
					));
				}
			}
		}

		Ok(())
	}
}

/// The five Materia levels, outer to inner.
pub mod Level {

	/// One level in Products -> Application -> Orchestration -> Assemblies ->
	/// Materia.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
	pub enum Level {
		/// The shipped application or product.
		Products,

		/// An application workspace and its elements.
		Application,

		/// The orchestration composition layer.
		Orchestration,

		/// A named group of Materia materials.
		Assemblies,

		/// The pure material layer.
		Materia,
	}

	impl Level {
		/// Distance from the pure layer (Materia = 0).
		pub fn Depth(self) -> u8 {
			match self {
				Level::Materia => 0,

				Level::Assemblies => 1,

				Level::Orchestration => 2,

				Level::Application => 3,

				Level::Products => 4,
			}
		}

		/// The level's name.
		pub fn Name(self) -> &'static str {
			match self {
				Level::Products => "Products",

				Level::Application => "Application",

				Level::Orchestration => "Orchestration",

				Level::Assemblies => "Assemblies",

				Level::Materia => "Materia",
			}
		}

		/// Every level, outer to inner.
		pub fn All() -> [Self; 5] {
			[
				Level::Products,
				Level::Application,
				Level::Orchestration,
				Level::Assemblies,
				Level::Materia,
			]
		}

		/// Parse a level from its name.
		pub fn Parse(Name:&str) -> Option<Self> {
			Self::All().into_iter().find(|Each| Each.Name() == Name)
		}
	}
}

/// A pure material: one named operation with its typed input and output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Material {
	/// The material's name.
	pub Name:String,

	/// The Division that owns it.
	pub Division:Catalogue::Division,

	/// The Operation within the Division.
	pub Operation:String,

	/// The input kind.
	pub Input:String,

	/// The output kind.
	pub Output:String,
}

impl Material {
	/// Build one material.
	pub fn New(
		Name:&str,

		Division:Catalogue::Division,

		Operation:&str,

		Input:&str,

		Output:&str,
	) -> Self {
		Self {
			Name:Name.to_string(),

			Division,

			Operation:Operation.to_string(),

			Input:Input.to_string(),

			Output:Output.to_string(),
		}
	}

	/// The material's `Division/Operation` address, when the Operation belongs
	/// to the Division.
	pub fn Address(&self) -> Option<String> {
		Catalogue::Address(self.Division, &self.Operation)
	}

	/// Check that the material names an operation and both kinds.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name.is_empty() {
			return Err(String::from("material has no name"));
		}

		if self.Operation.is_empty() {
			return Err(format!("material `{}` has no Operation", self.Name));
		}

		if !self.Division.Has_Operation(&self.Operation) {
			return Err(format!(
				"material `{}` names Operation `{}` outside Division `{}`",
				self.Name,
				self.Operation,
				self.Division.Name()
			));
		}

		if self.Input.is_empty() || self.Output.is_empty() {
			return Err(format!(
				"material `{}` must name its input and output kinds",
				self.Name
			));
		}

		Ok(())
	}

	/// The material's single-line text form.
	pub fn Text(&self) -> String {
		format!(
			"{}|{}|{}|{}|{}",
			self.Name,
			self.Division.Name(),
			self.Operation,
			self.Input,
			self.Output
		)
	}

	/// The material's stable digest over its text form.
	pub fn Digest(&self) -> crate::Seal::Digest {
		crate::Seal::Digest_Of(&self.Text())
	}

	/// Parse a material from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let Parts:Vec<&str> = Text.split('|').collect();

		if Parts.len() != 5 {
			return None;
		}

		let Out = Self::New(
			Parts[0],
			Catalogue::Division::Find(Parts[1])?,
			Parts[2],
			Parts[3],
			Parts[4],
		);

		Out.Check().ok()?;

		Some(Out)
	}
}

/// A named assembly of materials and other assemblies.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Assembly {
	/// The assembly's name.
	pub Name:String,

	/// Material names in this assembly.
	pub Materials:Vec<String>,

	/// Assembly names this assembly composes.
	pub Assemblies:Vec<String>,

	/// Keys this assembly requires from a provider.
	pub Requires:Vec<String>,

	/// Keys this assembly provides.
	pub Provides:Vec<String>,
}

/// Check every material in an assembly: non-empty name, an Operation that
/// belongs to its Division and non-empty input/output kinds.
pub fn Check_Materials(Materials:&[Material]) -> Result<(), String> {
	for Each in Materials {
		Each.Check()?;
	}

	Ok(())
}

/// The Division/Operation address of each material, in order.
pub fn Addresses(Materials:&[Material]) -> Vec<String> {
	Materials.iter().filter_map(|Each| Each.Address()).collect()
}

impl Assembly {
	/// Build one assembly from its name, materials and required/provided keys.
	pub fn From_Materials(
		Name:&str,

		Materials:&[Material],

		Requires:&[&str],

		Provides:&[&str],
	) -> Self {
		let mut Out = Self::New(Name);

		for Each in Materials {
			Out.Material(&Each.Name);
		}

		for Each in Requires {
			Out.Require(Each);
		}

		for Each in Provides {
			Out.Provide(Each);
		}

		Out
	}

	/// Build one assembly from its name alone.
	pub fn New(Name:&str) -> Self {
		Self { Name:Name.to_string(), ..Self::default() }
	}

	/// Add a material name.
	pub fn Material(&mut self, Name:&str) -> &mut Self {
		self.Materials.push(Name.to_string());

		self
	}

	/// Add a nested assembly name.
	pub fn Nested(&mut self, Name:&str) -> &mut Self {
		self.Assemblies.push(Name.to_string());

		self
	}

	/// Add a required provider key.
	pub fn Require(&mut self, Key:&str) -> &mut Self {
		self.Requires.push(Key.to_string());

		self
	}

	/// Add a provided key.
	pub fn Provide(&mut self, Key:&str) -> &mut Self {
		self.Provides.push(Key.to_string());

		self
	}

	/// Whether the assembly names no material and no nested assembly.
	pub fn Is_Empty(&self) -> bool {
		self.Materials.is_empty() && self.Assemblies.is_empty()
	}

	/// Check that the assembly is named and has no duplicate edges.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name.is_empty() {
			return Err(String::from("assembly has no name"));
		}

		if self.Is_Empty() {
			return Err(format!("assembly `{}` names no material", self.Name));
		}

		let mut Seen = std::collections::BTreeSet::new();

		for Material in &self.Materials {
			if !Seen.insert(Material.as_str()) {
				return Err(format!(
					"assembly `{}` repeats material `{Material}`",
					self.Name
				));
			}
		}

		let mut Nested = std::collections::BTreeSet::new();

		for Assembly in &self.Assemblies {
			if Assembly.is_empty() {
				return Err(format!(
					"assembly `{}` names an empty nested assembly",
					self.Name
				));
			}

			if !Nested.insert(Assembly.as_str()) {
				return Err(format!(
					"assembly `{}` repeats assembly `{Assembly}`",
					self.Name
				));
			}
		}

		for Material in &self.Materials {
			if Material.is_empty() {
				return Err(format!(
					"assembly `{}` names an empty material",
					self.Name
				));
			}
		}

		let mut Required = std::collections::BTreeSet::new();

		for Key in &self.Requires {
			if Key.is_empty() {
				return Err(format!(
					"assembly `{}` requires an empty key",
					self.Name
				));
			}

			if !Required.insert(Key.as_str()) {
				return Err(format!(
					"assembly `{}` repeats required key `{Key}`",
					self.Name
				));
			}
		}

		let mut Provided = std::collections::BTreeSet::new();

		for Key in &self.Provides {
			if Key.is_empty() {
				return Err(format!(
					"assembly `{}` provides an empty key",
					self.Name
				));
			}

			if !Provided.insert(Key.as_str()) {
				return Err(format!(
					"assembly `{}` repeats provided key `{Key}`",
					self.Name
				));
			}
		}

		Ok(())
	}

	/// The assembly with every list in canonical order.
	pub fn Normalise(&self) -> Self {
		let mut Out = self.clone();

		Out.Materials.sort();

		Out.Assemblies.sort();

		Out.Requires.sort();

		Out.Provides.sort();

		Out
	}

	/// The assembly's single-line text form.
	pub fn Text(&self) -> String {
		format!(
			"{}|m:{}|a:{}|r:{}|p:{}",
			self.Name,
			self.Materials.join(","),
			self.Assemblies.join(","),
			self.Requires.join(","),
			self.Provides.join(",")
		)
	}

	/// The assembly's stable digest over its text form.
	pub fn Digest(&self) -> crate::Seal::Digest {
		crate::Seal::Digest_Of(&self.Normalise().Text())
	}

	/// Parse an assembly from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let List = |Part:&str, Prefix:&str| -> Option<Vec<String>> {
			let Rest = Part.strip_prefix(Prefix)?;

			if Rest.is_empty() {
				return Some(Vec::new());
			}

			Some(Rest.split(',').map(ToString::to_string).collect())
		};

		let mut Parts = Text.split('|');

		let Name = Parts.next()?;

		let Materials = List(Parts.next()?, "m:")?;

		let Assemblies = List(Parts.next()?, "a:")?;

		let Requires = List(Parts.next()?, "r:")?;

		let Provides = List(Parts.next()?, "p:")?;

		if Parts.next().is_some() {
			return None;
		}

		let Out = Self {
			Name:Name.to_string(),

			Materials,

			Assemblies,

			Requires,

			Provides,
		};

		Out.Check().ok()?;

		Some(Out)
	}
}

/// A pure value provider: supplies named values to a material or assembly.
pub trait Value_Provider {
	/// Provide one named value, when present.
	fn Provide(&self, Key:&str) -> Option<String>;
}

/// A value provider with no values.
pub struct Empty;

impl Value_Provider for Empty {
	fn Provide(&self, _Key:&str) -> Option<String> { None }
}

/// The qualification of a provider: the Operation it is admitted for and the
/// evidence that admitted it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Qualification {
	/// The `Division/Operation` address the qualification covers.
	pub Operation:String,

	/// The evidence (receipt, gate or digest) that qualified the provider.
	pub Evidence:String,
}

impl Qualification {
	/// Build a qualification for one operation and its evidence.
	pub fn New(Operation:&str, Evidence:&str) -> Self {
		Self { Operation:Operation.to_string(), Evidence:Evidence.to_string() }
	}

	/// Check that the operation is a real Division/Operation and evidence is
	/// named.
	pub fn Check(&self) -> Result<(), String> {
		if self.Evidence.is_empty() {
			return Err(format!(
				"qualification for `{}` names no evidence",
				self.Operation
			));
		}

		let (Division_Name, Operation_Name) =
			self.Operation.split_once('/').ok_or_else(|| {
				format!(
					"qualification `{}` is not a Division/Operation address",
					self.Operation
				)
			})?;

		let Division = crate::Catalogue::Division::Find(Division_Name)
			.ok_or_else(|| {
				format!(
					"qualification names unknown Division `{Division_Name}`"
				)
			})?;

		if !Division.Has_Operation(Operation_Name) {
			return Err(format!(
				"qualification names Operation `{Operation_Name}` outside \
				 Division `{Division_Name}`"
			));
		}

		Ok(())
	}

	/// The qualification's single-line text form.
	pub fn Text(&self) -> String {
		format!("{}|{}", self.Operation, self.Evidence)
	}

	/// The qualification's stable digest over its text form.
	pub fn Digest(&self) -> crate::Seal::Digest {
		crate::Seal::Digest_Of(&self.Text())
	}

	/// Parse a qualification from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let (Operation, Evidence) = Text.split_once('|')?;

		let Out = Self::New(Operation, Evidence);

		Out.Check().ok()?;

		Some(Out)
	}
}

/// A qualified concrete implementation of one Operation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Provider {
	/// The provider's unique name.
	pub Name:String,

	/// The `Division/Operation` address it implements.
	pub Operation:String,

	/// The concrete implementation (type, crate or provider path).
	pub Implementation:String,

	/// The evidence that admitted the implementation for this operation.
	pub Qualification:Qualification,
}

impl Provider {
	/// Build a provider from its parts.
	pub fn New(
		Name:&str,

		Operation:&str,

		Implementation:&str,

		Qualification:Qualification,
	) -> Self {
		Self {
			Name:Name.to_string(),

			Operation:Operation.to_string(),

			Implementation:Implementation.to_string(),

			Qualification,
		}
	}

	/// Whether this provider carries a qualification for its operation.
	pub fn Is_Qualified(&self) -> bool { self.Check().is_ok() }

	/// Whether this provider implements `Material` and its qualification
	/// evidence is that material's digest.
	pub fn Qualifies(&self, Material:&Material) -> bool {
		Material.Address().as_deref() == Some(self.Operation.as_str())
			&& self.Qualification.Evidence
				== format!("material:{}", Material.Digest())
	}

	/// Check that the provider is named, implements a real Operation and is
	/// qualified for that same Operation.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name.is_empty() {
			return Err(String::from("provider has no name"));
		}

		if self.Implementation.is_empty() {
			return Err(format!(
				"provider `{}` names no implementation",
				self.Name
			));
		}

		self.Qualification.Check()?;

		if self.Qualification.Operation != self.Operation {
			return Err(format!(
				"provider `{}` implements `{}` but is qualified for `{}`",
				self.Name, self.Operation, self.Qualification.Operation
			));
		}

		Ok(())
	}

	/// The provider's single-line text form.
	pub fn Text(&self) -> String {
		format!(
			"{}|{}|{}|{}",
			self.Name,
			self.Operation,
			self.Implementation,
			self.Qualification.Text()
		)
	}

	/// The provider's stable digest over its text form.
	pub fn Digest(&self) -> crate::Seal::Digest {
		crate::Seal::Digest_Of(&self.Text())
	}

	/// Parse a provider from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let mut Parts = Text.split('|');

		let Name = Parts.next()?;

		let Operation = Parts.next()?;

		let Implementation = Parts.next()?;

		let Qualification = Qualification::Parse(&format!(
			"{}|{}",
			Parts.next()?,
			Parts.next()?
		))?;

		if Parts.next().is_some() {
			return None;
		}

		let Out = Self::New(Name, Operation, Implementation, Qualification);

		Out.Check().ok()?;

		Some(Out)
	}
}

/// Check every provider has a unique name and a qualification for its
/// operation.
pub fn Providers_Qualified(Providers:&[Provider]) -> Result<(), String> {
	let mut Seen = std::collections::BTreeSet::new();

	for Each in Providers {
		Each.Check()?;

		if !Seen.insert(Each.Name.as_str()) {
			return Err(format!("provider `{}` is declared twice", Each.Name));
		}
	}

	Ok(())
}

/// One material's dependency closure: the material name and the external
/// crates its provider would pull in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Closure {
	/// The material this closure describes.
	pub Material:String,

	/// The external dependencies of its provider (empty for a pure material).
	pub Dependencies:Vec<String>,
}

impl Closure {
	/// Build a closure record for one material.
	pub fn New(Material:&str) -> Self {
		Self { Material:Material.to_string(), ..Self::default() }
	}

	/// Add one dependency name.
	pub fn Depend(&mut self, Dependency:&str) -> &mut Self {
		self.Dependencies.push(Dependency.to_string());

		self
	}

	/// Check that the material is named and its dependencies are non-empty and
	/// unique. Which dependencies are admissible is a caller policy, not
	/// Materia's knowledge.
	pub fn Check(&self) -> Result<(), String> {
		if self.Material.is_empty() {
			return Err(String::from("closure has no material"));
		}

		let mut Seen = std::collections::BTreeSet::new();

		for Dependency in &self.Dependencies {
			if Dependency.is_empty() {
				return Err(format!(
					"closure for `{}` names an empty dependency",
					self.Material
				));
			}

			if !Seen.insert(Dependency.as_str()) {
				return Err(format!(
					"closure for `{}` repeats dependency `{Dependency}`",
					self.Material
				));
			}
		}

		Ok(())
	}

	/// The closure's single-line text form.
	pub fn Text(&self) -> String {
		format!("{}|{}", self.Material, self.Dependencies.join(","))
	}

	/// The closure's stable digest over its text form.
	pub fn Digest(&self) -> crate::Seal::Digest {
		crate::Seal::Digest_Of(&self.Text())
	}

	/// Parse a closure from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let (Material, Rest) = Text.split_once('|')?;

		let mut Out = Self::New(Material);

		if !Rest.is_empty() {
			for Each in Rest.split(',') {
				Out.Depend(Each);
			}
		}

		Out.Check().ok()?;

		Some(Out)
	}
}

/// Check every material closure is independent and unique.
pub fn Closures_Independent(Closures:&[Closure]) -> Result<(), String> {
	let mut Seen = std::collections::BTreeSet::new();

	for Each in Closures {
		Each.Check()?;

		if !Seen.insert(Each.Material.as_str()) {
			return Err(format!(
				"closure for `{}` is declared twice",
				Each.Material
			));
		}
	}

	Ok(())
}

/// M1 native interfaces: clock, environment and storage, as traits only.
/// Check that every material resolves an address and has at least one
/// qualified provider implementing that Division/Operation.
pub fn Check_Providers(
	Materials:&[Material],

	Providers:&[Provider],
) -> Result<(), String> {
	Providers_Qualified(Providers)?;

	for Each in Materials {
		Each.Check()?;

		let Address = Each.Address().ok_or_else(|| {
			format!("material `{}` has no address", Each.Name)
		})?;

		let Covered = Providers.iter().any(|Provider| {
			Provider.Check().is_ok() && Provider.Qualifies(Each)
		});

		if !Covered {
			return Err(format!(
				"material `{}` ({Address}) has no qualified provider",
				Each.Name
			));
		}
	}

	Ok(())
}

pub mod Native {

	/// A clock supplied by the host.
	pub trait Clock {
		/// Current tick in caller-defined units.
		fn Now(&self) -> u64;
	}

	/// An environment supplied by the host.
	pub trait Environment {
		/// Read one environment value.
		fn Get(&self, Key:&str) -> Option<String>;
	}

	/// Storage supplied by the host.
	pub trait Storage {
		/// Read one path.
		fn Read(&self, Path:&str) -> Result<Vec<u8>, String>;

		/// Write one path.
		fn Write(&self, Path:&str, Bytes:&[u8]) -> Result<(), String>;
	}

	/// A fixed clock for deterministic tests.
	pub struct Fixed_Clock(pub u64);

	impl Clock for Fixed_Clock {
		fn Now(&self) -> u64 { self.0 }
	}

	/// An empty environment.
	pub struct Empty_Environment;

	impl Environment for Empty_Environment {
		fn Get(&self, _Key:&str) -> Option<String> { None }
	}
}

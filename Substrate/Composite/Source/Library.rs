//! # Composite: the pure material layer (M0)
//!
//! ## Contract
//!
//! - Pure, domain-neutral materials: no I/O, product names or Element imports.
//! - `Seal::Digest_Of(<Text>) -> <Digest>`: SHA-256 of UTF-8 `<Text>`, 64
//!   lowercase hex chars.
//! - `Seal::Canonical(<Text>) -> <Text>`: tabs, newlines and carriage returns
//!   MUST become spaces.
//! - `Seal::Verify(<Text>, <Digest>) -> bool`: true iff `Digest_Of(<Text>) ==
//!   <Digest>`.
//! - `Coordinate::Parse(<Path>)` MUST split on `/` and drop empty segments;
//!   `Coordinate::Validate()` MUST refuse a path with an empty or non-canonical
//!   segment.
//! - `Catalogue::All()` MUST return the 12 Divisions x 4 Operations catalogue
//!   in declaration order.
//!
//! ## Limits
//!
//! - M0 has no I/O, clock, random source or environment read.
//! - Digests hash canonical text only; callers MUST canonicalise where
//!   whitespace matters.
//! - The catalogue is declaration data; it does not execute an Operation.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

pub mod Seal;

pub mod Coordinate;

pub mod Delta;

pub mod Atlas;

pub mod Dialect;

pub mod Candidate;

pub mod Version;

pub mod Export;

pub mod Predicate;

pub mod Catalogue;

pub mod Level;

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
			Division,

			Input:Input.to_string(),

			Name:Name.to_string(),

			Operation:Operation.to_string(),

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

		let mut Seen = bbtree::unsync::BBTreeSet::new();

		for Material in &self.Materials {
			if !Seen.insert(Material.as_str()) {
				return Err(format!(
					"assembly `{}` repeats material `{Material}`",
					self.Name
				));
			}
		}

		let mut Nested = bbtree::unsync::BBTreeSet::new();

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

		let mut Required = bbtree::unsync::BBTreeSet::new();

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

		let mut Provided = bbtree::unsync::BBTreeSet::new();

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
			Assemblies,

			Materials,

			Name:Name.to_string(),

			Provides,

			Requires,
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
		Self { Evidence:Evidence.to_string(), Operation:Operation.to_string() }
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

		if !crate::Catalogue::Division::Find(Division_Name)
			.ok_or_else(|| {
				format!(
					"qualification names unknown Division `{Division_Name}`"
				)
			})?
			.Has_Operation(Operation_Name)
		{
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
			Implementation:Implementation.to_string(),

			Name:Name.to_string(),

			Operation:Operation.to_string(),

			Qualification,
		}
	}

	/// Whether this provider carries a qualification for its operation.
	pub fn Is_Qualified(&self) -> bool { self.Check().is_ok() }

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
	let mut Seen = bbtree::unsync::BBTreeSet::new();

	for Each in Providers {
		Each.Check()?;

		if !Seen.insert(Each.Name.as_str()) {
			return Err(format!("provider `{}` is declared twice", Each.Name));
		}
	}

	Ok(())
}

pub mod Native;

//! # Composite::Export: one Element-agnostic export declaration
//!
//! ## Contract
//!
//! - `Export` carries `ID`, `Owner`, `Dialect`, `Operation`, `Schema`,
//!   `Version`, `Inputs`, `Outputs`, `Requires`, `Provides` and `Source`.
//! - `Check` MUST refuse an empty field, an id not prefixed by `<Owner>/`, a
//!   dialect without a namespace dot, an operation with whitespace, and a
//!   duplicate entry in any list.
//! - `Text`/`Parse` MUST round-trip; `Digest` is SHA-256 over `Text`.
//!
//! ## Limits
//!
//! - Pure value only: no registry, no store, no Element import, no I/O.
//! - A dialect/operation pair names the vocabulary; conformance to a dialect
//!   registry is the Exchange Element's check.

/// One Element-agnostic export declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Export {
	/// Stable identity `Owner/Name`.
	pub ID:String,

	/// The owning Element or owner namespace.
	pub Owner:String,

	/// The dialect name, e.g. `rest.assembly`.
	pub Dialect:String,

	/// The operation within the dialect, e.g. `capability`.
	pub Operation:String,

	/// The contract schema or Composite address.
	pub Schema:String,

	/// The schema version.
	pub Version:String,

	/// Accepted input kinds.
	pub Inputs:Vec<String>,

	/// Emitted output kinds.
	pub Outputs:Vec<String>,

	/// Capabilities required from other owners.
	pub Requires:Vec<String>,

	/// Capabilities provided to other owners.
	pub Provides:Vec<String>,

	/// The declaration site.
	pub Source:String,
}

impl Export {
	/// Build one export declaration.
	pub fn New(
		ID:&str,

		Owner:&str,

		Dialect:&str,

		Operation:&str,

		Schema:&str,

		Version:&str,

		Inputs:&[&str],

		Outputs:&[&str],

		Requires:&[&str],

		Provides:&[&str],

		Source:&str,
	) -> Self {
		Self {
			ID:ID.to_string(),

			Owner:Owner.to_string(),

			Dialect:Dialect.to_string(),

			Operation:Operation.to_string(),

			Schema:Schema.to_string(),

			Version:Version.to_string(),

			Inputs:Inputs.iter().map(ToString::to_string).collect(),

			Outputs:Outputs.iter().map(ToString::to_string).collect(),

			Requires:Requires.iter().map(ToString::to_string).collect(),

			Provides:Provides.iter().map(ToString::to_string).collect(),

			Source:Source.to_string(),
		}
	}

	/// Check that the declaration names its owner, dialect, operation, schema,
	/// version, source and lists without empty or duplicate entries.
	pub fn Check(&self) -> Result<(), String> {
		for (Field, Value) in [
			("id", &self.ID),
			("owner", &self.Owner),
			("dialect", &self.Dialect),
			("operation", &self.Operation),
			("schema", &self.Schema),
			("version", &self.Version),
			("source", &self.Source),
		] {
			if Value.is_empty() {
				return Err(format!("export has no {Field}"));
			}
		}

		let Prefix = format!("{}/", self.Owner);

		if !self.ID.starts_with(&Prefix) || self.ID.len() == Prefix.len() {
			return Err(format!(
				"export id `{}` is not `{}<name>`",
				self.ID, Prefix
			));
		}

		if !self.Dialect.contains('.') {
			return Err(format!(
				"export `{}` dialect `{}` has no namespace dot",
				self.ID, self.Dialect
			));
		}

		if self.Dialect.chars().any(char::is_whitespace)
			|| self.Operation.chars().any(char::is_whitespace)
		{
			return Err(format!(
				"export `{}` dialect or operation contains whitespace",
				self.ID
			));
		}

		Self::Check_List(&self.ID, "input", &self.Inputs)?;

		Self::Check_List(&self.ID, "output", &self.Outputs)?;

		Self::Check_List(&self.ID, "requirement", &self.Requires)?;

		Self::Check_List(&self.ID, "provider", &self.Provides)?;

		Ok(())
	}

	/// Check one list for empty and duplicate entries.
	fn Check_List(ID:&str, Label:&str, List:&[String]) -> Result<(), String> {
		let mut Seen = bbtree::unsync::BBTreeSet::new();

		for Each in List {
			if Each.is_empty() {
				return Err(format!("export `{ID}` has an empty {Label}"));
			}

			if !Seen.insert(Each.as_str()) {
				return Err(format!("export `{ID}` repeats {Label} `{Each}`"));
			}
		}

		Ok(())
	}

	/// The declaration's single-line text form.
	pub fn Text(&self) -> String {
		format!(
			"{}|{}|{}|{}|{}|{}|i:{}|o:{}|r:{}|p:{}|s:{}",
			self.ID,
			self.Owner,
			self.Dialect,
			self.Operation,
			self.Schema,
			self.Version,
			self.Inputs.join(","),
			self.Outputs.join(","),
			self.Requires.join(","),
			self.Provides.join(","),
			self.Source
		)
	}

	/// The declaration's stable digest over its text form.
	pub fn Digest(&self) -> crate::Seal::Digest {
		crate::Seal::Digest_Of(&self.Text())
	}

	/// Parse one declaration from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let Parts:Vec<&str> = Text.splitn(11, '|').collect();

		if Parts.len() != 11 {
			return None;
		}

		let List = |Part:&str, Prefix:&str| -> Option<Vec<String>> {
			let Rest = Part.strip_prefix(Prefix)?;

			if Rest.is_empty() {
				return Some(Vec::new());
			}

			Some(Rest.split(',').map(ToString::to_string).collect())
		};

		let Inputs = List(Parts[6], "i:")?;

		let Outputs = List(Parts[7], "o:")?;

		let Requires = List(Parts[8], "r:")?;

		let Provides = List(Parts[9], "p:")?;

		let Source = Parts[10].strip_prefix("s:")?;

		let Out = Self {
			ID:Parts[0].to_string(),

			Owner:Parts[1].to_string(),

			Dialect:Parts[2].to_string(),

			Operation:Parts[3].to_string(),

			Schema:Parts[4].to_string(),

			Version:Parts[5].to_string(),

			Inputs,

			Outputs,

			Requires,

			Provides,

			Source:Source.to_string(),
		};

		Out.Check().ok()?;

		Some(Out)
	}
}

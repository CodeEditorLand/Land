//! # Composite::Dialect: one namespaced, versioned export vocabulary
//!
//! ## Contract
//!
//! - `Dialect` carries `Name`, `Version` and `Operations`.
//! - `Check` MUST refuse an empty name, version or operation list, a name
//!   without a namespace dot, whitespace in any name, and duplicate operations.
//! - `Has` MUST answer whether the dialect declares one operation.
//! - `Text`/`Parse` MUST round-trip; `Digest` is SHA-256 over `Text`.
//!
//! ## Limits
//!
//! - Pure descriptor: no registry, no store, no Element names, no verifier for
//!   operation payloads.

/// One namespaced, versioned vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialect {
	/// Dialect name, e.g. `rest.assembly`.
	pub Name:String,

	/// Dialect version, e.g. `0.1`.
	pub Version:String,

	/// Closed operation names.
	pub Operations:Vec<String>,
}

impl Dialect {
	/// Build one dialect descriptor.
	pub fn New(Name:&str, Version:&str, Operations:&[&str]) -> Self {
		Self {
			Name:Name.to_string(),

			Version:Version.to_string(),

			Operations:Operations.iter().map(ToString::to_string).collect(),
		}
	}

	/// Check the descriptor's shape and operation uniqueness.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name.is_empty() {
			return Err(String::from("dialect has no name"));
		}

		if !self.Name.contains('.') {
			return Err(format!(
				"dialect `{}` has no namespace dot",
				self.Name
			));
		}

		if self.Name.chars().any(char::is_whitespace) {
			return Err(format!("dialect `{}` contains whitespace", self.Name));
		}

		if self.Version.is_empty() {
			return Err(format!("dialect `{}` has no version", self.Name));
		}

		if self.Operations.is_empty() {
			return Err(format!(
				"dialect `{}` declares no operation",
				self.Name
			));
		}

		let mut Seen = bbtree::unsync::BBTreeSet::new();

		for Operation in &self.Operations {
			if Operation.is_empty() {
				return Err(format!(
					"dialect `{}` has an empty operation",
					self.Name
				));
			}

			if Operation.chars().any(char::is_whitespace) {
				return Err(format!(
					"dialect `{}` operation `{Operation}` contains whitespace",
					self.Name
				));
			}

			if !Seen.insert(Operation.as_str()) {
				return Err(format!(
					"dialect `{}` repeats operation `{Operation}`",
					self.Name
				));
			}
		}

		Ok(())
	}

	/// Whether this dialect declares `Operation`.
	pub fn Has(&self, Operation:&str) -> bool {
		self.Operations.iter().any(|Each| Each == Operation)
	}

	/// Whether this dialect's version is compatible with `Provider`'s.
	pub fn Compatible_With(&self, Provider:&Self) -> bool {
		match (
			crate::Version::Version::Parse(&self.Version),
			crate::Version::Version::Parse(&Provider.Version),
		) {
			(Some(Consumer), Some(Provided)) => {
				Consumer.Compatible_With(&Provided)
			},

			_ => false,
		}
	}

	/// The descriptor's single-line text form.
	pub fn Text(&self) -> String {
		format!("{}@{}|{}", self.Name, self.Version, self.Operations.join(","))
	}

	/// Parse one descriptor from its single-line text form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let (Left, Operations) = Text.split_once('|')?;

		let (Name, Version) = Left.split_once('@')?;

		if Operations.is_empty() {
			return None;
		}

		let Out = Self {
			Name:Name.to_string(),

			Version:Version.to_string(),

			Operations:Operations.split(',').map(ToString::to_string).collect(),
		};

		Out.Check().ok()?;

		Some(Out)
	}

	/// The descriptor's stable digest over its text form.
	pub fn Digest(&self) -> crate::Seal::Digest {
		crate::Seal::Digest_Of(&self.Text())
	}
}

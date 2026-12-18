//! # Connective::Cfg: cfg names as a pure set
//!
//! ## What this is
//!
//! A set of cfg names and values, with the two questions a build or a runtime
//! asks: does a name match, and which `cargo:rustc-check-cfg` lines declare
//! the set?
//!
//! ## Why it exists
//!
//! Capability flags are derived from declarations in one place. A set can be
//! matched, emitted and compared once; a hand-spelled flag has no owner and
//! no closure.
//!
//! ## What it refuses
//!
//! - A duplicate flag: the set deduplicates.
//! - An empty name: `Flag` ignores it.
//! - A runtime read: the caller supplies the names and values.

use std::collections::BTreeMap;

/// The cfg name of a compiled capability feature.
pub fn Capability_Name(Feature:&str) -> String { format!("land_cap_{Feature}") }

/// The feature spelling of a capability name (`CommandRelay` ->
/// `command_relay`).
pub fn Capability_Feature(Name:&str) -> String {
	let mut Out = String::with_capacity(Name.len() + 4);

	for (Index, Character) in Name.chars().enumerate() {
		if Character.is_uppercase() && Index > 0 && !Out.ends_with('_') {
			Out.push('_');
		}

		for Lower in Character.to_lowercase() {
			Out.push(Lower);
		}
	}

	Out
}

/// The cfg flag of a capability name (`Window` -> `land_cap_window`).
pub fn Capability_Flag(Name:&str) -> String {
	Capability_Name(&Capability_Feature(Name))
}

/// The feature spelling of a cfg flag (`land_cap_window` -> `window`; any
/// other flag is returned unchanged).
pub fn Feature_From_Flag(Flag:&str) -> &str {
	Flag.strip_prefix("land_cap_").unwrap_or(Flag)
}

/// A deterministic set of cfg names with optional values.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cfg {
	/// Names mapped to an optional value (`None` means the flag is set bare).
	pub Flags:BTreeMap<String, Option<String>>,
}

impl Cfg {
	/// Build an empty cfg set.
	pub fn New() -> Self { Self::default() }

	/// Build a cfg set with one bare flag per name.
	pub fn From_Names(Names:&[&str]) -> Self {
		let mut Cfg = Self::New();

		for Name in Names {
			Cfg.Flag(Name);
		}

		Cfg
	}

	/// Remove a flag if present.
	pub fn Remove(&mut self, Name:&str) -> &mut Self {
		self.Flags.remove(Name);

		self
	}

	/// Add a bare flag.
	pub fn Flag(&mut self, Name:&str) -> &mut Self {
		if !Name.is_empty() {
			self.Flags.insert(Name.to_string(), None);
		}

		self
	}

	/// Add a flag with a value.
	pub fn Value(&mut self, Name:&str, Value:&str) -> &mut Self {
		if !Name.is_empty() {
			self.Flags.insert(Name.to_string(), Some(Value.to_string()));
		}

		self
	}

	/// Whether a bare flag is present.
	pub fn Has(&self, Name:&str) -> bool {
		self.Flags.get(Name).is_some_and(Option::is_none)
	}

	/// Whether a flag is present with the given value.
	pub fn Equals(&self, Name:&str, Value:&str) -> bool {
		self.Get(Name).is_some_and(|Each| Each == Value)
	}

	/// Whether a flag is present, bare or with a value.
	pub fn Matches(&self, Name:&str) -> bool { self.Flags.contains_key(Name) }

	/// The value bound to `Name`, or `None` when absent or bare.
	pub fn Get(&self, Name:&str) -> Option<&str> {
		self.Flags.get(Name).and_then(|Each| Each.as_deref())
	}

	/// Number of flags in the set.
	pub fn Len(&self) -> usize { self.Flags.len() }

	/// Whether the set contains no flags.
	pub fn Is_Empty(&self) -> bool { self.Flags.is_empty() }

	/// The flag names in sorted order.
	pub fn Names(&self) -> Vec<&str> {
		self.Flags.keys().map(String::as_str).collect()
	}

	/// Merge another cfg set into this one, replacing same-named flags.
	pub fn Merge(&mut self, Other:&Cfg) -> &mut Self {
		for (Name, Value) in &Other.Flags {
			self.Flags.insert(Name.clone(), Value.clone());
		}

		self
	}

	/// Render the `cargo:rustc-cfg` lines in stable name order.
	pub fn Lines(&self) -> Vec<String> {
		let mut Out = Vec::with_capacity(self.Flags.len());

		for (Name, Value) in &self.Flags {
			match Value {
				Some(Value) => {
					Out.push(format!("cargo:rustc-cfg={Name}=\"{Value}\""))
				},

				None => Out.push(format!("cargo:rustc-cfg={Name}")),
			}
		}

		Out
	}

	/// The rendered `cargo:rustc-cfg` lines as one newline-joined string.
	pub fn Text(&self) -> String { self.Lines().join("\n") }

	/// Render the `cargo:rustc-check-cfg` lines in stable name order.
	pub fn Check_Lines(&self) -> Vec<String> {
		self.Flags
			.keys()
			.map(|Name| format!("cargo:rustc-check-cfg=cfg({Name})"))
			.collect()
	}

	/// The rendered `cargo:rustc-check-cfg` lines as one newline-joined string.
	pub fn Check_Text(&self) -> String { self.Check_Lines().join("\n") }

	/// Parse rendered `cargo:rustc-cfg` lines back into a cfg set.
	pub fn Parse(Text:&str) -> Result<Self, String> {
		let mut Out = Self::New();

		for Line in Text.lines() {
			let Line = Line.trim();

			if Line.is_empty() {
				continue;
			}

			let Rest = Line
				.strip_prefix("cargo:rustc-cfg=")
				.ok_or_else(|| format!("unknown cfg directive `{Line}`"))?;

			if let Some(Pos) = Rest.find("=\"") {
				if Rest.ends_with('"') && Rest.len() > Pos + 2 {
					let Name = &Rest[..Pos];

					let Value = &Rest[Pos + 2..Rest.len() - 1];

					Out.Value(Name, Value);

					continue;
				}
			}

			Out.Flag(Rest);
		}

		Out.Validate()?;

		Ok(Out)
	}

	/// Render the `cargo:rustc-check-cfg=cfg(...)` declarations for the set.
	pub fn Check(&self) -> Vec<String> {
		let Names:Vec<String> =
			self.Flags.keys().map(|Each| format!("cfg({Each})")).collect();

		if Names.is_empty() {
			return Vec::new();
		}

		vec![format!("cargo:rustc-check-cfg={}", Names.join(", "))]
	}

	/// Parse rendered `cargo:rustc-check-cfg` declarations back into bare
	/// flags.
	pub fn Parse_Check(Text:&str) -> Result<Self, String> {
		let mut Out = Self::New();

		for Line in Text.lines() {
			let Line = Line.trim();

			if Line.is_empty() {
				continue;
			}

			let Rest = Line.strip_prefix("cargo:rustc-check-cfg=").ok_or_else(
				|| format!("unknown check-cfg directive `{Line}`"),
			)?;

			for Part in Rest.split(',') {
				let Part = Part.trim();

				let Name = Part
					.strip_prefix("cfg(")
					.and_then(|Each| Each.strip_suffix(')'))
					.ok_or_else(|| {
						format!("check-cfg entry `{Part}` is not cfg(name)")
					})?;

				if Name.is_empty() {
					return Err(format!(
						"check-cfg entry `{Part}` has no name"
					));
				}

				Out.Flag(Name);
			}
		}

		Out.Validate()?;

		Ok(Out)
	}

	/// Parse a mixed stream of `cargo:rustc-check-cfg=` and `cargo:rustc-cfg=`
	/// directives into the check set and the value set, validating both.
	pub fn Parse_Directives(Text:&str) -> Result<(Self, Self), String> {
		let mut Checks = Self::New();

		let mut Values = Self::New();

		for Line in Text.lines() {
			let Line = Line.trim();

			if Line.is_empty() {
				continue;
			}

			if Line.starts_with("cargo:rustc-check-cfg=") {
				Checks.Merge(&Self::Parse_Check(Line)?);

				continue;
			}

			if Line.starts_with("cargo:rustc-cfg=") {
				Values.Merge(&Self::Parse(Line)?);

				continue;
			}

			return Err(format!("unknown cfg directive `{Line}`"));
		}

		Checks.Validate()?;

		Values.Validate()?;

		Ok((Checks, Values))
	}

	/// Check that no flag name or value contains a line break or tab.
	pub fn Validate(&self) -> Result<(), String> {
		let Invalid = |Value:&str| !::Evidential::Single_Line(Value);

		for (Name, Value) in &self.Flags {
			if Invalid(Name) {
				return Err(format!(
					"cfg name `{Name}` contains a line break or tab"
				));
			}

			if let Some(Value) = Value {
				if Invalid(Value) {
					return Err(format!(
						"cfg value for `{Name}` contains a line break or tab"
					));
				}
			}
		}

		Ok(())
	}

	/// The cfg set's stable digest over its text form.
	pub fn Digest(&self) -> crate::Digest { crate::Digest_Of(&self.Text()) }
}

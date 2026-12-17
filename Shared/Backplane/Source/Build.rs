//! # Backplane::Build: the build-script shim as data
//!
//! ## What this is
//!
//! The pure half of the build backplane: a `Build` record of
//! `rerun-if-changed` paths, `rustc-env` pairs, `rustc-cfg` flags and
//! `rustc-check-cfg` names, plus `Lines` which renders the exact Cargo
//! directives a build script prints.
//!
//! ## Why it exists
//!
//! Nine `Configuration/Build.rs` scripts repeat the same forty-odd
//! `println!("cargo:...")` calls. Collecting them in one data record lets a
//! build script become a declaration and lets the manifest record the same
//! inputs the build actually watched.
//!
//! ## What it refuses
//!
//! - A direct `println!` in a build script: `Lines` is the only renderer.
//! - A hidden input: every watched path, env and cfg is in the record.
//! - A filesystem or environment read: the caller supplies the values.

/// One build script's Cargo directives as data.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Build {
	/// Paths Cargo must watch (`cargo:rerun-if-changed=...`).
	pub Rerun: Vec<String>,

	/// Environment values for the crate (`cargo:rustc-env=K=V`).
	pub Env: Vec<(String, String)>,

	/// Enabled cfg flags (`cargo:rustc-cfg=K` or `K="V"`).
	pub Cfg: Vec<(String, Option<String>)>,

	/// Known cfg names (`cargo:rustc-check-cfg=cfg(...)`).
	pub Check: Vec<String>,
}

impl Build {
	/// Build an empty record.
	pub fn New() -> Self { Self::default() }

	/// Add a watched path, ignoring a duplicate.
	pub fn Watch(&mut self, Path:&str) -> &mut Self {
		if !self.Rerun.iter().any(|Each| Each == Path) {
			self.Rerun.push(Path.to_string());
		}

		self
	}

	/// Add an environment value, replacing an earlier value for the key.
	pub fn Set(&mut self, Key:&str, Value:&str) -> &mut Self {
		match self.Env.iter_mut().find(|(Each, _)| Each == Key) {
			Some((_, Existing)) => *Existing = Value.to_string(),

			None => self.Env.push((Key.to_string(), Value.to_string())),
		}

		self
	}

	/// Add an enabled cfg flag, replacing an earlier setting for the key.
	pub fn Flag(&mut self, Key:&str) -> &mut Self {
		match self.Cfg.iter_mut().find(|(Each, _)| Each == Key) {
			Some((_, Existing)) => *Existing = None,

			None => self.Cfg.push((Key.to_string(), None)),
		}

		self
	}

	/// Add an enabled cfg flag with a value, replacing an earlier setting.
	pub fn Value(&mut self, Key:&str, Value:&str) -> &mut Self {
		match self.Cfg.iter_mut().find(|(Each, _)| Each == Key) {
			Some((_, Existing)) => *Existing = Some(Value.to_string()),

			None => self.Cfg.push((Key.to_string(), Some(Value.to_string()))),
		}

		self
	}

	/// Add a known cfg name for `rustc-check-cfg`, ignoring a duplicate.
	pub fn Check(&mut self, Name:&str) -> &mut Self {
		if !self.Check.iter().any(|Each| Each == Name) {
			self.Check.push(Name.to_string());
		}

		self
	}

	/// Render the Cargo directive lines in stable order.
	pub fn Lines(&self) -> Vec<String> {
		let mut Out = Vec::new();

		for Path in &self.Rerun {
			Out.push(format!("cargo:rerun-if-changed={Path}"));
		}

		for (Key, Value) in &self.Env {
			Out.push(format!("cargo:rustc-env={Key}={Value}"));
		}

		for (Key, Value) in &self.Cfg {
			match Value {
				Some(Value) => Out.push(format!("cargo:rustc-cfg={Key}=\"{Value}\"")),

				None => Out.push(format!("cargo:rustc-cfg={Key}")),
			}
		}

		for Name in &self.Check {
			Out.push(format!("cargo:rustc-check-cfg=cfg({Name})"));
		}

		Out
	}

	/// Stable digest of the rendered directives.
	pub fn Digest(&self) -> crate::Digest { crate::Digest_Of(&self.Text()) }

	/// The rendered directives as one newline-joined string.
	pub fn Text(&self) -> String { self.Lines().join("\n") }

	/// Parse rendered Cargo directives back into a build record.
	pub fn Parse(Text:&str) -> Result<Self, String> {
		let mut Out = Self::New();

		for Line in Text.lines() {
			let Line = Line.trim();

			if Line.is_empty() {
				continue;
			}

			if let Some(Path) = Line.strip_prefix("cargo:rerun-if-changed=") {
				Out.Watch(Path);

				continue;
			}

			if let Some(Rest) = Line.strip_prefix("cargo:rustc-env=") {
				let (Key, Value) = Rest.split_once('=').ok_or_else(|| {
					format!("build environment `{Rest}` has no value")
				})?;

				Out.Set(Key, Value);

				continue;
			}

			if let Some(Rest) = Line.strip_prefix("cargo:rustc-cfg=") {
				if let Some(Pos) = Rest.find("=\"") {
					if Rest.ends_with('"') && Rest.len() > Pos + 2 {
						let Key = &Rest[..Pos];

						let Value = &Rest[Pos + 2..Rest.len() - 1];

						Out.Value(Key, Value);

						continue;
					}
				}

				Out.Flag(Rest);

				continue;
			}

			if let Some(Rest) = Line.strip_prefix("cargo:rustc-check-cfg=") {
				for Part in Rest.split(',') {
					let Part = Part.trim();

					let Name = Part
						.strip_prefix("cfg(")
						.and_then(|Each| Each.strip_suffix(')'))
						.ok_or_else(|| {
							format!(
								"check-cfg entry `{Part}` is not cfg(name)"
							)
						})?;

					if Name.is_empty() {
						return Err(format!(
							"check-cfg entry `{Part}` has no name"
						));
					}

					Out.Check(Name);
				}

				continue;
			}

			return Err(format!("unknown build directive `{Line}`"));
		}

		Out.Check()?;

		Ok(Out)
	}

	/// Number of recorded directives across every category.
	pub fn Len(&self) -> usize {
		self.Rerun.len() + self.Env.len() + self.Cfg.len() + self.Check.len()
	}

	/// Check that no directive field contains a line break or tab.
	pub fn Check(&self) -> Result<(), String> {
		let Invalid = |Value:&str| {
			Value.contains(char::from(10))
				|| Value.contains(char::from(13))
				|| Value.contains(char::from(9))
		};

		for Path in &self.Rerun {
			if Invalid(Path) {
				return Err(format!(
					"build watch path `{Path}` contains a line break or tab"
				));
			}
		}

		for (Key, Value) in &self.Env {
			if Invalid(Key) || Invalid(Value) {
				return Err(format!(
					"build environment `{Key}` contains a line break or tab"
				));
			}
		}

		for (Key, Value) in &self.Cfg {
			if Invalid(Key)
				|| Value.as_deref().is_some_and(Invalid)
			{
				return Err(format!(
					"build cfg `{Key}` contains a line break or tab"
				));
			}
		}

		for Name in &self.Check {
			if Invalid(Name) {
				return Err(format!(
					"build check cfg `{Name}` contains a line break or tab"
				));
			}
		}

		Ok(())
	}

	/// Whether the record names no input at all.
	pub fn Is_Empty(&self) -> bool {
		self.Rerun.is_empty()
			&& self.Env.is_empty()
			&& self.Cfg.is_empty()
			&& self.Check.is_empty()
	}

	/// Merge another record into this one, preserving this record's order.
	pub fn Merge(&mut self, Other:&Build) -> &mut Self {
		for Path in &Other.Rerun {
			self.Watch(Path);
		}

		for (Key, Value) in &Other.Env {
			self.Set(Key, Value);
		}

		for (Key, Value) in &Other.Cfg {
			match Value {
				Some(Value) => {
					self.Value(Key, Value);
				},

				None => {
					self.Flag(Key);
				},
			}
		}

		for Name in &Other.Check {
			self.Check(Name);
		}

		self
	}

	/// Add every flag in a `Backplane::Cfg` set and declare its check-cfg.
	pub fn From_Cfg(&mut self, Set:&crate::Cfg::Cfg) -> &mut Self {
		for (Name, Value) in &Set.Flags {
			match Value {
				Some(Value) => {
					self.Value(Name, Value);
				},

				None => {
					self.Flag(Name);
				},
			}

			self.Check(Name);
		}

		self
	}
}

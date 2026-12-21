//! # Compositional::Build: the build-script shim as data
//!
//! ## Contract
//!
//! - `Build` MUST hold `rerun-if-changed` paths, `rerun-if-env-changed` names,
//!   `rustc-env` pairs, `rustc-cfg` flags, `rustc-check-cfg` names and
//!   `cargo:warning` messages; `Lines` MUST be the only renderer of Cargo
//!   directives; `Emit` MUST validate and print.
//! - A direct `println!` in a build script MUST be refused.
//!
//! ## Limits
//!
//! - Pure half of the build backplane; a build script becomes a declaration.
//! - No hand-printed Cargo directives.
//! - A hidden input: every watched path, env and cfg is in the record.
//! - A filesystem or environment read: the caller supplies the values.

/// One build script's Cargo directives as data.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Build {
	/// Paths Cargo must watch (`cargo:rerun-if-changed=...`).
	pub Rerun:Vec<String>,

	/// Environment names Cargo must watch (`cargo:rerun-if-env-changed=...`).
	pub Env_Watch:Vec<String>,

	/// Environment values for the crate (`cargo:rustc-env=K=V`).
	pub Env:Vec<(String, String)>,

	/// Enabled cfg flags (`cargo:rustc-cfg=K` or `K="V"`).
	pub Cfg:Vec<(String, Option<String>)>,

	/// Known cfg names (`cargo:rustc-check-cfg=cfg(...)`).
	pub Check:Vec<String>,

	/// Build-script warnings (`cargo:warning=...`).
	pub Warning:Vec<String>,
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

	/// Add a watched path exactly as given, keeping duplicates.
	pub fn Watch_Exact(&mut self, Path:&str) -> &mut Self {
		self.Rerun.push(Path.to_string());

		self
	}

	/// Add a watched environment name exactly as given, keeping duplicates.
	pub fn Watch_Env_Exact(&mut self, Name:&str) -> &mut Self {
		self.Env_Watch.push(Name.to_string());

		self
	}

	/// Add a watched environment name, ignoring a duplicate.
	pub fn Watch_Env(&mut self, Name:&str) -> &mut Self {
		if !self.Env_Watch.iter().any(|Each| Each == Name) {
			self.Env_Watch.push(Name.to_string());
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

	/// Add one more enabled `Key="Value"` cfg pair, keeping earlier pairs of
	/// the same key: several features may be enabled at once
	/// (`cargo:rustc-cfg=feature="A"`, `cargo:rustc-cfg=feature="B"`), which
	/// `Value` cannot express because it replaces the key's one slot.
	pub fn Cfg_Value(&mut self, Key:&str, Value:&str) -> &mut Self {
		if !self.Cfg.iter().any(|(Each_Key, Each_Value)| {
			Each_Key == Key && Each_Value.as_deref() == Some(Value)
		}) {
			self.Cfg.push((Key.to_string(), Some(Value.to_string())));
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

	/// Add a build-script warning, ignoring a duplicate.
	pub fn Warn(&mut self, Message:&str) -> &mut Self {
		if !self.Warning.iter().any(|Each| Each == Message) {
			self.Warning.push(Message.to_string());
		}

		self
	}

	/// Render the Cargo directive lines in stable order.
	pub fn Lines(&self) -> Vec<String> {
		let mut Out = Vec::new();

		for Path in &self.Rerun {
			Out.push(format!("cargo:rerun-if-changed={Path}"));
		}

		for Name in &self.Env_Watch {
			Out.push(format!("cargo:rerun-if-env-changed={Name}"));
		}

		for (Key, Value) in &self.Env {
			Out.push(format!("cargo:rustc-env={Key}={Value}"));
		}

		for (Key, Value) in &self.Cfg {
			match Value {
				Some(Value) => {
					Out.push(format!("cargo:rustc-cfg={Key}=\"{Value}\""))
				},

				None => Out.push(format!("cargo:rustc-cfg={Key}")),
			}
		}

		for Name in &self.Check {
			Out.push(format!("cargo:rustc-check-cfg=cfg({Name})"));
		}

		for Message in &self.Warning {
			Out.push(format!("cargo:warning={Message}"));
		}

		Out
	}

	/// Stable digest of the rendered directives.
	pub fn Digest(&self) -> Kernel::Identity::Digest {
		Kernel::Identity::Digest_Of(&self.Text())
	}

	/// Validate the record and print every rendered directive line.
	pub fn Emit(&self) -> Result<(), String> {
		self.Validate()?;

		for Line in self.Lines() {
			println!("{Line}");
		}

		Ok(())
	}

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

			if let Some(Name) = Line.strip_prefix("cargo:rerun-if-env-changed=")
			{
				Out.Watch_Env(Name);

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
							format!("check-cfg entry `{Part}` is not cfg(name)")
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

			if let Some(Message) = Line.strip_prefix("cargo:warning=") {
				Out.Warn(Message);

				continue;
			}

			return Err(format!("unknown build directive `{Line}`"));
		}

		Out.Validate()?;

		Ok(Out)
	}

	/// Number of recorded directives across every category.
	pub fn Len(&self) -> usize {
		self.Rerun.len()
			+ self.Env_Watch.len()
			+ self.Env.len()
			+ self.Cfg.len()
			+ self.Check.len()
			+ self.Warning.len()
	}

	/// Check that no directive field contains a line break or tab.
	pub fn Validate(&self) -> Result<(), String> {
		let Invalid = |Value:&str| !Evidential::Single_Line(Value);

		for Path in &self.Rerun {
			if Invalid(Path) {
				return Err(format!(
					"build watch path `{Path}` contains a line break or tab"
				));
			}
		}

		for Name in &self.Env_Watch {
			if Invalid(Name) {
				return Err(format!(
					"build env watch `{Name}` contains a line break or tab"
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
			if Invalid(Key) || Value.as_deref().is_some_and(Invalid) {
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

		for Message in &self.Warning {
			if Invalid(Message) {
				return Err(format!(
					"build warning `{Message}` contains a line break or tab"
				));
			}
		}

		Ok(())
	}

	/// Whether the record names no input at all.
	pub fn Is_Empty(&self) -> bool {
		self.Rerun.is_empty()
			&& self.Env_Watch.is_empty()
			&& self.Env.is_empty()
			&& self.Cfg.is_empty()
			&& self.Check.is_empty()
			&& self.Warning.is_empty()
	}

	/// Merge another record into this one, preserving this record's order.
	pub fn Merge(&mut self, Other:&Build) -> &mut Self {
		for Path in &Other.Rerun {
			self.Watch(Path);
		}

		for Name in &Other.Env_Watch {
			self.Watch_Env(Name);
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

		for Message in &Other.Warning {
			self.Warn(Message);
		}

		self
	}

	/// Add every flag in a `Compositional::Cfg` set and declare its check-cfg.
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

	/// Print a single `rerun-if-changed` directive through the one renderer.
	pub fn Emit_Watch(Path:&str) -> Result<(), String> {
		let mut Directives = Self::New();

		Directives.Watch(Path);

		Directives.Emit()
	}

	/// Print a single `rerun-if-env-changed` directive through the one
	/// renderer.
	pub fn Emit_Watch_Env(Name:&str) -> Result<(), String> {
		let mut Directives = Self::New();

		Directives.Watch_Env(Name);

		Directives.Emit()
	}
}

/// Render tokens as formatted Rust: the body of a generated file, parsed as a
/// `syn::File` and printed by `prettyplease`. A token stream that does not
/// parse is refused with the parser's message.
pub fn Render(Tokens:proc_macro2::TokenStream) -> Result<String, String> {
	let File = syn::parse2::<syn::File>(Tokens).map_err(|Each| {
		format!("generated tokens do not parse as Rust: {Each}")
	})?;

	Ok(prettyplease::unparse(&File))
}

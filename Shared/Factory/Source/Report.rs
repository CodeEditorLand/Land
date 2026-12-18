//! # Factory::Report: one expansion record on the shared grammar
//!
//! ## What this is
//!
//! The build-time expansion record: a `Report::Word` plus shape name, stable
//! shape ID, call-site path, origin and input/output digests. `Text` renders
//! one tab-separated line through `Report::Join`.
//!
//! ## Why it exists
//!
//! A build expansion currently has no answer to "what did it emit and why?".
//! One record shape on the shared `Report` vocabulary lets the build manifest,
//! a refusal and a dev telemetry span join on the same words and IDs.
//!
//! ## What it refuses
//!
//! - A format string at the call site: fields are passed, `Report::Join` owns
//!   the separator and cleans tabs/newlines.
//! - A non-deterministic field: the caller supplies digests and paths; this
//!   module never reads the clock or the filesystem.

pub use ::Evidential::Word;

/// SHA-256 of UTF-8 text as lowercase hex, delegated to the Connective seal.
pub fn Digest_Of(Text:&str) -> String { ::Connective::Digest_Of(Text) }

/// One expansion record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
	/// The record word (`expanded`, `error`, `shape`, ...).
	pub Word:Word,

	/// The shape or atom name.
	pub Shape:String,

	/// The stable declaration-order shape ID (0 for an atom).
	pub ID:u16,

	/// The authored call-site path and position.
	pub Here:String,

	/// The emitted location, when one exists.
	pub There:String,

	/// The provider/origin that supplied a bound value, when one exists.
	pub Origin:String,

	/// Digest of the expansion input.
	pub Input:String,

	/// Digest of the expansion output.
	pub Output:String,
}

impl Record {
	/// Build one expansion record.
	pub fn New(
		Word:Word,

		Shape:&str,

		ID:u16,

		Here:&str,

		There:&str,

		Origin:&str,

		Input:&str,

		Output:&str,
	) -> Self {
		Self {
			Word,

			Shape:Shape.to_string(),

			ID,

			Here:Here.to_string(),

			There:There.to_string(),

			Origin:Origin.to_string(),

			Input:Input.to_string(),

			Output:Output.to_string(),
		}
	}

	/// Check that the record names its shape and call site.
	pub fn Check(&self) -> Result<(), String> {
		if self.Shape.is_empty() {
			return Err(String::from("expansion record has no shape name"));
		}

		if self.Here.is_empty() {
			return Err(format!(
				"expansion record for `{}` has no call-site path",
				self.Shape
			));
		}

		Ok(())
	}

	/// Parse one record from its tab-separated line.
	pub fn Parse(Text:&str) -> Option<Self> {
		let Parts:Vec<&str> = Text.split('\t').collect();

		if Parts.len() != 8 {
			return None;
		}

		let Word = Word::Parse(Parts[0])?;

		let ID = Parts[2].parse::<u16>().ok()?;

		let Out = Self::New(
			Word, Parts[1], ID, Parts[3], Parts[4], Parts[5], Parts[6],
			Parts[7],
		);

		Out.Check().ok()?;

		Some(Out)
	}

	/// Render the record as one tab-separated line.
	pub fn Text(&self) -> String {
		let ID = self.ID.to_string();

		::Evidential::Join(
			self.Word.Name(),
			&[
				&self.Shape,
				&ID,
				&self.Here,
				&self.There,
				&self.Origin,
				&self.Input,
				&self.Output,
			],
		)
	}
}

/// The compile-time expansion manifest: every record emitted by one build.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Manifest {
	/// Records in emission order.
	pub Entries:Vec<Record>,
}

impl Manifest {
	/// Build an empty manifest.
	pub fn New() -> Self { Self::default() }

	/// Append one record.
	pub fn Push(&mut self, Record:Record) { self.Entries.push(Record); }

	/// Render every record, one per line.
	pub fn Text(&self) -> String {
		let mut Out = String::new();

		for Record in &self.Entries {
			Out.push_str(&Record.Text());

			Out.push('\n');
		}

		Out
	}

	/// Number of records.
	pub fn Len(&self) -> usize { self.Entries.len() }

	/// Whether the manifest holds no records.
	pub fn Is_Empty(&self) -> bool { self.Entries.is_empty() }

	/// Stable digest of the rendered manifest.
	pub fn Digest(&self) -> String { Digest_Of(&self.Text()) }

	/// Parse a manifest from its rendered lines.
	pub fn Parse(Text:&str) -> Result<Self, String> {
		let mut Out = Self::New();

		for Line in Text.lines() {
			if Line.trim().is_empty() {
				continue;
			}

			let Record = Record::Parse(Line).ok_or_else(|| {
				format!("malformed expansion record `{Line}`")
			})?;

			Out.Push(Record);
		}

		Ok(Out)
	}

	/// Write the manifest to a file, creating parent directories.
	pub fn Write(&self, Path:&std::path::Path) -> Result<(), String> {
		if let Some(Parent) = Path.parent() {
			std::fs::create_dir_all(Parent).map_err(|Why| {
				format!("cannot create `{}`: {Why}", Parent.display())
			})?;
		}

		std::fs::write(Path, self.Text())
			.map_err(|Why| format!("cannot write `{}`: {Why}", Path.display()))
	}

	/// Read a manifest from a file.
	pub fn Read(Path:&std::path::Path) -> Result<Self, String> {
		let Text = std::fs::read_to_string(Path).map_err(|Why| {
			format!("cannot read `{}`: {Why}", Path.display())
		})?;

		Self::Parse(&Text)
	}

	/// Check every record in the manifest.
	pub fn Check(&self) -> Result<(), String> {
		for Record in &self.Entries {
			Record.Check()?;
		}

		Ok(())
	}
}

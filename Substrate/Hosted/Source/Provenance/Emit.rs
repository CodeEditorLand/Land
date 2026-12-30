//! # Hosted::Provenance::Emit: the one provenance header and certificate emitter
//!
//! ## Contract
//!
//! - `Generator`: the typed identity of one generated-artifact producer: `ID`,
//!   `Version`, `Domain`, `Schema`, `Regen` command and commit `Policy`.
//! - `Generator::Banner(Markdown)`: the one generated-file header spelling for
//!   code or Markdown, versioned when `Version` is non-empty and unversioned
//!   otherwise; delegates to `Hosted::Provenance::Line`/`Markdown`.
//! - `Generator::Banner_Of(Comment)` / `Banner_At(Path)`: the same banner in
//!   the selected comment syntax (`//`, `#` or `<!-- ... -->`); `Banner_At`
//!   selects the syntax from the output path extension.
//! - `Generator::Markdown_Preamble`: the canonical Markdown header followed by
//!   the `<!-- Regenerate: ... -->` comment and one blank line.
//! - `Generator::Code_Preamble(Digest, Notes)`: the canonical line-comment
//!   preamble: banner, `// Regen: <Regen>`, optional `// Digest: <Digest>`,
//!   each generator note as `// <Note>`, then one blank line.
//! - `Draft(Generator, Input, Dependencies)`: build the canonical
//!   `Land.Certificate/1` envelope with `Schema`, `Machine`, `Domain`,
//!   `Generator`, `Version`, `Input`, sorted `Dependencies`, folded `Key`,
//!   `Regen` and `Policy`; callers add typed `Inputs`/`Outputs` digest rows,
//!   `Stages`, `Invariants`, `Findings` and `Metadata`.
//! - `Attach(Generator, Certificate)`: stamp the same generator identity and
//!   provenance fields onto an engine `Derivation::Certificate`.
//! - `JSON(Certificate)`: canonical, deterministic `Land.Certificate/1` text
//!   through `Hosted::Certificate::Canonical_JSON`.
//! - `MUST` be the only place a generator constructs a provenance certificate
//!   envelope or spells its own generated-file header; generators pass a
//!   `Generator` and never repeat `Schema`/`Machine`/`Regen` literals.
//!
//! ## Limits
//!
//! - Does not write files or compute input digests; `Hosted::Certificate::
//!   DigestRow::From_*` and the caller's write stage own those.
//! - Does not parse or verify banners; `Hosted::Provenance::Parse`/`Match` and
//!   `Hosted::Certificate::Verify`/`Fresh` own those.

/// Comment syntax of one generated output family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comment {
	/// `//` line comments (Rust, TypeScript, JavaScript, C).
	Line,

	/// `#` line comments (TOML, shell, Python, YAML).
	Hash,

	/// `<!-- ... -->` comments (Markdown, HTML).
	Markdown,
}

/// The typed identity and provenance policy of one generator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Generator {
	/// Producer named in the generated-file banner and certificate
	/// `Generator`.
	pub ID:String,

	/// Semantic generator version; empty emits an unversioned banner.
	pub Version:String,

	/// Derivation domain id recorded in the certificate.
	pub Domain:String,

	/// Output schema or certificate tag; defaults to `Land.Certificate/1`.
	pub Schema:String,

	/// Exact regeneration command recorded in the certificate and Markdown
	/// preamble.
	pub Regen:String,

	/// Commit policy (`CheckedIn`, `BuildOnly`, `Mixed`, `DirectiveOnly`).
	pub Policy:String,
}

impl Generator {
	/// Build one generator identity with the canonical certificate schema and
	/// `CheckedIn` commit policy.
	pub fn New(ID:&str, Version:&str, Domain:&str, Regen:&str) -> Self {
		Generator {
			ID:ID.to_string(),
			Version:Version.to_string(),
			Domain:Domain.to_string(),
			Schema:crate::Certificate::Schema.to_string(),
			Regen:Regen.to_string(),
			Policy:String::from("CheckedIn"),
		}
	}

	/// Override the commit policy.
	pub fn With_Policy(mut self, Policy:&str) -> Self {
		self.Policy = Policy.to_string();

		self
	}

	/// The canonical generated-file banner for code (`Markdown == false`) or
	/// Markdown (`Markdown == true`).
	pub fn Banner(&self, Markdown:bool) -> String {
		self.Banner_Of(match Markdown {
			true => Comment::Markdown,

			false => Comment::Line,
		})
	}

	/// The comment syntax selected by the output path extension.
	pub fn Comment_At(At:&Path) -> Comment {
		match At.extension().and_then(|Each| Each.to_str()) {
			Some("md" | "markdown" | "html" | "htm") => Comment::Markdown,

			Some("toml" | "sh" | "bash" | "py" | "yaml" | "yml" | "ps1") => {
				Comment::Hash
			},

			_ => Comment::Line,
		}
	}

	/// The canonical generated-file banner in the given comment syntax.
	pub fn Banner_Of(&self, Comment:Comment) -> String {
		if self.Version.is_empty() {
			match Comment {
				Comment::Markdown => super::Markdown::Fn(&self.ID),

				Comment::Hash => super::Hash::Fn(&self.ID),

				Comment::Line => super::Line::Fn(&self.ID),
			}
		} else {
			match Comment {
				Comment::Markdown => {
					super::Markdown::Versioned::Fn(&self.ID, &self.Version)
				},

				Comment::Hash => {
					super::Hash::Versioned::Fn(&self.ID, &self.Version)
				},

				Comment::Line => {
					super::Line::Versioned::Fn(&self.ID, &self.Version)
				},
			}
		}
	}

	/// The canonical generated-file banner for the output at `At`.
	pub fn Banner_At(&self, At:&Path) -> String {
		self.Banner_Of(Self::Comment_At(At))
	}

	/// The canonical hash-comment banner (`# Generated by ...; do not edit.`).
	pub fn Hash_Banner(&self) -> String { self.Banner_Of(Comment::Hash) }

	/// The canonical Markdown preamble: banner, optional regeneration comment
	/// and one blank line.
	pub fn Markdown_Preamble(&self) -> String {
		let mut Out = self.Banner_Of(Comment::Markdown);

		Out.push('\n');

		if !self.Regen.is_empty() {
			Out.push_str(&format!("<!-- Regenerate: {} -->\n", self.Regen));
		}

		Out.push('\n');

		Out
	}

	/// The canonical line-comment preamble: banner, `// Regen: <Regen>`,
	/// optional `// Digest: <Digest>`, each note as `// <Note>`, then one blank
	/// line.
	pub fn Code_Preamble(
		&self,
		Digest:Option<&str>,
		Notes:&[String],
	) -> String {
		let mut Out = self.Banner_Of(Comment::Line);

		Out.push('\n');

		if !self.Regen.is_empty() {
			Out.push_str(&format!("// Regen: {}\n", self.Regen));
		}

		if let Some(Digest) = Digest {
			if !Digest.is_empty() {
				Out.push_str(&format!("// Digest: {Digest}\n"));
			}
		}

		for Note in Notes {
			Out.push_str(&format!("// {Note}\n"));
		}

		Out.push('\n');

		Out
	}
}

/// Build the canonical certificate envelope for one generator input.
pub fn Draft(
	Generator:&Generator,

	Input:&Key,

	Dependencies:&[Dependency],
) -> Certificate {
	let mut Dependencies = Dependencies.to_vec();

	Dependencies.sort();

	Dependencies.dedup();

	let Fold_Key_Value = Fold_Key(Input, &Dependencies);

	Certificate {
		Schema:Generator.Schema.clone(),

		Machine:MachineVersion.to_string(),

		Domain:Generator.Domain.clone(),

		Generator:Generator.ID.clone(),

		Version:Generator.Version.clone(),

		Input:Input.clone(),

		Key:Fold_Key_Value,

		Dependencies,

		Stages:Vec::<Stage>::new(),

		Inputs:Vec::<DigestRow>::new(),

		Outputs:Vec::<DigestRow>::new(),

		Findings:Vec::<Finding>::new(),

		Invariants:Vec::<Invariant>::new(),

		Regen:Generator.Regen.clone(),

		Policy:Generator.Policy.clone(),

		Metadata:BBTreeMap::new(),
	}
}

/// Stamp the generator identity and provenance fields onto an engine
/// certificate.
pub fn Attach(Generator:&Generator, Certificate:&mut Certificate) {
	Certificate.Schema = Generator.Schema.clone();

	Certificate.Domain = Generator.Domain.clone();

	Certificate.Generator = Generator.ID.clone();

	Certificate.Version = Generator.Version.clone();

	Certificate.Regen = Generator.Regen.clone();

	Certificate.Policy = Generator.Policy.clone();
}

/// Render one certificate as canonical deterministic `Land.Certificate/1` JSON.
///
/// # Errors
///
/// Returns a message when the certificate cannot be serialized.
pub fn JSON(Certificate:&Certificate) -> Result<String, String> {
	Canonical_JSON(Certificate)
}

#[cfg(test)]
mod Test {
	use super::*;

	fn Sample() -> Generator {
		Generator::New(
			"Maintain Test",
			"1.2.3",
			"Maintain.Test",
			"Maintain Test",
		)
	}

	#[test]
	fn Banner_Matches_Shared_Provenance_Spelling() {
		let Generator = Sample();

		assert_eq!(
			Generator.Banner(false),
			super::super::Line::Versioned::Fn("Maintain Test", "1.2.3")
		);

		assert_eq!(
			Generator.Banner(true),
			super::super::Markdown::Versioned::Fn("Maintain Test", "1.2.3")
		);

		let Unversioned =
			Generator::New("Maintain Test", "", "D", "Maintain Test");

		assert_eq!(
			Unversioned.Banner(false),
			super::super::Line::Fn("Maintain Test")
		);
	}

	#[test]
	fn Markdown_Preamble_Has_Banner_Regen_And_Blank_Line() {
		let Generator = Sample();

		assert_eq!(
			Generator.Markdown_Preamble(),
			"<!-- Generated by Maintain Test (v1.2.3); do not edit. -->\n\
			 <!-- Regenerate: Maintain Test -->\n\n"
		);
	}

	#[test]
	fn Hash_Banner_And_Code_Preamble_Use_Shared_Spelling() {
		let Generator = Sample();

		assert_eq!(
			Generator.Hash_Banner(),
			super::super::Hash::Versioned::Fn("Maintain Test", "1.2.3")
		);

		assert_eq!(
			Generator.Hash_Banner(),
			"# Generated by Maintain Test (v1.2.3); do not edit."
		);

		assert_eq!(
			Generator.Banner_At(Path::new("Config/Profile.toml")),
			Generator.Hash_Banner()
		);

		assert_eq!(
			Generator.Banner_At(Path::new("Generated/Output.ts")),
			Generator.Banner(false)
		);

		assert_eq!(
			Generator.Banner_At(Path::new("Documentation/Manual.md")),
			Generator.Banner(true)
		);

		assert_eq!(
			Generator.Code_Preamble(
				Some("0123456789abcdef"),
				&[String::from("Source: facts.json.")],
			),
			"// Generated by Maintain Test (v1.2.3); do not edit.\n\
			 // Regen: Maintain Test\n\
			 // Digest: 0123456789abcdef\n\
			 // Source: facts.json.\n\n"
		);

		assert_eq!(
			Generator.Code_Preamble(None, &[]),
			"// Generated by Maintain Test (v1.2.3); do not edit.\n\
			 // Regen: Maintain Test\n\n"
		);
	}

	#[test]
	fn Draft_Is_Canonical_And_Verifies() {
		let Generator = Sample();

		let Input = Key::Of(&[b"hosted-provenance-emit-test"]);

		let mut Certificate = Draft(&Generator, &Input, &[]);

		Certificate.Inputs = vec![DigestRow::From_Text("a.txt", "alpha")];

		Certificate.Outputs = vec![
			DigestRow::From_Text("b.txt", "beta").With_Policy("CheckedIn"),
		];

		assert_eq!(Certificate.Schema, "Land.Certificate/1");

		assert_eq!(Certificate.Generator, "Maintain Test");

		assert_eq!(Certificate.Regen, "Maintain Test");

		assert_eq!(Certificate.Policy, "CheckedIn");

		assert_eq!(Certificate.Key, Fold_Key(&Input, &[]));

		assert!(
			crate::Certificate::Verify(&Certificate).is_empty(),
			"{:?}",
			crate::Certificate::Verify(&Certificate)
		);

		let Text = JSON(&Certificate).expect("certificate json");

		assert!(Text.ends_with('\n'));

		let Parsed = crate::Certificate::Parse(&Text).expect("parses back");

		assert_eq!(JSON(&Parsed).expect("re-serialises"), Text);
	}

	#[test]
	fn Attach_Stamps_Identity_And_Provenance() {
		let Generator = Sample();

		let Input = Key::Of(&[b"hosted-provenance-attach-test"]);

		let mut Certificate = Draft(
			&Generator::New("Other", "0", "Other.Domain", "Other Regen"),
			&Input,
			&[],
		);

		Attach(&Generator, &mut Certificate);

		assert_eq!(Certificate.Generator, "Maintain Test");

		assert_eq!(Certificate.Version, "1.2.3");

		assert_eq!(Certificate.Domain, "Maintain.Test");

		assert_eq!(Certificate.Regen, "Maintain Test");
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use crate::{
	Certificate::{Canonical_JSON, DigestRow, Invariant, Stage},
	Derivation::{
		Certificate,
		Dependency,
		Finding,
		Fold_Key,
		Key,
		MachineVersion,
	},
};

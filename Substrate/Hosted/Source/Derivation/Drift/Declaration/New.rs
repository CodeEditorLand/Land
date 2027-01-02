//! # Hosted::Derivation::Drift::Declaration::New: start one declaration for a generator under a root

impl super::Struct {
	/// Start one declaration for `Generator` under `Root`.
	pub fn New(Root: &Path, Generator: &Generator) -> Self {
		Self {
			Root: Root.to_path_buf(),
			Generator: Generator.clone(),
			Label: String::new(),
			Outputs: Vec::new(),
			Scopes: Vec::new(),
			Inputs: Vec::new(),
			Rows: Vec::new(),
			Certificate: None,
			Fresh_Certificate: None,
			Findings: Vec::new(),
		}
	}
}

use std::path::Path;

use crate::Provenance::Emit::Generator;

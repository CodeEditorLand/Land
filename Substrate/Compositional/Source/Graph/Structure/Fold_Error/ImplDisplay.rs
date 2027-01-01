//! # Graph::Structure::Fold_Error::ImplDisplay: Display for Fold_Error

impl std::fmt::Display for Fold_Error {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(&self.Text())
	}
}

use super::StructureFold_Error as Fold_Error;

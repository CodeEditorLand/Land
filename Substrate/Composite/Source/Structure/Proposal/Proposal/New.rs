//! # Composite::Structure::Proposal::Proposal::New: Proposal::New

impl Proposal {
	/// Build and check one proposal, sorting every collection by its key.
	pub fn New(
		ID:&str,

		Title:&str,

		Intent:&str,

		Owner:&str,

		mut Dialects:Vec<Dialect>,

		mut Exports:Vec<Export>,

		mut Nodes:Vec<Node>,

		mut Constraints:Vec<String>,
	) -> Result<Self, String> {
		Dialects.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

		Exports.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

		Nodes.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

		Constraints.sort();

		let mut Out = Self {
			ID:ID.to_string(),

			Title:Title.to_string(),

			Intent:Intent.to_string(),

			Owner:Owner.to_string(),

			Dialects,

			Exports,

			Nodes,

			Constraints,

			Digest:String::new(),
		};

		Out.Check_Shape()?;

		Out.Digest = crate::Foundation::Seal::Digest_Of::Fn(&Out.Text());

		Ok(Out)
	}
}

use super::Struct as Proposal;
use crate::Vocabulary::Dialect::Dialect::Struct as Dialect;
use crate::Vocabulary::Export::Export::Struct as Export;
use crate::Structure::Atlas::Node::Struct as Node;
use crate::Foundation::Seal::Digest::Type as Digest;
use crate::Foundation::Seal::Digest_Of::Fn as Digest_Of;

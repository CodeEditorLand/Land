//! # Composite::Structure::Atlas::Atlas::New: Atlas::New

impl Atlas {
	/// Build and check one atlas.
	pub fn New(mut Nodes: Vec<Node::Struct>) -> Result<Self, String> {
		Nodes.sort_by(|Left, Right| Left.Body.ID.cmp(&Right.Body.ID));

		let mut Seen: BBTreeSet<String> = BBTreeSet::new();

		for Each in &Nodes {
			Node::Check::Fn(Each)?;

			if !Seen.insert(Each.Body.ID.clone()) {
				return Err(format!("atlas repeats node `{}`", Each.Body.ID));
			}
		}

		for Each in &Nodes {
			if let Some(Parent) = &Each.Body.Parent {
				if !Seen.contains(Parent) {
					return Err(format!(
						"atlas node `{}` names missing parent `{Parent}`",
						Each.Body.ID
					));
				}

				let mut Walk: Option<String> = Some(Parent.clone());

				let mut Visited: BBTreeSet<String> = BBTreeSet::new();

				while let Some(Current) = Walk {
					if Current == Each.Body.ID {
						return Err(format!(
							"atlas node `{}` is in a parent cycle",
							Each.Body.ID
						));
					}

					if !Visited.insert(Current.clone()) {
						break;
					}

					Walk = Nodes
						.iter()
						.find(|Node| Node.Body.ID == Current)
						.and_then(|Node| Node.Body.Parent.clone());
				}
			}
		}

		let Text = Nodes
			.iter()
			.map(Node::Text::Fn)
			.collect::<Vec<String>>()
			.join("\n");

		Ok(Self {
			Nodes,
			Digest: crate::Foundation::Seal::Digest_Of::Fn(&Text),
		})
	}
}

use bbtree::unsync::BBTreeSet;

use super::AtlasAtlas as Atlas;
use crate::{
	Foundation::Seal::{
		Digest::SealDigest as Digest,
		Digest_Of::Fn as Digest_Of,
	},
	Structure::Atlas::Node,
};

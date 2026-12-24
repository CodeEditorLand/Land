//! # Composite::Structure::Atlas::Atlas::New: Atlas::New

use std::collections::{BTreeMap, BTreeSet};

use super::Struct as Atlas;
use crate::Structure::Atlas::Node::Struct as Node;
use crate::Foundation::Seal::Digest::Type as Digest;
use crate::Foundation::Seal::Digest_Of::Fn as Digest_Of;

impl Atlas {
	/// Build and check one atlas.
	pub fn New(mut Nodes:Vec<Node>) -> Result<Self, String> {
		Nodes.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

		let mut Seen:BTreeSet<String> = BTreeSet::new();

		for Each in &Nodes {
			Each.Check()?;

			if !Seen.insert(Each.ID.clone()) {
				return Err(format!("atlas repeats node `{}`", Each.ID));
			}
		}

		for Each in &Nodes {
			if let Some(Parent) = &Each.Parent {
				if !Seen.contains(Parent) {
					return Err(format!(
						"atlas node `{}` names missing parent `{Parent}`",
						Each.ID
					));
				}

				let mut Walk:Option<String> = Some(Parent.clone());

				let mut Visited:BTreeSet<String> = BTreeSet::new();

				while let Some(Current) = Walk {
					if Current == Each.ID {
						return Err(format!(
							"atlas node `{}` is in a parent cycle",
							Each.ID
						));
					}

					if !Visited.insert(Current.clone()) {
						break;
					}

					Walk = Nodes
						.iter()
						.find(|Node| Node.ID == Current)
						.and_then(|Node| Node.Parent.clone());
				}
			}
		}

		let Text =
			Nodes.iter().map(Node::Text).collect::<Vec<String>>().join("\n");

		let Digest = crate::Foundation::Seal::Digest_Of::Fn(&Text);

		Ok(Self { Nodes, Digest })
	}
}

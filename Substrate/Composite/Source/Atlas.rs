//! # Composite::Atlas: one recursive, self-describing module graph
//!
//! ## Contract
//!
//! - `Node` is `{ ID, Kind, Parent, Attributes }`; `Atlas` is the unique sorted
//!   node set plus a digest over its canonical text.
//! - `Atlas::New` MUST refuse an empty id or kind, a duplicate id, a missing
//!   parent, a self-parent, a parent cycle, an attribute without a key, a
//!   duplicate attribute key, and a delimiter in an id, kind or attribute.
//! - `Text`/`Parse` MUST round-trip; `Digest` is SHA-256 over `Text`.
//! - `Find`, `Children`, `Depth` and `Count` MUST read the tree without I/O.
//!
//! ## Limits
//!
//! - A flat node set with parent links; nesting is expressed by `Parent`, not
//!   by recursive values. No executable operations or regions.
//! - Pure value: no filesystem walk, no parser and no Element names.

use std::collections::{BTreeMap, BTreeSet};

/// One node of the atlas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
	/// Stable identity, usually a path such as `Element/Exchange`.
	pub ID:String,

	/// Node kind, e.g. `Directory`, `File`, `Declaration`, `Dialect`,
	/// `Export`.
	pub Kind:String,

	/// Parent node id, or `None` for a root.
	pub Parent:Option<String>,

	/// Sorted attribute pairs.
	pub Attributes:Vec<(String, String)>,
}

impl Node {
	/// Build one node with sorted attributes.
	pub fn New(
		ID:&str,

		Kind:&str,

		Parent:Option<&str>,

		Attributes:&[(&str, &str)],
	) -> Self {
		let mut Attributes:Vec<(String, String)> = Attributes
			.iter()
			.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
			.collect();

		Attributes.sort_by(|Left, Right| Left.0.cmp(&Right.0));

		Self {
			ID:ID.to_string(),

			Kind:Kind.to_string(),

			Parent:Parent.map(ToString::to_string),

			Attributes,
		}
	}

	/// Check the node's own shape.
	pub fn Check(&self) -> Result<(), String> {
		if self.ID.is_empty() {
			return Err(String::from("atlas node has no id"));
		}

		if self.Kind.is_empty() {
			return Err(format!("atlas node `{}` has no kind", self.ID));
		}

		if self.ID.chars().any(|Each| Each == '|' || Each.is_whitespace())
			|| self.Kind.chars().any(|Each| Each == '|' || Each.is_whitespace())
		{
			return Err(format!(
				"atlas node `{}` id or kind contains a delimiter",
				self.ID
			));
		}

		if self.Parent.as_deref() == Some(self.ID.as_str()) {
			return Err(format!("atlas node `{}` is its own parent", self.ID));
		}

		let mut Seen:BTreeSet<&str> = BTreeSet::new();

		for (Key, Value) in &self.Attributes {
			if Key.is_empty() {
				return Err(format!(
					"atlas node `{}` has an attribute without a key",
					self.ID
				));
			}

			if !Seen.insert(Key.as_str()) {
				return Err(format!(
					"atlas node `{}` repeats attribute `{Key}`",
					self.ID
				));
			}

			if Key.contains('|')
				|| Key.contains(',')
				|| Key.contains('=')
				|| Key.contains('\n')
				|| Value.contains('|')
				|| Value.contains('\n')
			{
				return Err(format!(
					"atlas node `{}` attribute `{Key}` contains a delimiter",
					self.ID
				));
			}
		}

		Ok(())
	}

	/// The node's canonical single-line form.
	pub fn Text(&self) -> String {
		let Attributes:Vec<String> = self
			.Attributes
			.iter()
			.map(|(Key, Value)| format!("{Key}={Value}"))
			.collect();

		format!(
			"{}|{}|{}|{}",
			self.ID,
			self.Kind,
			self.Parent.as_deref().unwrap_or(""),
			Attributes.join(",")
		)
	}
}

/// One sorted node set with its digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Atlas {
	/// Nodes sorted by id.
	pub Nodes:Vec<Node>,

	/// SHA-256 over the canonical text.
	pub Digest:String,
}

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

		let Digest = crate::Seal::Digest_Of(&Text);

		Ok(Self { Nodes, Digest })
	}

	/// Re-check the stored nodes and digest.
	pub fn Check(&self) -> Result<(), String> {
		let Rebuilt = Self::New(self.Nodes.clone())?;

		if Rebuilt.Digest != self.Digest {
			return Err(String::from("atlas digest does not match its nodes"));
		}

		Ok(())
	}

	/// The atlas's canonical text.
	pub fn Text(&self) -> String {
		self.Nodes.iter().map(Node::Text).collect::<Vec<String>>().join("\n")
	}

	/// Parse canonical text back into an atlas.
	pub fn Parse(Text:&str) -> Result<Self, String> {
		Self::New(Self::Parse_Nodes(Text, None)?)
	}

	/// Parse canonical node lines, with an optional parent for empty parents.
	pub fn Parse_Nodes(
		Text:&str,

		Base:Option<&str>,
	) -> Result<Vec<Node>, String> {
		let mut Nodes:Vec<Node> = Vec::new();

		for Line in Text.lines() {
			let Line = Line.trim();

			if Line.is_empty() {
				continue;
			}

			let Parts:Vec<&str> = Line.splitn(4, '|').collect();

			if Parts.len() != 4 {
				return Err(format!("malformed atlas line: {Line}"));
			}

			let mut Attributes:Vec<(String, String)> = Vec::new();

			if !Parts[3].is_empty() {
				for Pair in Parts[3].split(',') {
					let Some((Key, Value)) = Pair.split_once('=') else {
						return Err(format!(
							"malformed atlas attribute `{Pair}`"
						));
					};

					Attributes.push((Key.to_string(), Value.to_string()));
				}
			}

			Attributes.sort_by(|Left, Right| Left.0.cmp(&Right.0));

			Nodes.push(Node {
				ID:Parts[0].to_string(),

				Kind:Parts[1].to_string(),

				Parent:match Parts[2] {
					"" => Base.map(ToString::to_string),

					Other => Some(Other.to_string()),
				},

				Attributes,
			});
		}

		Ok(Nodes)
	}

	/// Find one node by id.
	pub fn Find(&self, ID:&str) -> Option<&Node> {
		self.Nodes.iter().find(|Each| Each.ID == ID)
	}

	/// Direct children of `ID`, sorted by id.
	pub fn Children(&self, ID:&str) -> Vec<&Node> {
		self.Nodes
			.iter()
			.filter(|Each| Each.Parent.as_deref() == Some(ID))
			.collect()
	}

	/// Distance from the root, or `None` when the node is absent.
	pub fn Depth(&self, ID:&str) -> Option<usize> {
		let mut Current = self.Find(ID)?;

		let mut Depth = 0;

		while let Some(Parent) = &Current.Parent {
			Current = self.Find(Parent)?;

			Depth += 1;

			if Depth > self.Nodes.len() {
				return None;
			}
		}

		Some(Depth)
	}

	/// Number of nodes.
	pub fn Count(&self) -> usize { self.Nodes.len() }
}

/// Attributes as a map for callers that need lookups.
pub fn Attributes(Node:&Node) -> BTreeMap<String, String> {
	Node.Attributes.iter().cloned().collect()
}

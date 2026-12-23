//! # Composite::Candidate: a feature idea projected into the codebase vocabulary
//!
//! ## Contract
//!
//! - A `Candidate` carries `ID`, `Title`, `Intent`, `Owner`, proposed
//!   `Dialects`, `Exports` and Atlas `Nodes`, `Constraints` and a digest.
//! - `Check` MUST refuse an empty id, owner, title or intent, a delimiter in
//!   those fields, duplicate dialect names, export ids or node ids, duplicate
//!   constraints, and any invalid descriptor; `Digest` MUST match `Text`.
//! - `Text`/`Parse` MUST round-trip; `Digest` is SHA-256 over `Text`.
//!
//! ## Limits
//!
//! - Pure value: no Atlas diff, no owner routing, no persistence and no state.
//! - Proposed nodes may parent to existing Atlas nodes; `Check` validates only
//!   their own shape.
//! - A candidate is speculative; nothing here mutates the codebase.

use crate::{
	Atlas::{Atlas, Node},
	Dialect::Dialect,
	Export::Export,
	Seal,
};

/// One feature idea expressed in the codebase's own vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
	/// Stable candidate id.
	pub ID:String,

	/// Short human title.
	pub Title:String,

	/// What the idea is for.
	pub Intent:String,

	/// Owning Element or owner namespace.
	pub Owner:String,

	/// Proposed dialects (new or reused).
	pub Dialects:Vec<Dialect>,

	/// Proposed export records (new or reused).
	pub Exports:Vec<Export>,

	/// Proposed Atlas nodes (new or reused).
	pub Nodes:Vec<Node>,

	/// Free-form constraints on the proposal.
	pub Constraints:Vec<String>,

	/// SHA-256 over the canonical text.
	pub Digest:String,
}

impl Candidate {
	/// Build and check one candidate, sorting every collection by its key.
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

		Out.Digest = Seal::Digest_Of(&Out.Text());

		Ok(Out)
	}

	/// Check the candidate's shape and digest.
	pub fn Check(&self) -> Result<(), String> {
		self.Check_Shape()?;

		let Expected = Seal::Digest_Of(&self.Text());

		if self.Digest != Expected {
			return Err(format!(
				"candidate `{}` digest does not match its text",
				self.ID
			));
		}

		Ok(())
	}

	/// Check fields and collection uniqueness without the digest.
	fn Check_Shape(&self) -> Result<(), String> {
		for (Label, Value) in [
			("id", &self.ID),
			("title", &self.Title),
			("intent", &self.Intent),
			("owner", &self.Owner),
		] {
			if Value.is_empty() {
				return Err(format!("candidate has no {Label}"));
			}

			if Value.contains('|')
				|| Value.contains('\n')
				|| Value.contains('\r')
			{
				return Err(format!(
					"candidate {Label} contains a line delimiter"
				));
			}
		}

		let mut Names:Vec<&str> = Vec::new();

		for Each in &self.Dialects {
			Each.Check()?;

			if Names.contains(&Each.Name.as_str()) {
				return Err(format!(
					"candidate `{}` repeats dialect `{}`",
					self.ID, Each.Name
				));
			}

			Names.push(&Each.Name);
		}

		let mut IDs:Vec<&str> = Vec::new();

		for Each in &self.Exports {
			Each.Check()?;

			if IDs.contains(&Each.ID.as_str()) {
				return Err(format!(
					"candidate `{}` repeats export `{}`",
					self.ID, Each.ID
				));
			}

			IDs.push(&Each.ID);
		}

		let mut Node_IDs:Vec<&str> = Vec::new();

		for Each in &self.Nodes {
			Each.Check()?;

			if Node_IDs.contains(&Each.ID.as_str()) {
				return Err(format!(
					"candidate `{}` repeats node `{}`",
					self.ID, Each.ID
				));
			}

			Node_IDs.push(&Each.ID);
		}

		let mut Seen:Vec<&str> = Vec::new();

		for Each in &self.Constraints {
			if Each.is_empty()
				|| Each.contains('|')
				|| Each.contains('\n')
				|| Each.contains('\r')
			{
				return Err(format!(
					"candidate `{}` has an invalid constraint",
					self.ID
				));
			}

			if Seen.contains(&Each.as_str()) {
				return Err(format!(
					"candidate `{}` repeats constraint `{Each}`",
					self.ID
				));
			}

			Seen.push(Each);
		}

		Ok(())
	}

	/// The candidate's canonical text.
	pub fn Text(&self) -> String {
		let mut Lines:Vec<String> = vec![format!(
			"Candidate|{}|{}|{}",
			self.ID, self.Owner, self.Title
		)];

		Lines.push(format!("Intent|{}", self.Intent));

		let mut Dialects:Vec<&Dialect> = self.Dialects.iter().collect();

		Dialects.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

		for Each in Dialects {
			Lines.push(format!("Dialect|{}", Each.Text()));
		}

		let mut Exports:Vec<&Export> = self.Exports.iter().collect();

		Exports.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

		for Each in Exports {
			Lines.push(format!("Export|{}", Each.Text()));
		}

		let mut Nodes:Vec<&Node> = self.Nodes.iter().collect();

		Nodes.sort_by(|Left, Right| Left.ID.cmp(&Right.ID));

		for Each in Nodes {
			Lines.push(format!("Node|{}", Each.Text()));
		}

		let mut Constraints:Vec<&String> = self.Constraints.iter().collect();

		Constraints.sort();

		for Each in Constraints {
			Lines.push(format!("Constraint|{Each}"));
		}

		Lines.join("\n")
	}

	/// Parse one candidate from its canonical text.
	pub fn Parse(Text:&str) -> Result<Self, String> {
		let mut Lines = Text.lines();

		let Some(First) = Lines.next() else {
			return Err(String::from("empty candidate text"));
		};

		let Parts:Vec<&str> = First.splitn(4, '|').collect();

		if Parts.len() != 4 || Parts[0] != "Candidate" {
			return Err(format!("malformed candidate header: {First}"));
		}

		let ID = Parts[1];

		let Owner = Parts[2];

		let Title = Parts[3];

		let mut Intent = String::new();

		let mut Dialects:Vec<Dialect> = Vec::new();

		let mut Exports:Vec<Export> = Vec::new();

		let mut Nodes:Vec<Node> = Vec::new();

		let mut Constraints:Vec<String> = Vec::new();

		for Line in Lines {
			let Some((Tag, Value)) = Line.split_once('|') else {
				return Err(format!("malformed candidate line: {Line}"));
			};

			match Tag {
				"Intent" => Intent = Value.to_string(),

				"Dialect" => {
					let Each = Dialect::Parse(Value).ok_or_else(|| {
						format!("invalid candidate dialect: {Value}")
					})?;

					Dialects.push(Each);
				},

				"Export" => {
					let Each = Export::Parse(Value).ok_or_else(|| {
						format!("invalid candidate export: {Value}")
					})?;

					Exports.push(Each);
				},

				"Node" => {
					let mut Parsed =
						Atlas::Parse_Nodes(Value, None).map_err(|Why| {
							format!("invalid candidate node: {Why}")
						})?;

					if Parsed.len() != 1 {
						return Err(format!(
							"candidate node line is not one node: {Value}"
						));
					}

					Nodes.push(Parsed.remove(0));
				},

				"Constraint" => Constraints.push(Value.to_string()),

				_ => return Err(format!("unknown candidate tag `{Tag}`")),
			}
		}

		Self::New(
			ID,
			Title,
			&Intent,
			Owner,
			Dialects,
			Exports,
			Nodes,
			Constraints,
		)
	}
}

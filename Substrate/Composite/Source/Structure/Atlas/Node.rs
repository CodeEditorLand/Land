//! # Composite::Structure::Atlas::Node: one atlas node as a canonical Container row
//!
//! ## Contract
//!
//! - `Struct` is the canonical `Carrier::Container<AtlasNodeKind>` row: its
//!   typed fields (`ID`, `Kind`, `Parent`, `Attributes`) live in `Body` and
//!   its identity is `NoticeID`.
//! - `New::Fn` sorts the attributes; `Check::Fn` refuses an empty id or kind,
//!   a delimiter, a self-parent, an attribute without a key and a duplicate
//!   attribute key.
//!
//! ## Limits
//!
//! - A pure value row; the parent tree lives in `Atlas`.

pub mod Check;

pub mod New;

pub mod Text;

/// Typed body of one atlas node Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {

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

/// Validates one atlas node row body.
pub fn Validate_Atlas_Node(Body:&Body) -> Result<(), String> {

	if Body.ID.is_empty() {
		return Err(String::from("atlas node has no id"));
	}

	if Body.Kind.is_empty() {
		return Err(format!("atlas node `{}` has no kind", Body.ID));
	}

	if Body.ID.chars().any(|Each| Each == '|' || Each.is_whitespace())

		|| Body.Kind.chars().any(|Each| Each == '|' || Each.is_whitespace())

		|| Body.Parent.as_deref().is_some_and(|Parent| {
			Parent.is_empty()

				|| Parent
					.chars()
					.any(|Each| Each == '|' || Each.is_whitespace())
		})

	{
		return Err(format!(
			"atlas node `{}` id, kind or parent contains a delimiter",

			Body.ID
		));
	}

	if Body.Parent.as_deref() == Some(Body.ID.as_str()) {
		return Err(format!("atlas node `{}` is its own parent", Body.ID));
	}

	let mut Seen:BBTreeSet<&str> = BBTreeSet::new();

	for (Key, Value) in &Body.Attributes {
		if Key.is_empty() {
			return Err(format!(
				"atlas node `{}` has an attribute without a key",

				Body.ID
			));
		}

		if !Seen.insert(Key.as_str()) {
			return Err(format!(
				"atlas node `{}` repeats attribute `{Key}`",

				Body.ID
			));
		}

		if Key.contains('|')

			|| Key.contains(',')

			|| Key.contains('=')

			|| Key.contains('\n')

			|| Key.contains('\r')

			|| Value.contains('|')

			|| Value.contains(',')

			|| Value.contains('\n')

			|| Value.contains('\r')

		{
			return Err(format!(
				"atlas node `{}` attribute `{Key}` contains a delimiter",

				Body.ID
			));
		}
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(AtlasNodeKind, "AtlasNode", Body, Validate_Atlas_Node);

/// Canonical atlas node Container row alias.
pub type Struct = ::Carrier::Container<AtlasNodeKind>;

use bbtree::unsync::BBTreeSet;

//! # LibraryStore::Flow::Reducer::Defaults_Decl: the registered reducer declarations

pub(super) fn Fn() -> Vec<Type> {

	macro_rules! Rows {

		($( ($ID:literal, $Element:literal, $Kind:literal, $Reads:expr, $Writes:expr) ),* $(,)?) => {
			vec![$( Type {
				ID:$ID.to_string(),

				Element:$Element.to_string(),

				Kind:$Kind.to_string(),

				Lifecycle:String::new(),

				Reads:$Reads.iter().map(|Each| Each.to_string()).collect(),

				Writes:$Writes.iter().map(|Each| Each.to_string()).collect(),
			} ),*]
		};
	}

	Rows! {
		("Tree::Derive", "Store", "Reduce", &["Service", "Channel", "Proxy", "Schema", "Command", "Condition", "Event", "StateFamily", "Keybinding", "ExtensionPoint", "Menu"], &["Tree"]),

		("Capability::Derive", "Store", "Reduce", &["Tree"], &["Capability"]),

		("Subscription::Derive", "Store", "Reduce", &["Capability"], &["Subscription"]),

		("Position::Derive", "Store", "Reduce", &["Command", "Route", "Service", "Capability", "Channel", "Proxy", "Schema", "Machine", "StateFamily", "Event"], &["Position"]),

		("Selection::Derive", "Store", "Reduce", &["Constraint", "Composition", "Capability"], &["Selection"]),

		("Rail::Reduce", "Store", "Reduce", &["Rail", "Capability", "Composition", "Route", "Selection"], &["Rail", "Touch", "Reduction"]),

		("Manifest::Derive_From_Rails", "Store", "Reduce", &["Rail", "Capability", "Route", "Composition"], &["Manifest"]),

		("Cascade::Run", "Store", "Reduce", &["Rail", "Capability", "Composition", "Route", "Selection", "Subscription", "Manifest"], &["Rail", "Touch", "Reduction", "Manifest", "Diagnostic"]),

		("Check::Run", "Store", "Reduce", &["Rail", "Capability", "Composition", "Route", "Selection", "Subscription", "Manifest", "Feature", "Keys", "Check", "Reducer", "Requirement", "Terminal", "StateFamily", "ExtensionPoint", "Keybinding", "Menu", "Event", "Position", "Reference", "Machine", "Env", "Require", "Policy", "Decision", "Tree", "Adapter", "Candidate", "Tool", "Session", "Turn", "FactKind", "Mined", "Position"], &["Diagnostic"]),

		("Key::Collect", "Store", "Derive", &["Capability", "Composition", "Route", "Reducer", "Feature", "Check", "Requirement", "Subscription"], &["Keys", "Reduction"]),

		("Feature::Derive", "Store", "Reduce", &["Capability", "Route", "Schema"], &["Feature", "Reduction"]),

		("Rest/Scan", "Rest", "Derive", &["Source"], &["Service", "Channel", "Schema", "Proxy", "Condition", "Command"]),

		("Rest/Model", "Rest", "Derive", &["Service", "Channel", "Schema", "Proxy", "Condition", "Command"], &["Requirement", "Receipt", "Model"]),

		("Freeze::Derive", "Store", "Derive", &["Env", "Freeze"], &["Freeze"]),

		("Concept::Fold", "Store", "Derive", &["Family", "Concept"], &["Concept"]),

		("Concept::Seal", "Store", "Derive", &["Concept", "Freeze"], &["Freeze"]),

		("Connection::Derive", "Store", "Derive", &["Reducer", "Connection"], &["Connection"]),

		("S2::Reflow", "Store", "Reduce", &["S2Sequence", "S2Flow", "S2Shape"], &["S2Sequence", "S2Flow", "S2Shape"]),

		("View::Derive", "Store", "Derive", &["Family", "View"], &["View"]),

		("Column::Derive", "Store", "Derive", &["Schema", "Column"], &["Column"]),

		("Index::Derive", "Store", "Derive", &["Column", "Index"], &["Index"]),

		("Listener::Derive", "Store", "Derive", &["View", "Listener"], &["Listener"]),

		("Lock::Write", "Store", "Derive", &["Freeze", "Lock"], &["Lock"]),

		("Lock::Verify", "Store", "Reduce", &["Lock", "Freeze"], &["Lock"]),

		("Freeze::Run", "Store", "Reduce", &["Env", "Freeze", "Connection"], &["Freeze", "Lock", "Reduction"]),
	}
}

use super::*;

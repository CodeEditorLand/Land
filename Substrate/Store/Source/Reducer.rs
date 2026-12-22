//! # LibraryStore::Reducer: the registered reducers and what they read and write
//!
//! ## Contract
//!
//! - `Reducer` rows `{ ID, Element, Kind: Derive | Reduce, Reads, Writes }`
//!   MUST be the reducer registry; implementation stays in the owning Element.
//! - A reducer without an id or element MUST be refused at write.
//!
//! ## Limits
//!
//! - `Derive` reads source and writes records; `Reduce` reads records and
//!   writes state.
//! - Console, dispatcher and gates list reducers from the store, never
//!   hard-coded.

use std::{path::Path, sync::OnceLock};

pub mod Run;

Family! {

	Reducer,

	Schema: "Land.Knowledge.Reducer/dev",

	Table: Reducer,

	Title: "Reducers",

	Projection: "reducers",

	Field {
		ID: String,

		Element: String,

		/// `Derive` | `Reduce`.
		Kind: String,

		/// `` | `Init` | `Connected` | `Disconnected` | `Upgrade`.
		#[serde(default)]
		Lifecycle: String,

		Reads: Vec<String>,

		Writes: Vec<String>,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Element.is_empty() {
			return Err(String::from(
				"a reducer needs an id and an element",
			));
		}

		if !matches!(
			Each.Lifecycle.as_str(),

			"" | "Init" | "Connected" | "Disconnected" | "Upgrade"
		) {
			return Err(format!(
				"a reducer lifecycle is empty, Init, Connected, Disconnected or Upgrade (got `{}`)",

				Each.Lifecycle
			));
		}

		Ok(())
	},

	Message: "every reducer names its id, element, kind, lifecycle, reads and writes",
}

/// The reducers the kernel runs today.
macro_rules! Rows {

	($( ($Id:literal, $Element:literal, $Kind:literal, $Reads:expr, $Writes:expr) ),* $(,)?) => {
		vec![$( Type {
			ID:$Id.to_string(),

			Element:$Element.to_string(),

			Kind:$Kind.to_string(),

			Lifecycle:String::new(),

			Reads:$Reads.iter().map(|Each| Each.to_string()).collect(),

			Writes:$Writes.iter().map(|Each| Each.to_string()).collect(),
		} ),*]
	};
}

fn Defaults_Decl() -> Vec<Type> {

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

/// The reducers registered with one lifecycle (`Init`, `Connected`,
/// `Disconnected`, `Upgrade`).
pub fn With_Lifecycle(Store:&Path, Which:&str) -> Result<Vec<Type>, String> {

	Ok(Read(Store)?
		.into_iter()
		.filter(|Each| Each.Lifecycle == Which)
		.collect())
}

/// Run `ID` with `Context` as the current invocation context.
pub fn Run_In_Context(
	Store:&Path,

	ID:&str,

	Context:&Operational::Context::Type,
) -> Result<String, String> {

	Operational::Context::With(Context.clone(), || Run(Store, ID))
}

/// Run every reducer registered with one lifecycle (`Init`, `Connected`,
/// `Disconnected`, `Upgrade`) in one transaction, under the anonymous
/// context. Returns `(Reducer.ID, output)` per ran reducer.
pub fn Run_Lifecycle(
	Store:&Path,

	Which:&str,
) -> Result<Vec<(String, String)>, String> {

	Run_Lifecycle_With(Store, Which, "", "")
}

/// Dispatch the `Lifecycle: Which` reducers with the phase's context rules:
/// `Owner` is the store's own identity, `Connection` the connection id for
/// `Connected`/`Disconnected`.
pub fn Run_Lifecycle_With(
	Store:&Path,

	Which:&str,

	Owner:&str,

	Connection:&str,
) -> Result<Vec<(String, String)>, String> {

	let Rows = With_Lifecycle(Store, Which)?;

	if Rows.is_empty() {
		return Ok(Vec::new());
	}

	crate::Family::Txn(Store, || {
		let mut Ran:Vec<(String, String)> = Vec::new();

		for Each in &Rows {
			let Outcome = Operational::Context::With(
				Operational::Context::For_Lifecycle(Which, Owner, Connection),

				|| Run(Store, &Each.ID),
			)?;

			Ran.push((Each.ID.clone(), Outcome));
		}

		Ok(Ran)
	})
}

thread_local! {
	static Running:std::cell::RefCell<Vec<String>> = const {
		std::cell::RefCell::new(Vec::new())
	};
}

/// The outermost reducer currently executing (empty outside any `Run`).
pub fn Active() -> String {

	S!(Running.with(|Cell| Cell.borrow().first().cloned()) |> Default)
}

/// A reducer handler an Element registers for a reducer whose derivation
/// lives in that Element rather than in this shared crate.
pub type External = fn(&Path) -> Result<String, String>;

/// The handlers Elements registered at startup, keyed by reducer id.
static Registered:OnceLock<std::sync::Mutex<Vec<(String, External)>>> =
	OnceLock::new();

/// Register `Handler` for reducer `ID`. An Element calls this at startup so
/// `Reducer::Run` can dispatch its reducers without this crate depending on
/// the Element.
pub fn Register(ID:&str, Handler:External) {

	let Registry = Registered.get_or_init(|| std::sync::Mutex::new(Vec::new()));

	let mut Guard = match Registry.lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	match Guard.iter_mut().find(|(Known, _)| Known == ID) {
		Some(Entry) => {
			Entry.1 = Handler;
		},

		None => {
			Guard.push((ID.to_string(), Handler));
		},
	}
}

/// The handler registered for `ID`, when an Element registered one.
fn External_For(ID:&str) -> Option<External> {

	let Registry = Registered.get_or_init(|| std::sync::Mutex::new(Vec::new()));

	let Guard = match Registry.lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	Guard.iter().find(|(Known, _)| Known == ID).map(|(_, Handler)| *Handler)
}

/// Dispatch one reducer by id: the single entry point for the Console and any
/// caller. A reducer the table knows but this build does not implement is
/// refused by name, naming its Element and Kind; an id the table does not know
/// is refused too.
pub fn Run(Store:&Path, ID:&str) -> Result<String, String> {

	Run::Fn(Store, ID)
}

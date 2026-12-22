//! # Store::Reducer: the registered reducers and what they read and write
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

use bbtree::unsync::BBTreeSet;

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
	Running.with(|Cell| Cell.borrow_mut().push(ID.to_string()));

	let Outcome = Run_Inner(Store, ID);

	Running.with(|Cell| {
		Cell.borrow_mut().pop();
	});

	Outcome
}

fn Run_Inner(Store:&Path, ID:&str) -> Result<String, String> {
	// A reducer is one transaction: every `Write_Rows` inside joins it and a
	// failure (including a hook's) rolls the whole reducer back.
	crate::Family::Txn(Store, || {
		match ID {
			"Tree::Derive" => {
				let Rows = crate::Tree::Derive(Store)?;

				crate::Tree::Write(Store, &Rows)?;

				let Digest = Projective::File::Digest_Of(
					&Rows
						.iter()
						.map(|Each| {
							format!(
								"{}|{}|{}",
								Each.ID, Each.Element, Each.Services
							)
						})
						.collect::<Vec<_>>()
						.join(";"),
				);

				let Seq = crate::Reduction::Append(
					Store,
					"Tree::Derive",
					&Digest,
					&[],
				)?;

				Ok(format!(
					"derive Tree::Derive -> {} tree(s), reduction {:?}",
					Rows.len(),
					Seq
				))
			},

			"Capability::Derive" => {
				let Rows = crate::Capability::Derive(Store)?;

				crate::Capability::Write(Store, &Rows)?;

				let Digest = Projective::File::Digest_Of(
					&Rows
						.iter()
						.map(|Each| {
							format!(
								"{}|{}|{}",
								Each.ID, Each.Feature, Each.Tree
							)
						})
						.collect::<Vec<_>>()
						.join(";"),
				);

				let Seq = crate::Reduction::Append(
					Store,
					"Capability::Derive",
					&Digest,
					&[],
				)?;

				Ok(format!(
					"derive Capability::Derive -> {} capability(ies), \
					 reduction {:?}",
					Rows.len(),
					Seq
				))
			},

			"Subscription::Derive" => {
				let Capabilities = crate::Capability::Read(Store)?;

				let Rows = crate::Subscription::Derive(&Capabilities);

				crate::Subscription::Write(Store, &Rows)?;

				let Digest = Projective::File::Digest_Of(
					&Rows
						.iter()
						.map(|Each| {
							format!(
								"{}|{}|{}|{}",
								Each.ID, Each.Rail, Each.Consumer, Each.Detail
							)
						})
						.collect::<Vec<_>>()
						.join(";"),
				);

				let Seq = crate::Reduction::Append(
					Store,
					"Subscription::Derive",
					&Digest,
					&[],
				)?;

				Ok(format!(
					"derive Subscription::Derive -> {} subscription(s), \
					 reduction {:?}",
					Rows.len(),
					Seq
				))
			},

			"Position::Derive" => {
				let Rows = crate::Position::Derive(Store)?;

				crate::Position::Write(Store, &Rows)?;

				let Digest = Projective::File::Digest_Of(
					&Rows
						.iter()
						.map(|Each| {
							format!(
								"{}|{}|{}|{}",
								Each.Family,
								Each.Discovered,
								Each.Implemented,
								Each.Gap
							)
						})
						.collect::<Vec<_>>()
						.join(";"),
				);

				let Seq = crate::Reduction::Append(
					Store,
					"Position::Derive",
					&Digest,
					&[],
				)?;

				Ok(format!(
					"derive Position::Derive -> {} family(ies), reduction {:?}",
					Rows.len(),
					Seq
				))
			},

			"Selection::Derive" => {
				let Wanted = crate::Constraint::Read(Store)?
					.into_iter()
					.find(|Each| Each.ID == "Active")
					.ok_or_else(|| {
						String::from(
							"no `Active` constraint row: seed \
							 Constraint::Defaults()",
						)
					})?;

				let Compositions = crate::Composition::Read(Store)?;

				let Capabilities = crate::Capability::Read(Store)?;

				let Row = crate::Selection::Derive(
					&Wanted,
					&Compositions,
					&Capabilities,
				)?;

				crate::Selection::Write(Store, &[Row.clone()])?;

				let Digest = Operational::Seal::Digest(&[
					&Row.ID,
					&Row.Composition,
					&Row.Host,
				]);

				let Seq = crate::Reduction::Append(
					Store,
					"Selection::Derive",
					&Digest,
					&[],
				)?;

				Ok(format!(
					"reduce Selection::Derive -> {} for {}, reduction {:?}",
					Row.Composition, Row.Host, Seq
				))
			},

			"Rail::Reduce" => {
				let Active = crate::Selection::Active(Store)?;

				let Capabilities = crate::Capability::Read(Store)?;

				let Compositions = crate::Composition::Read(Store)?;

				let Routes = crate::Route::Read(Store)?;

				let Existing = S!(crate::Rail::Read(Store) |> Default);

				let (Rails, Touches) = crate::Rail::Reduce(
					&Capabilities,
					&Compositions,
					&Routes,
					&Active.Composition,
					&Existing,
				)?;

				crate::Rail::Write(Store, &Rails)?;

				crate::Rail::Write_Touches(Store, &Touches)?;

				let Rail_Parts:Vec<String> = S!(Mapped(Rails, |Each| {
					format!("{}={}", Each.ID, Each.State)
				}));

				let Digest = Projective::File::Digest_Of(&Rail_Parts.join(";"));

				let Touch_Keys:Vec<String> = S!(Mapped(Touches, |Each| {
					format!("{}#{}", Each.Rail, Each.Seq)
				}));

				let Seq = crate::Reduction::Append(
					Store,
					"Rail::Reduce",
					&Digest,
					&Touch_Keys,
				)?;

				Ok(format!(
					"reduce Rail::Reduce -> {} rail(s), {} touch(es), \
					 reduction {:?}",
					Rails.len(),
					Touches.len(),
					Seq
				))
			},

			"Manifest::Derive_From_Rails" => {
				let Capabilities = crate::Capability::Read(Store)?;

				let Compositions = crate::Composition::Read(Store)?;

				let Routes = crate::Route::Read(Store)?;

				let Manifests:Vec<crate::Manifest::Type> = Compositions
					.iter()
					.map(|One| -> Result<crate::Manifest::Type, String> {
						let (Rails, _) = crate::Rail::Reduce(
							&Capabilities,
							&Compositions,
							&Routes,
							&One.ID,
							&[],
						)?;

						Ok(crate::Manifest::Derive_From_Rails(
							One,
							&Rails,
							&Capabilities,
							&Routes,
						))
					})
					.collect::<Result<_, _>>()?;

				crate::Manifest::Write(Store, &Manifests)?;

				let Digest = Projective::File::Digest_Of(
					&Manifests
						.iter()
						.map(|Each| {
							format!(
								"{}|{}|{}",
								Each.Composition,
								Each.Included.join(","),
								Each.Forbidden.join(",")
							)
						})
						.collect::<Vec<_>>()
						.join(";"),
				);

				let Seq = crate::Reduction::Append(
					Store,
					"Manifest::Derive_From_Rails",
					&Digest,
					&[],
				)?;

				Ok(format!(
					"reduce Manifest::Derive_From_Rails -> {} manifest(s), \
					 reduction {:?}",
					Manifests.len(),
					Seq
				))
			},

			"Check::Run" => {
				let Diagnostics = crate::Check::Run::Fn(Store)?;

				let mut Diagnostic_Parts:Vec<String> =
					S!(Mapped(Diagnostics, |Each| {
						format!("{}@{}", Each.Check, Each.Subject)
					}));

				// The digest must be order-independent: a check that builds
				// its findings from a hash-keyed collection can return the same
				// set in a different order on each call, and an unsorted digest
				// then looks like a new reduction every pass so the cascade
				// never settles.
				Diagnostic_Parts.sort();

				Diagnostic_Parts.dedup();

				let Digest =
					Projective::File::Digest_Of(&Diagnostic_Parts.join(";"));

				let Seq = crate::Reduction::Append(
					Store,
					"Check::Run",
					&Digest,
					&[],
				)?;

				let mut Out = Hosted::Text::Builder::New();

				Out.Text(&format!(
					"reduce Check::Run -> {} diagnostic(s), reduction {:?}",
					Diagnostics.len(),
					Seq
				));

				for Each in &Diagnostics {
					Out.Text(&format!(
						"\n{}[{}]: {} at {}",
						Each.Severity.to_lowercase(),
						Each.Check,
						Each.Message,
						Each.Subject
					));
				}

				Ok(Out.Finish())
			},

			"Key::Collect" => {
				let Rows = crate::Key::Collect(Store)?;

				crate::Key::Write(Store, &Rows)?;

				let Families:BBTreeSet<&str> =
					Rows.iter().map(|Each| Each.Family.as_str()).collect();

				let Digest = Projective::File::Digest_Of(
					&Rows
						.iter()
						.map(|Each| Each.Key())
						.collect::<Vec<_>>()
						.join(";"),
				);

				let Seq = crate::Reduction::Append(
					Store,
					"Key::Collect",
					&Digest,
					&[],
				)?;

				Ok(format!(
					"derive Key::Collect -> {} key(s) in {} families, \
					 reduction {:?}",
					Rows.len(),
					Families.len(),
					Seq
				))
			},

			"Feature::Derive" => {
				let Rows = crate::Feature::Derive(Store)?;

				crate::Feature::Write(Store, &Rows)?;

				let Holes:Vec<&str> = S!(
					Rows
						|> Iterate
						|> Filtered(|Each| Each.Type.is_empty())
						|> Map(|Each| Each.ID.as_str())
						|> Collect
				);

				let Digest = Projective::File::Digest_Of(
					&Rows
						.iter()
						.map(|Each| {
							format!(
								"{}|{}|{}",
								Each.ID, Each.Element, Each.Type
							)
						})
						.collect::<Vec<_>>()
						.join(";"),
				);

				let Seq = crate::Reduction::Append(
					Store,
					"Feature::Derive",
					&Digest,
					&[],
				)?;

				Ok(format!(
					"derive Feature::Derive -> {} feature(s), {} hole(s) \
					 [{}], reduction {:?}",
					Rows.len(),
					Holes.len(),
					Holes.join(", "),
					Seq
				))
			},

			"Cascade::Run" => {
				let Steps = crate::Cascade::Run::Fn(Store)?;

				if Steps.is_empty() {
					Ok(String::from(
						"reduce Cascade::Run -> at fixed point (no new \
						 reductions)",
					))
				} else {
					Ok(format!(
						"reduce Cascade::Run -> {} step(s): {}",
						Steps.len(),
						Steps.join(", ")
					))
				}
			},

			"Freeze::Derive" => {
				let Rows = crate::Freeze::Derive(Store)?;

				let Count = crate::Freeze::Write(Store, &Rows)?;

				Ok(format!("derive Freeze::Derive -> {Count} freeze(s)"))
			},

			"Concept::Fold" => {
				let Rows = crate::Concept::Fold(Store)?;

				let Count = crate::Concept::Write(Store, &Rows)?;

				Ok(format!("derive Concept::Fold -> {Count} concept(s)"))
			},

			"Concept::Seal" => {
				let Row = crate::Concept::Seal(Store)?;

				crate::Freeze::Write(Store, &[Row])?;

				Ok(String::from("derive Concept::Seal -> 1 concept freeze"))
			},

			"Connection::Derive" => {
				let Rows = crate::Connection::Derive(Store)?;

				let Count = crate::Connection::Write(Store, &Rows)?;

				Ok(format!(
					"derive Connection::Derive -> {Count} connection(s)"
				))
			},

			"View::Derive" => {
				let Rows = crate::View::Derive(Store)?;

				let Count = crate::View::Write(Store, &Rows)?;

				Ok(format!("derive View::Derive -> {Count} view(s)"))
			},

			"Column::Derive" => {
				let Rows = crate::Column::Derive(Store)?;

				let Count = crate::Column::Write(Store, &Rows)?;

				Ok(format!("derive Column::Derive -> {Count} column(s)"))
			},

			"Index::Derive" => {
				let Rows = crate::Index::Derive(Store)?;

				let Count = crate::Index::Write(Store, &Rows)?;

				Ok(format!("derive Index::Derive -> {Count} index(es)"))
			},

			"Listener::Derive" => {
				let Rows = crate::Listener::Derive(Store)?;

				let Count = crate::Listener::Write(Store, &Rows)?;

				Ok(format!("derive Listener::Derive -> {Count} listener(s)"))
			},

			"Lock::Write" => {
				let Rows = crate::Lock::Seal(Store)?;

				let Count = crate::Lock::Write(Store, &Rows)?;

				Ok(format!("derive Lock::Write -> {Count} lock(s)"))
			},

			"Lock::Verify" => {
				crate::Lock::Verify(Store)?;

				let Count = crate::Lock::Read(Store)?.len();

				Ok(format!("reduce Lock::Verify -> {Count} lock(s) verified"))
			},

			"S2::Reflow" => {
				let Sequences = crate::S2::Sequence::Read(Store)?;

				let Flows = crate::S2::Flow::Read(Store)?;

				let Shapes = crate::S2::Shape::Read(Store)?;

				let Outcome =
					crate::S2::Reflow::All(&Sequences, &Flows, &Shapes);

				crate::S2::Sequence::Write(Store, &Outcome.Sequences)?;

				crate::S2::Flow::Write(Store, &Outcome.Flows)?;

				crate::S2::Shape::Write(Store, &Outcome.Shapes)?;

				Ok(format!(
					"reduce S2::Reflow -> {} row(s) changed",
					Outcome.Changed
				))
			},

			"Freeze::Run" => {
				// One transaction for the whole pipeline: the lock is sealed
				// against the freezes this run derived (nested `Txn` joins the
				// active transaction), and a failed verify rolls every stage
				// back.
				let Steps = crate::Family::Txn(
					Store,
					|| -> Result<Vec<String>, String> {
						let mut Out:Vec<String> = Vec::new();

						for ID in
							["Freeze::Derive", "Lock::Write", "Lock::Verify"]
						{
							Out.push(crate::Reducer::Run(Store, ID)?);
						}

						Ok(Out)
					},
				)?;

				let Locks = crate::Lock::Read(Store)?;

				let Digest = Projective::File::Digest_Of(
					&Locks
						.iter()
						.map(|Each| {
							format!(
								"{}|{}|{}",
								Each.ID, Each.Count, Each.Digest
							)
						})
						.collect::<Vec<_>>()
						.join(";"),
				);

				let Seq = crate::Reduction::Append(
					Store,
					"Freeze::Run",
					&Digest,
					&[],
				)?;

				Ok(format!(
					"reduce Freeze::Run -> {} lock(s), reduction {:?}: {}",
					Locks.len(),
					Seq,
					Steps.join("; ")
				))
			},

			Other => {
				if let Some(Handler) = External_For(Other) {
					return Handler(Store);
				}

				let Rows = S!(Read(Store) |> Default);

				match Rows.iter().find(|Each| Each.ID == Other) {
					Some(One) => {
						Err(format!(
							"reducer `{Other}` is registered ({}, {}) but no \
							 dispatcher implements it in this build",
							One.Element, One.Kind
						))
					},

					None => {
						Err(format!(
							"unknown reducer `{Other}` (try `reducers`)"
						))
					},
				}
			},
		}
	})
}

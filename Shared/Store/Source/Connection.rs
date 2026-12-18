//! # Store::Connection: declared edges between reducers
//!
//! ## What this is
//!
//! `Connection` rows: `{ Id, From, To, Kind, Order }` - one record per
//! declared reducer-to-reducer edge. `Kind` is `Compose` (From calls To in the
//! same transaction), `After` or `Before` (sequencing relative to From), or
//! `Order` (a derived ordering edge folded from the reducer graph: it carries
//! no dispatch, the cascade already orders by `Reads`/`Writes`).
//! `Edges(Store, From)` returns the outgoing edges ordered by `Order` then
//! `Id`.
//!
//! ## Why it exists
//!
//! A reducer calling another reducer is code-level composition and needs no
//! row; but a pipeline that must be inspected, generated or replayed (the
//! `Procedure` hook sequences, the `Cascade` order) needs the link to be data.
//! `Hook` is table -> reducer, `Schedule` is time -> reducer, `Connection` is
//! reducer -> reducer. The edges are written by `Connection::Write` (or a
//! `Connection::Derive` reducer) and read by `Cascade`, checks and the REPL.
//!
//! ## What it refuses
//!
//! - A connection without an id, a source or a target: refused at write.
//! - A kind other than `Compose` / `After` / `Before` / `Order`: refused at
//!   write.
//! - A self-edge (`From == To`): refused at write.

Family! {

	Connection,

	Schema: "Land.Knowledge.Connection/dev",

	Table: Connection,

	Title: "Connections",

	Projection: "connections",

	Keys: Summary,

	Fields {
		/// The edge id (`From->To/Kind`).
		Id: String,

		/// The reducer that runs first (the caller for `Compose`).
		From: String,

		/// The reducer that runs next (the callee for `Compose`).
		To: String,

		/// `Compose` | `After` | `Before`.
		Kind: String,

		/// The order among edges of the same `From` and `Kind`.
		Order: u32,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.From.is_empty() || Each.To.is_empty() {
			return Err(String::from(
				"a connection needs an id, a source reducer and a target reducer",
			));
		}

		if Each.From == Each.To {
			return Err(format!(
				"connection `{}` points a reducer at itself",

				Each.Id
			));
		}

		if !matches!(
			Each.Kind.as_str(),

			"Compose" | "After" | "Before" | "Order"
		) {
			return Err(format!(
				"a connection kind is Compose, After, Before or Order (got `{}`)",

				Each.Kind
			));
		}

		Ok(())
	},

	Message: "every connection names its id, source, target, kind and order",
}

/// The declared reducer-to-reducer edges of the freezer pipeline.
///
/// `Freeze::Run` composes the three stages in one transaction: derive the
/// variant's constants, seal the lock, verify the seal. The edges are data so
/// the pipeline is inspectable, replayable and gated by
/// `Every_Connection_Names_A_Reducer` and `Connection_Acyclic`.
fn Defaults_Decl() -> Vec<Type> {
	vec![
		Type {
			Id:String::from("Freeze::Run/Freeze::Derive"),

			From:String::from("Freeze::Run"),

			To:String::from("Freeze::Derive"),

			Kind:String::from("Compose"),

			Order:1,
		},
		Type {
			Id:String::from("Freeze::Run/Lock::Write"),

			From:String::from("Freeze::Run"),

			To:String::from("Lock::Write"),

			Kind:String::from("Compose"),

			Order:2,
		},
		Type {
			Id:String::from("Freeze::Run/Lock::Verify"),

			From:String::from("Freeze::Run"),

			To:String::from("Lock::Verify"),

			Kind:String::from("Compose"),

			Order:3,
		},
	]
}

/// The outgoing edges of one reducer, ordered by `Order` then `Id`.
pub fn Edges(Store:&std::path::Path, From:&str) -> Result<Vec<Type>, String> {
	Ok(crate::Family::Select(
		Read(Store)?,
		|Each| Each.From == From,
		|Each| (Each.Order, Each.Id.clone()),
	))
}

/// The outgoing edges of one reducer of one kind (`Compose`, `After`,
/// `Before`), ordered by `Order` then `Id`.
pub fn Of_Kind(
	Store:&std::path::Path,

	From:&str,

	Kind:&str,
) -> Result<Vec<Type>, String> {
	Ok(Edges(Store, From)?
		.into_iter()
		.filter(|Each| Each.Kind == Kind)
		.collect())
}

/// Follow the outgoing `Compose` and `After` edges of `From`: each `To` runs
/// through `Reducer::Run` in `Order` inside one transaction, so a failing edge
/// rolls the whole unit back. `Before` edges are returned by `Of_Kind` for a
/// dispatcher to run before `From`.
pub fn Follow(
	Store:&std::path::Path,

	From:&str,
) -> Result<Vec<(String, String)>, String> {
	let Outgoing:Vec<Type> = Edges(Store, From)?
		.into_iter()
		.filter(|Each| Each.Kind == "Compose" || Each.Kind == "After")
		.collect();

	if Outgoing.is_empty() {
		return Ok(Vec::new());
	}

	crate::Family::Txn(Store, || {
		let mut Ran:Vec<(String, String)> = Vec::new();

		for Each in &Outgoing {
			let Outcome = crate::Reducer::Run(Store, &Each.To)?;

			Ran.push((Each.Id.clone(), Outcome));
		}

		Ok(Ran)
	})
}

/// Fold the Reducer graph into Connection rows: for every reducer `A` and
/// reducer `B` whose `Reads` include a table `A` writes, add `A->B`
/// (`After`, order 0) unless an edge with the same `From`/`To` exists. Only
/// forward edges in the cascade order (then the declaration order) are
/// emitted, so the derived graph is acyclic. Existing rows win; the result is
/// sorted by `Id`.
pub fn Derive(Store:&std::path::Path) -> Result<Vec<Type>, String> {
	let Stored = crate::Reducer::Read(Store)?;

	let Reducers =
		if Stored.is_empty() { crate::Reducer::Defaults() } else { Stored };

	let Defaults = crate::Reducer::Defaults();

	let Cascade = crate::Cascade::Order(Store).unwrap_or_default();

	let Rank = |Id:&str| -> usize {
		match Cascade.iter().position(|Each| Each == Id) {
			Some(At) => At,

			None => {
				Cascade.len()
					+ Defaults
						.iter()
						.position(|Each| Each.Id == Id)
						.unwrap_or(usize::MAX / 2)
			},
		}
	};

	let mut Out:Vec<Type> = Read(Store)?;

	for A in &Reducers {
		for B in &Reducers {
			if A.Id == B.Id {
				continue;
			}

			if Rank(&A.Id) >= Rank(&B.Id) {
				continue;
			}

			let Overlap = A.Writes.iter().any(|Write| B.Reads.contains(Write));

			if !Overlap {
				continue;
			}

			if Out.iter().any(|Each| Each.From == A.Id && Each.To == B.Id) {
				continue;
			}

			Out.push(Type {
				Id:format!("{}->{}", A.Id, B.Id),
				From:A.Id.clone(),
				To:B.Id.clone(),
				Kind:String::from("Order"),
				Order:0,
			});
		}
	}

	crate::Family::Sort_By(&mut Out, |Each| Each.Id.clone());

	Ok(Out)
}

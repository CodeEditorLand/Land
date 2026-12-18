//! # Store::Connection: declared edges between reducers
//!
//! ## What this is
//!
//! `Connection` rows: `{ Id, From, To, Kind, Order }` - one record per
//! declared reducer-to-reducer edge. `Kind` is `Compose` (From calls To in the
//! same transaction), `After` or `Before` (sequencing relative to From).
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
//! - A kind other than `Compose` / `After` / `Before`: refused at write.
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

		if !matches!(Each.Kind.as_str(), "Compose" | "After" | "Before") {
			return Err(format!(
				"a connection kind is Compose, After or Before (got `{}`)",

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
	let mut Out:Vec<Type> =
		Read(Store)?.into_iter().filter(|Each| Each.From == From).collect();

	Out.sort_by(|A, B| (A.Order, &A.Id).cmp(&(B.Order, &B.Id)));

	Ok(Out)
}

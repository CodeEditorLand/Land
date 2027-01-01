//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `CLIVerbEnum`: the closed set of store verbs, one variant per command
//!   spelling (`Publish`, `Ask`, `Poll`, `Services`, `Channels`, `Changes`,
//!   `Machines`, `Plans`, `PlanShow`, `Hosts`, `Consumers`, `Consumer`,
//!   `Surface`, `Reach`, `Steps`, `Schema`, `Boundary`, `Host`, `Routes`,
//!   `Rails`, `Project`, `Select`, `Defaults`, `Subscriptions`, `Touches`,
//!   `Manifests`, `Composition`, `Verify`, `Keys`, `Checks`, `Reducers`,
//!   `Freeze`, `Concepts`, `Fanout`, `Columns`, `Listeners`, `Refresh`,
//!   `Migrate`, `Check`, `Eval`, `Route`, `Plan`, `Machine`, `Advance`,
//!   `Change`, `Land`, `Normalise`, `Compact`, `Collect`, `Repair`, `Audit`).
//! - `MUST` write out every command spelling with `#[command(name = "...")]`
//!   and every long flag with `#[arg(long = "...")]` (mechanism: explicit
//!   attributes; no `rename_all`).
//! - `MUST` match this enum exhaustively in `CLI::Run::Fn` (mechanism: `match`
//!   without a wildcard).
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line (mechanism: explicit `#[command(name = "...")]`).
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Run::Fn` matches this enum
//!   and the `CLI::Run` modules own the work.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

/// The store verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum CLIVerbEnum {
	/// Declare one artefact: digest the address and write the record
	#[command(name = "Publish")]
	Publish {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// The Element that produced the artefact
		#[arg(long = "Element", alias = "element")]
		Element: String,

		/// What kind of artefact: Tree, Pages, File, Sidecar
		#[arg(long = "Kind", alias = "kind")]
		Kind: String,

		/// The tree-relative address of the artefact
		#[arg(long = "At", alias = "at")]
		At: String,

		/// The product variant, or empty for all of them
		#[arg(long = "Variant", default_value = "", alias = "variant")]
		Variant: String,
	},

	/// List what the store holds
	#[command(name = "Ask")]
	Ask {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// Poll the store for the named artefacts
	#[command(name = "Poll")]
	Poll {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// Each needed artefact as `From/Kind[/Variant]`; repeatable
		#[arg(
			long = "Need",
			value_delimiter = ',',
			required = true,
			alias = "need"
		)]
		Need: Vec<String>,
	},

	/// List the service rows
	#[command(name = "Services")]
	Services {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// List the channel rows
	#[command(name = "Channels")]
	Channels {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// Only this channel id
		#[arg(long = "Filter", alias = "filter")]
		Filter: Option<String>,
	},

	/// List the change records
	#[command(name = "Changes")]
	Changes {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// List the machine transitions
	#[command(name = "Machines")]
	Machines {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// List the plan rows
	#[command(name = "Plans")]
	Plans {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// Print one plan row
	#[command(name = "PlanShow")]
	PlanShow {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// The plan id
		#[arg(long = "ID", alias = "id")]
		ID: String,
	},

	/// List the host adapters
	#[command(name = "Hosts")]
	Hosts {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// List the consumer rows
	#[command(name = "Consumers")]
	Consumers {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// Only this context
		#[arg(long = "Context", alias = "context")]
		Context: Option<String>,
	},

	/// Print the consumer rows of one service
	#[command(name = "Consumer")]
	Consumer {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// The service row key (`ID@Module`)
		#[arg(long = "Service", alias = "service")]
		Service: String,
	},

	/// List the node-declared services joined with their consumer counts
	#[command(name = "Surface")]
	Surface {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// List the channel to service reach pairs
	#[command(name = "Reach")]
	Reach {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// Only pairs whose service or channel contains this text
		#[arg(long = "Filter", alias = "filter")]
		Filter: Option<String>,
	},

	/// List the procedure steps
	#[command(name = "Steps")]
	Steps {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// Only this procedure or step id prefix
		#[arg(long = "Procedure", alias = "procedure")]
		Procedure: Option<String>,
	},

	/// Print the schema rows
	#[command(name = "Schema")]
	Schema {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// Only rows whose name or id contains this text
		#[arg(long = "Filter", alias = "filter")]
		Filter: Option<String>,
	},

	/// Print the boundary rows
	#[command(name = "Boundary")]
	Boundary {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// `noschema`, `channels`, or a service name fragment
		#[arg(long = "Filter", alias = "filter")]
		Filter: Option<String>,
	},

	/// Print one host adapter and its entries as JSON
	#[command(name = "Host")]
	Host {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// The host id
		#[arg(long = "ID", alias = "id")]
		ID: String,
	},

	/// List the route rows
	#[command(name = "Routes")]
	Routes {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// Reduce the rails for the active selection
	#[command(name = "Rails")]
	Rails {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// Project one Element's model into a directory
	#[command(name = "Project")]
	Project {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// The Element to project
		#[arg(long = "Element", alias = "element")]
		Element: String,

		/// The directory the projections are written into
		#[arg(long = "Dir", alias = "dir")]
		Dir: String,
	},

	/// Select one composition as active and reduce its rails
	#[command(name = "Select")]
	Select {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// The composition id
		#[arg(long = "Composition", alias = "composition")]
		Composition: String,
	},

	/// Seed the authored default rows into an empty store
	#[command(name = "Defaults")]
	Defaults {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// List the subscription rows
	#[command(name = "Subscriptions")]
	Subscriptions {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// List the rail touches
	#[command(name = "Touches")]
	Touches {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// List the manifest rows
	#[command(name = "Manifests")]
	Manifests {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// Emit one composition crate
	#[command(name = "Composition")]
	Composition {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// The composition id
		#[arg(long = "ID", alias = "id")]
		ID: String,

		/// Where the crate is written (required)
		#[arg(long = "Out", alias = "out")]
		Out: String,
	},

	/// Verify a composition against a binary
	#[command(name = "Verify")]
	Verify {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// The composition id
		#[arg(long = "Composition", alias = "composition")]
		Composition: String,

		/// The binary to verify
		#[arg(long = "Binary", alias = "binary")]
		Binary: String,
	},

	/// List the key rows
	#[command(name = "Keys")]
	Keys {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// Only this family
		#[arg(long = "Family", alias = "family")]
		Family: Option<String>,
	},

	/// Write the default check rows
	#[command(name = "Checks")]
	Checks {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// Write the default reducer rows
	#[command(name = "Reducers")]
	Reducers {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// Run the freeze reducers
	#[command(name = "Freeze")]
	Freeze {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// Run the concept reducers
	#[command(name = "Concepts")]
	Concepts {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// Print the last fanout plan
	#[command(name = "Fanout")]
	Fanout {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// List the column rows
	#[command(name = "Columns")]
	Columns {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// Only this table
		#[arg(long = "Table", alias = "table")]
		Table: Option<String>,
	},

	/// List the listeners and the update batch after a sequence
	#[command(name = "Listeners")]
	Listeners {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// Only updates after this sequence number
		#[arg(long = "After", alias = "after")]
		After: Option<u64>,
	},

	/// Refresh one view
	#[command(name = "Refresh")]
	Refresh {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// The view to refresh
		#[arg(long = "View", alias = "view")]
		View: String,
	},

	/// Apply one migration
	#[command(name = "Migrate")]
	Migrate {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// The projection to migrate
		#[arg(long = "Projection", alias = "projection")]
		Projection: String,

		/// The declared state
		#[arg(long = "Declared", alias = "declared")]
		Declared: String,

		/// The change to apply
		#[arg(long = "Change", alias = "change")]
		Change: String,
	},

	/// Run the store checks
	#[command(name = "Check")]
	Check {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// Evaluate one key to its value
	#[command(name = "Eval")]
	Eval {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// The key to evaluate
		#[arg(long = "Key", alias = "key")]
		Key: String,
	},

	/// Write the default route rows
	#[command(name = "Route")]
	Route {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// Ingest one plan file
	#[command(name = "Plan")]
	Plan {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// The plan id
		#[arg(long = "ID", alias = "id")]
		ID: String,

		/// The plan file to read
		#[arg(long = "File", alias = "file")]
		File: String,

		/// The plan revision
		#[arg(long = "Revision", alias = "revision")]
		Revision: String,

		/// The derivation, or `ingest`
		#[arg(
			long = "Derivation",
			default_value = "ingest",
			alias = "derivation"
		)]
		Derivation: String,
	},

	/// Write the default machine transitions
	#[command(name = "Machine")]
	Machine {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// Advance one machine by one event
	#[command(name = "Advance")]
	Advance {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// The machine name
		#[arg(long = "Machine", alias = "machine")]
		Machine: String,

		/// The from state
		#[arg(long = "From", alias = "from")]
		From: String,

		/// The event
		#[arg(long = "Event", alias = "event")]
		Event: String,
	},

	/// Record one change row
	#[command(name = "Change")]
	Change {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// The changed path
		#[arg(long = "Path", alias = "path")]
		Path: String,

		/// The digest before
		#[arg(long = "Before", alias = "before")]
		Before: String,

		/// The digest after
		#[arg(long = "After", alias = "after")]
		After: String,

		/// The predicate that was checked
		#[arg(long = "Predicate", alias = "predicate")]
		Predicate: String,

		/// The gate that was checked
		#[arg(long = "Gate", alias = "gate")]
		Gate: String,

		/// The verdict
		#[arg(long = "Verdict", alias = "verdict")]
		Verdict: String,

		/// The tree-relative address of the change
		#[arg(long = "At", alias = "at")]
		At: String,
	},

	/// Record one landed change row
	#[command(name = "Land")]
	Land {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,

		/// The Land root
		#[arg(long = "Root", alias = "root")]
		Root: String,

		/// The landed path
		#[arg(long = "Path", alias = "path")]
		Path: String,

		/// The digest before
		#[arg(long = "Before", alias = "before")]
		Before: String,

		/// The predicate that was checked
		#[arg(long = "Predicate", alias = "predicate")]
		Predicate: String,

		/// The gate that was checked
		#[arg(long = "Gate", alias = "gate")]
		Gate: String,

		/// The verdict
		#[arg(long = "Verdict", alias = "verdict")]
		Verdict: String,

		/// The tree-relative address of the change
		#[arg(long = "At", alias = "at")]
		At: String,
	},

	/// Rewrite every change record in one normalised shape
	#[command(name = "Normalise")]
	Normalise {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// Compact the store file and reclaim free pages
	#[command(name = "Compact")]
	Compact {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// Remove orphan derived metadata and retired derived tables
	#[command(name = "Collect")]
	Collect {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// Verify the store file and re-seal derived metadata from rows
	#[command(name = "Repair")]
	Repair {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},

	/// Report derived schema, digest and orphan issues without writing
	#[command(name = "Audit")]
	Audit {
		/// The store path
		#[arg(long = "Store", alias = "store")]
		Store: String,
	},
}

use clap::Subcommand;

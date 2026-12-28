//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<(), String>`: dispatch each parsed verb
//!   to the helper that owns it; `None` is refused because every verb names a
//!   store (mechanism: exhaustive `match` over `CLI::Verb::Enum`).
//! - `MUST` cover every `CLI::Verb::Enum` variant with a named arm.
//! - Refuses an absent verb by returning a message; `Main` prints it as `Error:
//!   <cause>` and exits 1.
//!
//! ## Limits
//!
//! - Rust Elements call `LibraryStore::Runtime::Action::Publish::Fn`
//!   in-process; this binary serves shell-driven Elements.
//! - The per-verb helpers below still read an argv-shaped `Arguments` slice
//!   built by `Fn` from the typed `CLI::Verb` fields.
//!
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.
//!
//! ## Leaves
//!
//! - `Advance`, `Ask`, `Boundary_Show`, `Change`, `Changes`, `Channels`,
//!   `Check`, `Checks`, `Columns`, `Composition`, `Concepts`, `Consumer_Show`,
//!   `Consumers`, `Defaults`, `Eval`, `Fanout`, `Freeze`, `Host`, `Hosts`,
//!   `Key`, `Land`, `Listeners`, `Machine`, `Machines`, `Manifests`, `Migrate`,
//!   `Normalise`, `Plan`, `Plan_Show`, `Plans`, `Poll`, `Project`, `Publish`,
//!   `Rails`, `Reach`, `Reducers`, `Refresh`, `Route`, `Routes`, `Schema_Show`,
//!   `Select`, `Services`, `Steps`, `Store_Path`, `Subscriptions`, `Surface`,
//!   `Touches`, `Unwrap`, `Usage`, `Verify`, `Compact`, `Collect`, `Repair`,
//!   `Audit` (`Fn`).

pub mod Query;

pub mod Inspect;

pub mod Table;

pub mod Lifecycle;

pub mod Action;

/// Dispatch one parsed verb to the helper that owns it.
///
/// # Errors
///
/// Returns a message when no verb was given.
pub fn Fn(Verb:Option<Enum>) -> Result<(), String> {

	macro_rules! Args {
		($($Word:expr),+ $(,)?) => {
			vec![$(String::from($Word)),+]
		};
	}

	match Verb {
		Some(Enum::Publish { Store, Element, Kind, At, Variant }) => {
			Action::Publish::Fn(&Args!(
				"publish", Store, Element, Kind, At, Variant
			));
		},

		Some(Enum::Ask { Store }) => Query::Ask::Fn(&Args!("ask", Store)),

		Some(Enum::Poll { Store, Need }) => {
			let mut Arguments = Args!("poll", Store);

			Arguments.extend(Need);

			Action::Poll::Fn(&Arguments);
		},

		Some(Enum::Services { Store }) => {
			Inspect::Services::Fn(&Args!("services", Store))
		},

		Some(Enum::Channels { Store, Filter }) => {
			let mut Arguments = Args!("channels", Store);

			if let Some(Filter) = Filter {
				Arguments.push(Filter);
			}

			Query::Channels::Fn(&Arguments);
		},

		Some(Enum::Changes { Store }) => {
			Query::Changes::Fn(&Args!("changes", Store))
		},

		Some(Enum::Machines { Store }) => {
			Table::Machines::Fn(&Args!("machines", Store))
		},

		Some(Enum::Plans { Store }) => Table::Plans::Fn(&Args!("plans", Store)),

		Some(Enum::PlanShow { Store, ID }) => {
			Table::Plan_Show::Fn(&Args!("plan-show", Store, ID))
		},

		Some(Enum::Hosts { Store }) => {
			Inspect::Hosts::Fn(&Args!("hosts", Store))
		},

		Some(Enum::Consumers { Store, Context }) => {
			let mut Arguments = Args!("consumers", Store);

			if let Some(Context) = Context {
				Arguments.push(Context);
			}

			Query::Consumers::Fn(&Arguments);
		},

		Some(Enum::Consumer { Store, Service }) => {
			Query::Consumer_Show::Fn(&Args!("consumer", Store, Service))
		},

		Some(Enum::Surface { Store }) => {
			Inspect::Surface::Fn(&Args!("surface", Store))
		},

		Some(Enum::Reach { Store, Filter }) => {
			let mut Arguments = Args!("reach", Store);

			if let Some(Filter) = Filter {
				Arguments.push(Filter);
			}

			Action::Reach::Fn(&Arguments);
		},

		Some(Enum::Steps { Store, Procedure }) => {
			let mut Arguments = Args!("steps", Store);

			if let Some(Procedure) = Procedure {
				Arguments.push(Procedure);
			}

			Inspect::Steps::Fn(&Arguments);
		},

		Some(Enum::Schema { Store, Filter }) => {
			let mut Arguments = Args!("schema", Store);

			if let Some(Filter) = Filter {
				Arguments.push(Filter);
			}

			Inspect::Schema_Show::Fn(&Arguments);
		},

		Some(Enum::Boundary { Store, Filter }) => {
			let mut Arguments = Args!("boundary", Store);

			if let Some(Filter) = Filter {
				Arguments.push(Filter);
			}

			Action::Boundary_Show::Fn(&Arguments);
		},

		Some(Enum::Host { Store, ID }) => {
			Inspect::Host::Fn(&Args!("host", Store, ID))
		},

		Some(Enum::Routes { Store }) => {
			Table::Routes::Fn(&Args!("routes", Store))
		},

		Some(Enum::Rails { Store }) => Table::Rails::Fn(&Args!("rails", Store)),

		Some(Enum::Project { Store, Element, Dir }) => {
			Action::Project::Fn(&Args!("project", Store, Element, Dir))
		},

		Some(Enum::Select { Store, Composition }) => {
			Lifecycle::Select::Fn(&Args!("select", Store, Composition))
		},

		Some(Enum::Defaults { Store }) => {
			Lifecycle::Defaults::Fn(&Args!("defaults", Store))
		},

		Some(Enum::Subscriptions { Store }) => {
			Inspect::Subscriptions::Fn(&Args!("subscriptions", Store))
		},

		Some(Enum::Touches { Store }) => {
			Inspect::Touches::Fn(&Args!("touches", Store))
		},

		Some(Enum::Manifests { Store }) => {
			Table::Manifests::Fn(&Args!("manifests", Store))
		},

		Some(Enum::Composition { Store, ID, Out }) => {
			let mut Arguments = Args!("composition", Store, ID);

			if let Some(Out) = Out {
				Arguments.push(Out);
			}

			Query::Composition::Fn(&Arguments);
		},

		Some(Enum::Verify { Store, Composition, Binary }) => {
			Action::Verify::Fn(&Args!("verify", Store, Composition, Binary))
		},

		Some(Enum::Keys { Store, Family }) => {
			let mut Arguments = Args!("keys", Store);

			if let Some(Family) = Family {
				Arguments.push(Family);
			}

			Inspect::Key::Fn(&Arguments);
		},

		Some(Enum::Checks { Store }) => {
			Query::Checks::Fn(&Args!("checks", Store))
		},

		Some(Enum::Reducers { Store }) => {
			Table::Reducers::Fn(&Args!("reducers", Store))
		},

		Some(Enum::Freeze { Store }) => {
			Table::Freeze::Fn(&Args!("freeze", Store))
		},

		Some(Enum::Concepts { Store }) => {
			Query::Concepts::Fn(&Args!("concepts", Store))
		},

		Some(Enum::Fanout { Store }) => {
			Table::Fanout::Fn(&Args!("fanout", Store))
		},

		Some(Enum::Columns { Store, Table }) => {
			let mut Arguments = Args!("columns", Store);

			if let Some(Table) = Table {
				Arguments.push(Table);
			}

			Query::Columns::Fn(&Arguments);
		},

		Some(Enum::Listeners { Store, After }) => {
			let mut Arguments = Args!("listeners", Store);

			if let Some(After) = After {
				Arguments.push(After.to_string());
			}

			Inspect::Listeners::Fn(&Arguments);
		},

		Some(Enum::Refresh { Store, View }) => {
			Lifecycle::Refresh::Fn(&Args!("refresh", Store, View))
		},

		Some(Enum::Migrate { Store, Projection, Declared, Change }) => {
			Lifecycle::Migrate::Fn(&Args!(
				"migrate", Store, Projection, Declared, Change
			))
		},

		Some(Enum::Check { Store }) => {
			Action::Check::Fn(&Args!("check", Store))
		},

		Some(Enum::Eval { Store, Key }) => {
			Query::Eval::Fn(&Args!("eval", Store, Key))
		},

		Some(Enum::Route { Store }) => Table::Route::Fn(&Args!("route", Store)),

		Some(Enum::Plan { Store, ID, File, Revision, Derivation }) => {
			Table::Plan::Fn(&Args!(
				"plan", Store, ID, File, Revision, Derivation
			))
		},

		Some(Enum::Machine { Store }) => {
			Action::Machine::Fn(&Args!("machine", Store))
		},

		Some(Enum::Advance { Store, Machine, From, Event }) => {
			Action::Advance::Fn(&Args!("advance", Store, Machine, From, Event))
		},

		Some(Enum::Change {
			Store,
			Path,
			Before,
			After,
			Predicate,
			Gate,
			Verdict,
			At,
		}) => {
			Lifecycle::Change::Fn(&Args!(
				"change", Store, Path, Before, After, Predicate, Gate, Verdict,

				At
			))
		},

		Some(Enum::Land {
			Store,
			Root,
			Path,
			Before,
			Predicate,
			Gate,
			Verdict,
			At,
		}) => {
			Lifecycle::Land::Fn(&Args!(
				"land", Store, Root, Path, Before, Predicate, Gate, Verdict, At
			))
		},

		Some(Enum::Normalise { Store }) => {
			Lifecycle::Normalise::Fn(&Args!("normalise", Store))
		},

		Some(Enum::Compact { Store }) => {
			Lifecycle::Compact::Fn(&Args!("compact", Store))
		},

		Some(Enum::Collect { Store }) => {
			Lifecycle::Collect::Fn(&Args!("collect", Store))
		},

		Some(Enum::Repair { Store }) => {
			Lifecycle::Repair::Fn(&Args!("repair", Store))
		},

		Some(Enum::Audit { Store }) => {
			Lifecycle::Audit::Fn(&Args!("audit", Store))
		},

		None => {
			return Err(String::from(
				"Store needs a verb; run `Store --help` for the list",
			));
		},
	}

	Ok(())
}

use crate::Runtime::CLI::Verb::Enum;

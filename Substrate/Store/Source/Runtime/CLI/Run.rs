//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<(), String>`: dispatch each parsed verb
//!   to the helper that owns it; `None` is refused because every verb names a
//!   store (mechanism: exhaustive `match` over `CLI::Verb::CLIVerbEnum`).
//! - `MUST` cover every `CLI::Verb::CLIVerbEnum` variant with a named arm.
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
//! Because: an exhaustive `match` over `CLI::Verb::CLIVerbEnum` means a new
//! verb cannot be parsed and then silently ignored.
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
pub fn Fn(Verb: Option<CLIVerbEnum>) -> Result<(), String> {
	macro_rules! Args {
		($($Word:expr),+ $(,)?) => {
			vec![$(String::from($Word)),+]
		};
	}

	match Verb {
		Some(CLIVerbEnum::Publish { Store, Element, Kind, At, Variant }) => {
			Action::Publish::Fn(&Args!(
				"publish", Store, Element, Kind, At, Variant
			));
		},

		Some(CLIVerbEnum::Ask { Store }) => {
			Query::Ask::Fn(&Args!("ask", Store))
		},

		Some(CLIVerbEnum::Poll { Store, Need }) => {
			let mut Arguments = Args!("poll", Store);

			Arguments.extend(Need);

			Action::Poll::Fn(&Arguments);
		},

		Some(CLIVerbEnum::Services { Store }) => {
			Inspect::Services::Fn(&Args!("services", Store))
		},

		Some(CLIVerbEnum::Channels { Store, Filter }) => {
			let mut Arguments = Args!("channels", Store);

			if let Some(Filter) = Filter {
				Arguments.push(Filter);
			}

			Query::Channels::Fn(&Arguments);
		},

		Some(CLIVerbEnum::Changes { Store }) => {
			Query::Changes::Fn(&Args!("changes", Store))
		},

		Some(CLIVerbEnum::Machines { Store }) => {
			Table::Machines::Fn(&Args!("machines", Store))
		},

		Some(CLIVerbEnum::Plans { Store }) => {
			Table::Plans::Fn(&Args!("plans", Store))
		},

		Some(CLIVerbEnum::PlanShow { Store, ID }) => {
			Table::Plan_Show::Fn(&Args!("plan-show", Store, ID))
		},

		Some(CLIVerbEnum::Hosts { Store }) => {
			Inspect::Hosts::Fn(&Args!("hosts", Store))
		},

		Some(CLIVerbEnum::Consumers { Store, Context }) => {
			let mut Arguments = Args!("consumers", Store);

			if let Some(Context) = Context {
				Arguments.push(Context);
			}

			Query::Consumers::Fn(&Arguments);
		},

		Some(CLIVerbEnum::Consumer { Store, Service }) => {
			Query::Consumer_Show::Fn(&Args!("consumer", Store, Service))
		},

		Some(CLIVerbEnum::Surface { Store }) => {
			Inspect::Surface::Fn(&Args!("surface", Store))
		},

		Some(CLIVerbEnum::Reach { Store, Filter }) => {
			let mut Arguments = Args!("reach", Store);

			if let Some(Filter) = Filter {
				Arguments.push(Filter);
			}

			Action::Reach::Fn(&Arguments);
		},

		Some(CLIVerbEnum::Steps { Store, Procedure }) => {
			let mut Arguments = Args!("steps", Store);

			if let Some(Procedure) = Procedure {
				Arguments.push(Procedure);
			}

			Inspect::Steps::Fn(&Arguments);
		},

		Some(CLIVerbEnum::Schema { Store, Filter }) => {
			let mut Arguments = Args!("schema", Store);

			if let Some(Filter) = Filter {
				Arguments.push(Filter);
			}

			Inspect::Schema_Show::Fn(&Arguments);
		},

		Some(CLIVerbEnum::Boundary { Store, Filter }) => {
			let mut Arguments = Args!("boundary", Store);

			if let Some(Filter) = Filter {
				Arguments.push(Filter);
			}

			Action::Boundary_Show::Fn(&Arguments);
		},

		Some(CLIVerbEnum::Host { Store, ID }) => {
			Inspect::Host::Fn(&Args!("host", Store, ID))
		},

		Some(CLIVerbEnum::Routes { Store }) => {
			Table::Routes::Fn(&Args!("routes", Store))
		},

		Some(CLIVerbEnum::Rails { Store }) => {
			Table::Rails::Fn(&Args!("rails", Store))
		},

		Some(CLIVerbEnum::Project { Store, Element, Dir }) => {
			Action::Project::Fn(&Args!("project", Store, Element, Dir))
		},

		Some(CLIVerbEnum::Select { Store, Composition }) => {
			Lifecycle::Select::Fn(&Args!("select", Store, Composition))
		},

		Some(CLIVerbEnum::Defaults { Store }) => {
			Lifecycle::Defaults::Fn(&Args!("defaults", Store))
		},

		Some(CLIVerbEnum::Subscriptions { Store }) => {
			Inspect::Subscriptions::Fn(&Args!("subscriptions", Store))
		},

		Some(CLIVerbEnum::Touches { Store }) => {
			Inspect::Touches::Fn(&Args!("touches", Store))
		},

		Some(CLIVerbEnum::Manifests { Store }) => {
			Table::Manifests::Fn(&Args!("manifests", Store))
		},

		Some(CLIVerbEnum::Composition { Store, ID, Out }) => {
			Query::Composition::Fn(&Args!("composition", Store, ID, Out))
		},

		Some(CLIVerbEnum::Verify { Store, Composition, Binary }) => {
			Action::Verify::Fn(&Args!("verify", Store, Composition, Binary))
		},

		Some(CLIVerbEnum::Keys { Store, Family }) => {
			let mut Arguments = Args!("keys", Store);

			if let Some(Family) = Family {
				Arguments.push(Family);
			}

			Inspect::Key::Fn(&Arguments);
		},

		Some(CLIVerbEnum::Checks { Store }) => {
			Query::Checks::Fn(&Args!("checks", Store))
		},

		Some(CLIVerbEnum::Reducers { Store }) => {
			Table::Reducers::Fn(&Args!("reducers", Store))
		},

		Some(CLIVerbEnum::Freeze { Store }) => {
			Table::Freeze::Fn(&Args!("freeze", Store))
		},

		Some(CLIVerbEnum::Concepts { Store }) => {
			Query::Concepts::Fn(&Args!("concepts", Store))
		},

		Some(CLIVerbEnum::Fanout { Store }) => {
			Table::Fanout::Fn(&Args!("fanout", Store))
		},

		Some(CLIVerbEnum::Columns { Store, Table }) => {
			let mut Arguments = Args!("columns", Store);

			if let Some(Table) = Table {
				Arguments.push(Table);
			}

			Query::Columns::Fn(&Arguments);
		},

		Some(CLIVerbEnum::Listeners { Store, After }) => {
			let mut Arguments = Args!("listeners", Store);

			if let Some(After) = After {
				Arguments.push(After.to_string());
			}

			Inspect::Listeners::Fn(&Arguments);
		},

		Some(CLIVerbEnum::Refresh { Store, View }) => {
			Lifecycle::Refresh::Fn(&Args!("refresh", Store, View))
		},

		Some(CLIVerbEnum::Migrate { Store, Projection, Declared, Change }) => {
			Lifecycle::Migrate::Fn(&Args!(
				"migrate", Store, Projection, Declared, Change
			))
		},

		Some(CLIVerbEnum::Check { Store }) => {
			Action::Check::Fn(&Args!("check", Store))
		},

		Some(CLIVerbEnum::Eval { Store, Key }) => {
			Query::Eval::Fn(&Args!("eval", Store, Key))
		},

		Some(CLIVerbEnum::Route { Store }) => {
			Table::Route::Fn(&Args!("route", Store))
		},

		Some(CLIVerbEnum::Plan { Store, ID, File, Revision, Derivation }) => {
			Table::Plan::Fn(&Args!(
				"plan", Store, ID, File, Revision, Derivation
			))
		},

		Some(CLIVerbEnum::Machine { Store }) => {
			Action::Machine::Fn(&Args!("machine", Store))
		},

		Some(CLIVerbEnum::Advance { Store, Machine, From, Event }) => {
			Action::Advance::Fn(&Args!("advance", Store, Machine, From, Event))
		},

		Some(CLIVerbEnum::Change {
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

		Some(CLIVerbEnum::Land {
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

		Some(CLIVerbEnum::Normalise { Store }) => {
			Lifecycle::Normalise::Fn(&Args!("normalise", Store))
		},

		Some(CLIVerbEnum::Compact { Store }) => {
			Lifecycle::Compact::Fn(&Args!("compact", Store))
		},

		Some(CLIVerbEnum::Collect { Store }) => {
			Lifecycle::Collect::Fn(&Args!("collect", Store))
		},

		Some(CLIVerbEnum::Repair { Store }) => {
			Lifecycle::Repair::Fn(&Args!("repair", Store))
		},

		Some(CLIVerbEnum::Audit { Store }) => {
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

use crate::Runtime::CLI::Verb::CLIVerbEnum;

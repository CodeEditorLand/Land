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
//! - Rust Elements call `LibraryStore::Publish::Fn` in-process; this binary serves
//!   shell-driven Elements.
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
//!   `Touches`, `Unwrap`, `Usage`, `Verify` (`Fn`).

use crate::CLI::Verb::Enum;

pub mod Advance;

pub mod Ask;

pub mod Boundary_Show;

pub mod Change;

pub mod Changes;

pub mod Channels;

pub mod Check;

pub mod Checks;

pub mod Columns;

pub mod Composition;

pub mod Concepts;

pub mod Consumer_Show;

pub mod Consumers;

pub mod Defaults;

pub mod Eval;

pub mod Fanout;

pub mod Freeze;

pub mod Host;

pub mod Hosts;

pub mod Key;

pub mod Land;

pub mod Listeners;

pub mod Machine;

pub mod Machines;

pub mod Manifests;

pub mod Migrate;

pub mod Normalise;

pub mod Plan;

pub mod Plan_Show;

pub mod Plans;

pub mod Poll;

pub mod Project;

pub mod Publish;

pub mod Rails;

pub mod Reach;

pub mod Reducers;

pub mod Refresh;

pub mod Route;

pub mod Routes;

pub mod Schema_Show;

pub mod Select;

pub mod Services;

pub mod Steps;

pub mod Store_Path;

pub mod Subscriptions;

pub mod Surface;

pub mod Touches;

pub mod Unwrap;

pub mod Usage;

pub mod Verify;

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
			Publish::Fn(&Args!("publish", Store, Element, Kind, At, Variant));
		},

		Some(Enum::Ask { Store }) => Ask::Fn(&Args!("ask", Store)),

		Some(Enum::Poll { Store, Need }) => {
			let mut Arguments = Args!("poll", Store);

			Arguments.extend(Need);

			Poll::Fn(&Arguments);
		},

		Some(Enum::Services { Store }) => {
			Services::Fn(&Args!("services", Store))
		},

		Some(Enum::Channels { Store, Filter }) => {
			let mut Arguments = Args!("channels", Store);

			if let Some(Filter) = Filter {
				Arguments.push(Filter);
			}

			Channels::Fn(&Arguments);
		},

		Some(Enum::Changes { Store }) => Changes::Fn(&Args!("changes", Store)),

		Some(Enum::Machines { Store }) => {
			Machines::Fn(&Args!("machines", Store))
		},

		Some(Enum::Plans { Store }) => Plans::Fn(&Args!("plans", Store)),

		Some(Enum::PlanShow { Store, ID }) => {
			Plan_Show::Fn(&Args!("plan-show", Store, ID))
		},

		Some(Enum::Hosts { Store }) => Hosts::Fn(&Args!("hosts", Store)),

		Some(Enum::Consumers { Store, Context }) => {
			let mut Arguments = Args!("consumers", Store);

			if let Some(Context) = Context {
				Arguments.push(Context);
			}

			Consumers::Fn(&Arguments);
		},

		Some(Enum::Consumer { Store, Service }) => {
			Consumer_Show::Fn(&Args!("consumer", Store, Service))
		},

		Some(Enum::Surface { Store }) => Surface::Fn(&Args!("surface", Store)),

		Some(Enum::Reach { Store, Filter }) => {
			let mut Arguments = Args!("reach", Store);

			if let Some(Filter) = Filter {
				Arguments.push(Filter);
			}

			Reach::Fn(&Arguments);
		},

		Some(Enum::Steps { Store, Procedure }) => {
			let mut Arguments = Args!("steps", Store);

			if let Some(Procedure) = Procedure {
				Arguments.push(Procedure);
			}

			Steps::Fn(&Arguments);
		},

		Some(Enum::Schema { Store, Filter }) => {
			let mut Arguments = Args!("schema", Store);

			if let Some(Filter) = Filter {
				Arguments.push(Filter);
			}

			Schema_Show::Fn(&Arguments);
		},

		Some(Enum::Boundary { Store, Filter }) => {
			let mut Arguments = Args!("boundary", Store);

			if let Some(Filter) = Filter {
				Arguments.push(Filter);
			}

			Boundary_Show::Fn(&Arguments);
		},

		Some(Enum::Host { Store, ID }) => Host::Fn(&Args!("host", Store, ID)),

		Some(Enum::Routes { Store }) => Routes::Fn(&Args!("routes", Store)),

		Some(Enum::Rails { Store }) => Rails::Fn(&Args!("rails", Store)),

		Some(Enum::Project { Store, Element, Dir }) => {
			Project::Fn(&Args!("project", Store, Element, Dir))
		},

		Some(Enum::Select { Store, Composition }) => {
			Select::Fn(&Args!("select", Store, Composition))
		},

		Some(Enum::Defaults { Store }) => {
			Defaults::Fn(&Args!("defaults", Store))
		},

		Some(Enum::Subscriptions { Store }) => {
			Subscriptions::Fn(&Args!("subscriptions", Store))
		},

		Some(Enum::Touches { Store }) => Touches::Fn(&Args!("touches", Store)),

		Some(Enum::Manifests { Store }) => {
			Manifests::Fn(&Args!("manifests", Store))
		},

		Some(Enum::Composition { Store, ID, Out }) => {
			let mut Arguments = Args!("composition", Store, ID);

			if let Some(Out) = Out {
				Arguments.push(Out);
			}

			Composition::Fn(&Arguments);
		},

		Some(Enum::Verify { Store, Composition, Binary }) => {
			Verify::Fn(&Args!("verify", Store, Composition, Binary))
		},

		Some(Enum::Keys { Store, Family }) => {
			let mut Arguments = Args!("keys", Store);

			if let Some(Family) = Family {
				Arguments.push(Family);
			}

			Key::Fn(&Arguments);
		},

		Some(Enum::Checks { Store }) => Checks::Fn(&Args!("checks", Store)),

		Some(Enum::Reducers { Store }) => {
			Reducers::Fn(&Args!("reducers", Store))
		},

		Some(Enum::Freeze { Store }) => Freeze::Fn(&Args!("freeze", Store)),

		Some(Enum::Concepts { Store }) => {
			Concepts::Fn(&Args!("concepts", Store))
		},

		Some(Enum::Fanout { Store }) => Fanout::Fn(&Args!("fanout", Store)),

		Some(Enum::Columns { Store, Table }) => {
			let mut Arguments = Args!("columns", Store);

			if let Some(Table) = Table {
				Arguments.push(Table);
			}

			Columns::Fn(&Arguments);
		},

		Some(Enum::Listeners { Store, After }) => {
			let mut Arguments = Args!("listeners", Store);

			if let Some(After) = After {
				Arguments.push(After.to_string());
			}

			Listeners::Fn(&Arguments);
		},

		Some(Enum::Refresh { Store, View }) => {
			Refresh::Fn(&Args!("refresh", Store, View))
		},

		Some(Enum::Migrate { Store, Projection, Declared, Change }) => {
			Migrate::Fn(&Args!("migrate", Store, Projection, Declared, Change))
		},

		Some(Enum::Check { Store }) => Check::Fn(&Args!("check", Store)),

		Some(Enum::Eval { Store, Key }) => Eval::Fn(&Args!("eval", Store, Key)),

		Some(Enum::Route { Store }) => Route::Fn(&Args!("route", Store)),

		Some(Enum::Plan { Store, ID, File, Revision, Derivation }) => {
			Plan::Fn(&Args!("plan", Store, ID, File, Revision, Derivation))
		},

		Some(Enum::Machine { Store }) => Machine::Fn(&Args!("machine", Store)),

		Some(Enum::Advance { Store, Machine, From, Event }) => {
			Advance::Fn(&Args!("advance", Store, Machine, From, Event))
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
			Change::Fn(&Args!(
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
			Land::Fn(&Args!(
				"land", Store, Root, Path, Before, Predicate, Gate, Verdict, At
			))
		},

		Some(Enum::Normalise { Store }) => {
			Normalise::Fn(&Args!("normalise", Store))
		},

		None => {
			return Err(String::from(
				"Store needs a verb; run `Store --help` for the list",
			));
		},
	}

	Ok(())
}

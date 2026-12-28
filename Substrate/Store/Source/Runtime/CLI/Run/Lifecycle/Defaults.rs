//! # CLI::Run::Lifecycle::Defaults: the `Defaults` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Defaults` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

/// Seed the authored default rows into a store that has none of them. A
/// fresh store created by `Rest facts` holds derived fact tables only; the
/// authored defaults (constraint, composition, capability, selection, check,
/// reducer, route, machine, terminal, connection, placement, port,
/// subscription) are what the build script and the reducers read. Each
/// family is written only when its table is empty, so running this twice is
/// safe.
pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Path = std::path::Path::new(&Arguments[1]);

	macro_rules! Seed {
		($Module:ident) => {
			if $Module::Read(Path).map(|Rows| Rows.is_empty()).unwrap_or(false)

			{
				match $Module::Write(Path, &$Module::Defaults()) {
					Ok(Count) => {
						println!(
							"seed	{}	{} row(s)",

							stringify!($Module),

							Count
						);
					},

					Err(Why) => {
						eprintln!(
							"seed	{}	refused: {}",

							stringify!($Module),

							Why
						);
					},
				}
			}
		};
	}

	Seed!(Constraint);

	// Capability is validated against by Composition, so seed it first: the
	// authored compositions name capabilities, and Composition's Validate reads
	// the Capability table.
	Seed!(Capability);

	Seed!(Composition);

	Seed!(Selection);

	Seed!(Route);

	Seed!(Subscription);

	Seed!(Check);

	Seed!(Reducer);

	Seed!(Machine);

	Seed!(Terminal);

	Seed!(Reference);

	Seed!(Connection);

	Seed!(Placement);

	Seed!(Port);

	// Procedure ports derive their own lifecycle machines; merge any missing
	// transition rows into Machine so `Every_Port_Has_A_Lifecycle` sees them.
	{
		let mut Machines =
			crate::Lifecycle::Machine::Read(Path).unwrap_or_default();

		let mut Added = 0usize;

		for Each in crate::Workflow::Port::Read(Path).unwrap_or_default() {
			for Row in crate::Workflow::Port::Lifecycle::Fn(&Each) {
				if Machines.iter().any(|Known| Known.Key() == Row.Key()) {
					continue;
				}

				Machines.push(Row);

				Added += 1;
			}
		}

		if Added > 0 {
			match crate::Lifecycle::Machine::Write(Path, &Machines) {
				Ok(_) => {
					println!("seed	Machine	{Added} port lifecycle row(s)")
				},

				Err(Why) => eprintln!("seed	Machine	refused: {Why}"),
			}
		}
	}

	// `.env.Land*` declarations: `Env::Undeclared` compares the source's reads
	// against the Env table, so derive the table from the files and write it
	// when the store's rows no longer match.
	match Tabular::Storage::Address::Root::Fn(Path) {
		Ok(Root) => {
			match crate::Runtime::Env::Derive::Fn(&Root) {
				Ok(Rows) => {
					let Current =
						crate::Runtime::Env::Read(Path).unwrap_or_default();

					if Rows != Current {
						match crate::Runtime::Env::Write(Path, &Rows) {
							Ok(Count) => println!("seed	Env	{Count} row(s)"),

							Err(Why) => eprintln!("seed	Env	refused: {Why}"),
						}
					}
				},

				Err(Why) => eprintln!("seed	Env	refused: {Why}"),
			}
		},

		Err(Why) => eprintln!("seed	Env	refused: {Why}"),
	}

	// Host adapters and their placement entries are read by the Mountain
	// build script and by Maintain's TauriConfigOverride; seed both tables
	// when empty so the store carries the same facts the build resolves.
	if crate::Interface::Host::Read(Path)
		.map(|Rows| Rows.is_empty())
		.unwrap_or(false)

	{
		match crate::Interface::Host::Write(
			Path,

			&crate::Interface::Host::Defaults(),
		) {
			Ok(Count) => println!("seed	Host	{Count} row(s)"),

			Err(Why) => eprintln!("seed	Host	refused: {Why}"),
		}
	}

	if crate::Interface::Host::Declaration::Entry::Read(Path)
		.map(|Rows| Rows.is_empty())
		.unwrap_or(false)

	{
		match crate::Interface::Host::Declaration::Entry::Write(
			Path,

			&crate::Interface::Host::Declaration::Entry::Defaults(),
		) {
			Ok(Count) => println!("seed	Host_Entry	{Count} row(s)"),

			Err(Why) => eprintln!("seed	Host_Entry	refused: {Why}"),
		}
	}

	// The two post-seed reducers are part of the verb's work: a refusal is
	// reported by name rather than hidden behind the final line.
	for Derive in ["Key::Collect", "Position::Derive"] {
		if let Err(Why) = crate::Flow::Reducer::Run(Path, Derive) {
			eprintln!("seed	{Derive}	refused: {Why}");
		}
	}

	println!("defaults	seeded");
}

use crate::{
	Build::Check,
	Contract::{Capability, Composition, Constraint, Route, Selection},
	Flow::{Connection, Reducer},
	Foundation::Reference,
	Lifecycle::{Machine, Terminal},
	Projection::Subscription,
	Workflow::{Placement, Port},
};

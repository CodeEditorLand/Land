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
//! - Rust Elements call `Store::Publish::Fn` in-process; this binary serves
//!   shell-driven Elements.
//! - The per-verb helpers below still read an argv-shaped `Arguments` slice
//!   built by `Fn` from the typed `CLI::Verb` fields.
//!
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.

use bbtree::unsync::BBTreeMap;

use crate::CLI::Verb::Enum;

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
			Publish(&Args!("publish", Store, Element, Kind, At, Variant));
		},

		Some(Enum::Ask { Store }) => Ask(&Args!("ask", Store)),

		Some(Enum::Poll { Store, Need }) => {
			let mut Arguments = Args!("poll", Store);

			Arguments.extend(Need);

			Poll(&Arguments);
		},

		Some(Enum::Services { Store }) => Services(&Args!("services", Store)),

		Some(Enum::Channels { Store, Filter }) => {
			let mut Arguments = Args!("channels", Store);

			if let Some(Filter) = Filter {
				Arguments.push(Filter);
			}

			Channels(&Arguments);
		},

		Some(Enum::Changes { Store }) => Changes(&Args!("changes", Store)),

		Some(Enum::Machines { Store }) => Machines(&Args!("machines", Store)),

		Some(Enum::Plans { Store }) => Plans(&Args!("plans", Store)),

		Some(Enum::PlanShow { Store, ID }) => {
			Plan_Show(&Args!("plan-show", Store, ID))
		},

		Some(Enum::Hosts { Store }) => Hosts(&Args!("hosts", Store)),

		Some(Enum::Consumers { Store, Context }) => {
			let mut Arguments = Args!("consumers", Store);

			if let Some(Context) = Context {
				Arguments.push(Context);
			}

			Consumers(&Arguments);
		},

		Some(Enum::Consumer { Store, Service }) => {
			Consumer_Show(&Args!("consumer", Store, Service))
		},

		Some(Enum::Surface { Store }) => Surface(&Args!("surface", Store)),

		Some(Enum::Reach { Store, Filter }) => {
			let mut Arguments = Args!("reach", Store);

			if let Some(Filter) = Filter {
				Arguments.push(Filter);
			}

			Reach(&Arguments);
		},

		Some(Enum::Steps { Store, Procedure }) => {
			let mut Arguments = Args!("steps", Store);

			if let Some(Procedure) = Procedure {
				Arguments.push(Procedure);
			}

			Steps(&Arguments);
		},

		Some(Enum::Schema { Store, Filter }) => {
			let mut Arguments = Args!("schema", Store);

			if let Some(Filter) = Filter {
				Arguments.push(Filter);
			}

			Schema_Show(&Arguments);
		},

		Some(Enum::Boundary { Store, Filter }) => {
			let mut Arguments = Args!("boundary", Store);

			if let Some(Filter) = Filter {
				Arguments.push(Filter);
			}

			Boundary_Show(&Arguments);
		},

		Some(Enum::Host { Store, ID }) => Host(&Args!("host", Store, ID)),

		Some(Enum::Routes { Store }) => Routes(&Args!("routes", Store)),

		Some(Enum::Rails { Store }) => Rails(&Args!("rails", Store)),

		Some(Enum::Project { Store, Element, Dir }) => {
			Project(&Args!("project", Store, Element, Dir))
		},

		Some(Enum::Select { Store, Composition }) => {
			Select(&Args!("select", Store, Composition))
		},

		Some(Enum::Defaults { Store }) => Defaults(&Args!("defaults", Store)),

		Some(Enum::Subscriptions { Store }) => {
			Subscriptions(&Args!("subscriptions", Store))
		},

		Some(Enum::Touches { Store }) => Touches(&Args!("touches", Store)),

		Some(Enum::Manifests { Store }) => {
			Manifests(&Args!("manifests", Store))
		},

		Some(Enum::Composition { Store, ID, Out }) => {
			let mut Arguments = Args!("composition", Store, ID);

			if let Some(Out) = Out {
				Arguments.push(Out);
			}

			Composition(&Arguments);
		},

		Some(Enum::Verify { Store, Composition, Binary }) => {
			Verify(&Args!("verify", Store, Composition, Binary))
		},

		Some(Enum::Keys { Store, Family }) => {
			let mut Arguments = Args!("keys", Store);

			if let Some(Family) = Family {
				Arguments.push(Family);
			}

			Key(&Arguments);
		},

		Some(Enum::Checks { Store }) => Checks(&Args!("checks", Store)),

		Some(Enum::Reducers { Store }) => Reducers(&Args!("reducers", Store)),

		Some(Enum::Freeze { Store }) => Freeze(&Args!("freeze", Store)),

		Some(Enum::Concepts { Store }) => Concepts(&Args!("concepts", Store)),

		Some(Enum::Fanout { Store }) => Fanout(&Args!("fanout", Store)),

		Some(Enum::Columns { Store, Table }) => {
			let mut Arguments = Args!("columns", Store);

			if let Some(Table) = Table {
				Arguments.push(Table);
			}

			Columns(&Arguments);
		},

		Some(Enum::Listeners { Store, After }) => {
			let mut Arguments = Args!("listeners", Store);

			if let Some(After) = After {
				Arguments.push(After.to_string());
			}

			Listeners(&Arguments);
		},

		Some(Enum::Refresh { Store, View }) => {
			Refresh(&Args!("refresh", Store, View))
		},

		Some(Enum::Migrate { Store, Projection, Declared, Change }) => {
			Migrate(&Args!("migrate", Store, Projection, Declared, Change))
		},

		Some(Enum::Check { Store }) => Check(&Args!("check", Store)),

		Some(Enum::Eval { Store, Key }) => Eval(&Args!("eval", Store, Key)),

		Some(Enum::Route { Store }) => Route(&Args!("route", Store)),

		Some(Enum::Plan { Store, ID, File, Revision, Derivation }) => {
			Plan(&Args!("plan", Store, ID, File, Revision, Derivation))
		},

		Some(Enum::Machine { Store }) => Machine(&Args!("machine", Store)),

		Some(Enum::Advance { Store, Machine, From, Event }) => {
			Advance(&Args!("advance", Store, Machine, From, Event))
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
			Change(&Args!(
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
			Land(&Args!(
				"land", Store, Root, Path, Before, Predicate, Gate, Verdict, At
			))
		},

		Some(Enum::Normalise { Store }) => {
			Normalise(&Args!("normalise", Store))
		},

		None => {
			return Err(String::from(
				"store needs a verb; run `store --help` for the list",
			));
		},
	}

	Ok(())
}

fn Usage() -> ! {
	eprintln!(
		"store change <store> <path> <before> <after> <predicate> <gate> \
		 <verdict> <at>"
	);

	eprintln!(
		"store land <store> <root> <path> <before> <predicate> <gate> \
		 <verdict> <at>"
	);

	eprintln!("store normalise <store>");

	eprintln!("store columns <store> [table]");

	eprintln!("store listeners <store> [after]");

	eprintln!("store refresh <store> <view>");

	eprintln!("store migrate <store> <projection> <declared> <change>");

	eprintln!("store machine <store>");

	eprintln!("store plan <store> <id> <file> <revision> [derivation]");

	eprintln!("store plans <store>");

	eprintln!("store plan-show <store> <id>");

	eprintln!("store hosts <store>");

	eprintln!("store consumers <store> [context]");

	eprintln!("store consumer <store> <service>");

	eprintln!("store surface <store>");

	eprintln!("store reach <store> [filter]");

	eprintln!("store steps <store> [procedure]");

	eprintln!("store schema <store> [filter]");

	eprintln!("store boundary <store> [filter]");

	eprintln!("store host <store> <id>");

	eprintln!("store route <store>");

	eprintln!("store routes <store>");

	eprintln!("store project <store> <element> <dir>");

	eprintln!("store rails <store>");

	eprintln!("store select <store> <composition>");

	eprintln!("store subscriptions <store>");

	eprintln!("store touches <store>");

	eprintln!("store manifests <store>");

	eprintln!("store composition <store> <id> [output path]");

	eprintln!("store eval <store> <key>");

	eprintln!("store check <store>");

	eprintln!("store keys <store> [family]");

	eprintln!("store verify <store> <composition> <binary>");

	eprintln!("store machines <store>");

	eprintln!("store advance <store> <machine> <from> <event>");

	eprintln!("store changes <store>");

	eprintln!("store poll <store> <From>/<Kind>[/<Variant>] ...");

	eprintln!("store publish <store> <Element> <Kind> <At> [Variant]");

	eprintln!("store ask <store>");

	eprintln!("store services <store>");

	eprintln!("store channels <store>");

	std::process::exit(2);
}

fn Publish(Arguments:&[String]) {
	if Arguments.len() < 5 {
		Usage();
	}

	let Store = &Arguments[1];

	let Element = &Arguments[2];

	let Kind = &Arguments[3];

	let At = &Arguments[4];

	let Variant = Arguments.get(5).map(|Each| Each.as_str()).unwrap_or("");

	match crate::Publish::Fn(
		std::path::Path::new(Store),
		Element,
		Kind,
		At,
		Variant,
	) {
		Ok(Published) => {
			println!(
				"published {} {} at {} digest {}",
				Published.Element,
				Published.Kind,
				Published.At,
				Published.Digest
			);
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Poll(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	let Store = &Arguments[1];

	// `From/Kind` or `From/Kind/Variant`; the strings are static because the
	// need outlives the call.
	let Parsed:Vec<(String, String, String)> = Arguments[2..]
		.iter()
		.map(|Each| {
			let Parts:Vec<&str> = Each.split('/').collect();

			(
				Parts.first().copied().unwrap_or("").to_string(),
				Parts.get(1).copied().unwrap_or("").to_string(),
				Parts.get(2).copied().unwrap_or("").to_string(),
			)
		})
		.collect();

	// `Need` borrows its strings, so the parsed arguments are used directly -
	// no leaked allocation for a CLI that lives for milliseconds.
	let Needs:Vec<crate::Poll::Need<'_>> = Parsed
		.iter()
		.map(|(From, Kind, Variant)| {
			crate::Poll::Need {
				From:From.as_str(),

				Kind:Kind.as_str(),

				Variant:Variant.as_str(),
			}
		})
		.collect();

	match crate::Poll::Fn(std::path::Path::new(Store), &Needs) {
		Ok(Readiness) => {
			if Readiness.Ready {
				println!(
					"ready: {} artefact(s) published",
					Readiness.Published
				);
			} else {
				// A non-zero exit is the refusal: a build that continues on a
				// missing input is the defect this exists to prevent.
				eprintln!("waiting for {}", Readiness.Waiting.join(", "));

				std::process::exit(1);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Changes(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match crate::Change::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} change(s)", Rows.len());

			for Each in Rows.iter().take(12) {
				println!(
					"  {:<48} {} {}",
					Each.Path, Each.Predicate, Each.Verdict
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Change(Arguments:&[String]) {
	// store change <store> <path> <before> <after> <predicate> <gate> <verdict>
	// <at>
	if Arguments.len() < 9 {
		Usage();
	}

	let One = crate::Change::Type {
		After:Arguments[4].clone(),

		At:Arguments[8].clone(),

		Before:Arguments[3].clone(),

		Gate:Arguments[6].clone(),

		Path:Arguments[2].clone(),

		Predicate:Arguments[5].clone(),

		Verdict:Arguments[7].clone(),
	};

	match crate::Change::Write(std::path::Path::new(&Arguments[1]), &[One]) {
		Ok(Count) => println!("change\t{Count} record(s) written"),

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Land(Arguments:&[String]) {
	// store land <store> <root> <path> <before> <predicate> <gate> <verdict>
	// <at>
	if Arguments.len() < 9 {
		Usage();
	}

	match crate::Change::Landed(
		std::path::Path::new(&Arguments[1]),
		std::path::Path::new(&Arguments[2]),
		&Arguments[3],
		&Arguments[4],
		&Arguments[5],
		&Arguments[6],
		&Arguments[7],
		&Arguments[8],
	) {
		Ok(Count) => println!("land\t{Count} change record(s) written"),

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Normalise(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match crate::Change::Normalise(std::path::Path::new(&Arguments[1])) {
		Ok(Count) => println!("normalise\t{Count} change record(s) rewritten"),

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Composition(Arguments:&[String]) {
	// store composition <store> <id> [output path]
	if Arguments.len() < 3 {
		Usage();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	let Compositions =
		S!(Take_Ok(crate::Composition::Read(Store), Each, Why, {
			Compositional::Fatal!("store: {Why}", 1);
		}));

	let Active = match Compositions.iter().find(|Each| Each.ID == Arguments[2])
	{
		Some(Each) => Each,

		None => {
			eprintln!("store: composition `{}` is absent", Arguments[2]);

			std::process::exit(1);
		},
	};

	let Capabilities = S!(crate::Capability::Read(Store) |> Default);

	let Text = S!(Take_Ok(
		crate::Emit::Composition_Crate(Active, &Capabilities),
		Each,
		Why,
		{
			Compositional::Fatal!("store: {Why}", 1);
		}
	));

	let Out = Arguments.get(3).map(|Each| Each.clone()).unwrap_or_else(|| {
		String::from("Substrate/Composition/Source/Library.rs")
	});

	let Path = std::path::Path::new(&Out);

	let Changed =
		S!(Or_Map(std::fs::read_to_string(Path), |Each| Each != Text, true));

	if Changed {
		if let Err(Why) = std::fs::write(Path, &Text) {
			eprintln!("store: {}: {Why}", Path.display());

			std::process::exit(1);
		}
	}

	println!(
		"composition\t{}\t{}\tchanged {}",
		Active.ID,
		Projective::File::Digest_Of(&Text),
		Changed
	);
}

fn Project(Arguments:&[String]) {
	// store project <store> <element> <dir>
	if Arguments.len() < 4 {
		Usage();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	let Dir = std::path::Path::new(&Arguments[3]);

	match crate::Projector::Fn(Store, &Arguments[2], Dir) {
		Ok(Files) => {
			for At in Files {
				println!("project\tprojected {}", At.display());
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Rails(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	let Active = match crate::Selection::Active(Store) {
		Ok(Each) => Each.Composition,

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	};

	let Capabilities = S!(crate::Capability::Read(Store) |> Default);

	let Compositions = S!(crate::Composition::Read(Store) |> Default);

	let Routes = S!(crate::Route::Read(Store) |> Default);

	let Existing = S!(crate::Rail::Read(Store) |> Default);

	let (Rows, Touches) = match crate::Rail::Reduce(
		&Capabilities,
		&Compositions,
		&Routes,
		&Active,
		&Existing,
	) {
		Ok(Each) => Each,

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	};

	if let Err(Why) = crate::Rail::Write(Store, &Rows) {
		Compositional::Fatal!("store: {Why}", 1);
	}

	if let Err(Why) = crate::Rail::Write_Touches(Store, &Touches) {
		Compositional::Fatal!("store: {Why}", 1);
	}

	println!(
		"rails\t{} rail(s), {} touch(es) for {}",
		Rows.len(),
		Touches.len(),
		Active
	);
}

/// Seed the authored default rows into a store that has none of them. A
/// fresh store created by `Rest facts` holds derived fact tables only; the
/// authored defaults (constraint, composition, capability, selection, check,
/// reducer, route, machine, terminal, connection, placement, port,
/// subscription) are what the build script and the reducers read. Each
/// family is written only when its table is empty, so running this twice is
/// safe.
fn Defaults(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	let Path = std::path::Path::new(&Arguments[1]);

	macro_rules! Seed {
		($Module:ident) => {
			if crate::$Module::Read(Path)
				.map(|Rows| Rows.is_empty())
				.unwrap_or(false)
			{
				match crate::$Module::Write(Path, &crate::$Module::Defaults()) {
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
		let mut Machines = crate::Machine::Read(Path).unwrap_or_default();

		let mut Added = 0usize;

		for Each in crate::Port::Read(Path).unwrap_or_default() {
			for Row in crate::Port::Lifecycle(&Each) {
				if Machines.iter().any(|Known| Known.Key() == Row.Key()) {
					continue;
				}

				Machines.push(Row);

				Added += 1;
			}
		}

		if Added > 0 {
			match crate::Machine::Write(Path, &Machines) {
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
	match Tabular::Address::Root(Path) {
		Ok(Root) => {
			match crate::Env::Derive(&Root) {
				Ok(Rows) => {
					let Current = crate::Env::Read(Path).unwrap_or_default();

					if Rows != Current {
						match crate::Env::Write(Path, &Rows) {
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
	if crate::Host::Read(Path).map(|Rows| Rows.is_empty()).unwrap_or(false) {
		match crate::Host::Write(Path, &crate::Host::Defaults()) {
			Ok(Count) => println!("seed	Host	{Count} row(s)"),

			Err(Why) => eprintln!("seed	Host	refused: {Why}"),
		}
	}

	if crate::Host::Entry::Read(Path)
		.map(|Rows| Rows.is_empty())
		.unwrap_or(false)
	{
		match crate::Host::Entry::Write(Path, &crate::Host::Entry::Defaults()) {
			Ok(Count) => println!("seed	Host_Entry	{Count} row(s)"),

			Err(Why) => eprintln!("seed	Host_Entry	refused: {Why}"),
		}
	}

	let _ = crate::Reducer::Run(Path, "Key::Collect");

	let _ = crate::Reducer::Run(Path, "Position::Derive");

	println!("defaults	seeded");
}

fn Select(Arguments:&[String]) {
	// store select <store> <composition>
	if Arguments.len() < 3 {
		Usage();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	let Compositions = S!(crate::Composition::Read(Store) |> Default);

	if !Compositions.iter().any(|Each| Each.ID == Arguments[2]) {
		eprintln!("store: composition `{}` is absent", Arguments[2]);

		std::process::exit(1);
	}

	let mut Rows = S!(crate::Selection::Read(Store) |> Default);

	if Rows.is_empty() {
		Rows = crate::Selection::Defaults();
	}

	for Each in Rows.iter_mut() {
		if Each.ID == "Active" {
			Each.Composition = Arguments[2].clone();
		}
	}

	if let Err(Why) = crate::Selection::Write(Store, &Rows) {
		Compositional::Fatal!("store: {Why}", 1);
	}

	let Capabilities = S!(crate::Capability::Read(Store) |> Default);

	let Routes = S!(crate::Route::Read(Store) |> Default);

	let Existing = S!(crate::Rail::Read(Store) |> Default);

	let (Rails, Touches) = match crate::Rail::Reduce(
		&Capabilities,
		&Compositions,
		&Routes,
		&Arguments[2],
		&Existing,
	) {
		Ok(Each) => Each,

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	};

	let _ = crate::Rail::Write(Store, &Rails);

	let _ = crate::Rail::Write_Touches(Store, &Touches);

	println!(
		"select	{} \\ {} rail(s), {} touch(es)",
		Arguments[2],
		Rails.len(),
		Touches.len()
	);
}

fn Subscriptions(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match crate::Subscription::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} subscription(s)", Rows.len());

			for Each in Rows {
				println!(
					"  {:<24} {:<32} {:<12} {}",
					Each.ID, Each.Rail, Each.Consumer, Each.Detail
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Touches(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match crate::Rail::Read_Touches(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} touch(es)", Rows.len());

			for Each in Rows.iter().rev().take(16) {
				println!(
					"  {:<44} {} {} #{}",
					Each.Rail, Each.Event, Each.State, Each.Seq
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Manifests(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match crate::Manifest::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} manifest(s)", Rows.len());

			for Each in Rows {
				println!(
					"  {:<16} included {} forbidden {}",
					Each.Composition,
					Each.Included.len(),
					Each.Forbidden.len()
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Eval(Arguments:&[String]) {
	// store eval <store> <key>
	if Arguments.len() < 3 {
		Usage();
	}

	match crate::Eval::Fn(std::path::Path::new(&Arguments[1]), &Arguments[2]) {
		Ok(Text) => println!("{Text}"),

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Check(Arguments:&[String]) {
	// store check <store>
	if Arguments.len() < 2 {
		Usage();
	}

	let Diagnostics = S!(Take_Ok(
		crate::Check::Run(std::path::Path::new(&Arguments[1])),
		Each,
		Why,
		{
			Compositional::Fatal!("store: {Why}", 1);
		}
	));

	// The gate's own answer: a check that found something exits non-zero, so a
	// script reads the same verdict the Console prints.
	for Each in &Diagnostics {
		println!(
			"{}\t{}\t{}\t{}",
			Each.Check, Each.Subject, Each.Severity, Each.Message
		);
	}

	println!("{} diagnostic(s)", Diagnostics.len());

	match Diagnostics.is_empty() {
		true => {},

		false => std::process::exit(1),
	}
}

fn Checks(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match crate::Check::Write(
		std::path::Path::new(&Arguments[1]),
		&crate::Check::Defaults(),
	) {
		Ok(Count) => {
			let Terminals = crate::Terminal::Write(
				std::path::Path::new(&Arguments[1]),
				&crate::Terminal::Defaults(),
			)
			.unwrap_or(0);

			let Connections = crate::Connection::Write(
				std::path::Path::new(&Arguments[1]),
				&crate::Connection::Defaults(),
			)
			.unwrap_or(0);

			let _ = crate::Reducer::Run(
				std::path::Path::new(&Arguments[1]),
				"Connection::Derive",
			);

			for Derive in [
				"View::Derive",
				"Column::Derive",
				"Index::Derive",
				"Listener::Derive",
			] {
				let _ = crate::Reducer::Run(
					std::path::Path::new(&Arguments[1]),
					Derive,
				);
			}

			let Keys = crate::Reducer::Run(
				std::path::Path::new(&Arguments[1]),
				"Key::Collect",
			)
			.unwrap_or_else(|Why| Why);

			println!(
				"checks	{Count} check(s) written; {Terminals} terminal(s) \
				 written; {Connections} connection(s) written; {Keys}"
			);
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Reducers(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match crate::Reducer::Write(
		std::path::Path::new(&Arguments[1]),
		&crate::Reducer::Defaults(),
	) {
		Ok(Count) => {
			println!("reducers\t{Count} reducer(s) written");
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Freeze(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	for ID in ["Freeze::Derive", "Lock::Write", "Lock::Verify"] {
		match crate::Reducer::Run(Store, ID) {
			Ok(Text) => {
				println!("freeze\t{Text}");
			},

			Err(Why) => {
				Compositional::Fatal!("store: {Why}", 1);
			},
		}
	}
}

fn Concepts(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	for ID in ["Concept::Fold", "Concept::Seal", "Lock::Write", "Lock::Verify"]
	{
		match crate::Reducer::Run(Store, ID) {
			Ok(Text) => {
				println!("concepts	{Text}");
			},

			Err(Why) => {
				Compositional::Fatal!("store: {Why}", 1);
			},
		}
	}
}

/// The store path argument every verb takes.
fn Store_Path(Arguments:&[String]) -> &std::path::Path {
	if Arguments.len() < 2 {
		Usage();
	}

	std::path::Path::new(&Arguments[1])
}

/// Unwrap a store result, exiting with the store error on failure.
fn Unwrap<T>(Result:Result<T, String>) -> T {
	S!(Take_Ok(Result, Value, Why, {
		eprintln!("store: {Why}");

		std::process::exit(1);
	}))
}

fn Fanout(Arguments:&[String]) {
	let Plan = Unwrap(crate::Fanout::Last(Store_Path(Arguments)));

	println!(
		"fanout	tables: {}\nfanout	views: {}\nfanout	hooks: {}",
		Plan.Table.join(", "),
		Plan.Views.join(", "),
		Plan.Hooks.join(", ")
	);
}

fn Columns(Arguments:&[String]) {
	let Store = Store_Path(Arguments);

	let Rows = match Arguments.get(2) {
		Some(Table) => Unwrap(crate::Column::Columns(Store, Table)),

		None => Unwrap(crate::Column::Read(Store)),
	};

	for Each in &Rows {
		println!(
			"column	{}/{} type={} default={} primary={} unique={} position={}",
			Each.Table,
			Each.Name,
			Each.Type,
			Each.Default,
			Each.Primary,
			Each.Unique,
			Each.Position
		);
	}

	println!("columns	{} column(s)", Rows.len());
}

fn Listeners(Arguments:&[String]) {
	let Store = Store_Path(Arguments);

	let After:u64 =
		Arguments.get(2).and_then(|Each| Each.parse().ok()).unwrap_or(0);

	let Rows = Unwrap(crate::Listener::Read(Store));

	for Each in &Rows {
		println!(
			"listener	{} table={} where={} view={}",
			Each.ID, Each.Table, Each.Where, Each.View
		);
	}

	let Batch = Unwrap(crate::Listener::Batch(Store, After));

	for Each in &Batch {
		println!(
			"update	seq={} reducer={} listeners={}",
			Each.Seq,
			Each.Reducer,
			Each.Listeners.join(",")
		);
	}

	println!("listeners	{} listener(s); {} update(s)", Rows.len(), Batch.len());
}

fn Refresh(Arguments:&[String]) {
	if Arguments.len() < 3 {
		Usage();
	}

	let Snapshot =
		Unwrap(crate::View::Refresh(Store_Path(Arguments), &Arguments[2]));

	for (Table, Digest) in &Snapshot.Reads {
		println!("refresh	read {Table} {Digest}");
	}

	println!("refresh	{} digest={}", Snapshot.ID, Snapshot.Digest);
}

fn Migrate(Arguments:&[String]) {
	if Arguments.len() < 5 {
		Usage();
	}

	let Applied = Unwrap(crate::Migration::Apply(
		Store_Path(Arguments),
		&Arguments[2],
		&Arguments[3],
		&Arguments[4],
	));

	println!(
		"migrate	{} {} -> {} ({})",
		Arguments[2],
		if Applied { "applied" } else { "no-op" },
		Arguments[3],
		Arguments[4]
	);
}

fn Key(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	let Rows = S!(Take_Ok(
		crate::Key::Read(std::path::Path::new(&Arguments[1])),
		Each,
		Why,
		{
			Compositional::Fatal!("store: {Why}", 1);
		}
	));

	let Filter =
		S!(Arguments.get(2).map(|Each| Each.to_lowercase()) |> Default);

	let Hits:Vec<_> = Rows
		.iter()
		.filter(|Each| {
			Filter.is_empty() || Each.Family.to_lowercase() == Filter
		})
		.collect();

	println!("{} key(s)", Hits.len());

	for Each in Hits.iter().take(200) {
		println!("  {:<14} {:<44} {}", Each.Family, Each.ID, Each.Source);
	}
}

fn Verify(Arguments:&[String]) {
	// store verify <store> <composition> <binary>
	if Arguments.len() < 4 {
		Usage();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	match crate::Verifier::Fn(
		Store,
		&Arguments[2],
		std::path::Path::new(&Arguments[3]),
	) {
		Ok((Clean, Text)) => {
			println!("{Text}");

			if !Clean {
				std::process::exit(1);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Routes(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match crate::Route::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} route(s)", Rows.len());

			for Each in Rows {
				println!(
					"  {:<44} {:<18} {:<10} {:<14} {}",
					Each.Command,
					Each.Handler,
					Each.Owner,
					Each.Capability,
					Each.State
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Route(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match crate::Route::Write(
		std::path::Path::new(&Arguments[1]),
		&crate::Route::Defaults(),
	) {
		Ok(Count) => println!("route\t{Count} record(s) written"),

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

/// Print one plan row: its metadata and its text (`store plan-show <store>
/// <id>`).
fn Plan_Show(Arguments:&[String]) {
	if Arguments.len() < 3 {
		Usage();
	}

	let ID = &Arguments[2];

	match crate::Plan::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			match Rows.into_iter().find(|Each| &Each.ID == ID) {
				Some(Each) => {
					println!("id\t{}", Each.ID);

					println!("schema\t{}", Each.Schema);

					println!("revision\t{}", Each.Revision);

					println!("digest\t{}", Each.Digest);

					println!("derivation\t{}", Each.Derivation);

					println!("{}", Each.Text);
				},

				None => {
					Compositional::Fatal!("store: no plan `{ID}`", 1);
				},
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Plans(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match crate::Plan::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} plan(s)", Rows.len());

			for Each in Rows {
				println!(
					"  {:<16} {:<24} {} {}",
					Each.ID, Each.Schema, Each.Digest, Each.Revision
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Plan(Arguments:&[String]) {
	// store plan <store> <id> <file> <revision> [derivation]
	if Arguments.len() < 5 {
		Usage();
	}

	let Derivation =
		Arguments.get(5).map(|Each| Each.as_str()).unwrap_or("ingest");

	match crate::Plan::Ingest(
		std::path::Path::new(&Arguments[1]),
		&Arguments[2],
		std::path::Path::new(&Arguments[3]),
		&Arguments[4],
		Derivation,
	) {
		Ok(Count) => println!("plan\t{Count} record(s) written"),

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

/// Print boundary rows (`store boundary <store> [filter]`): the service key
/// with its schema, channel and proxy counts, its holes and its schema ids.
fn Boundary_Show(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	let Path = std::path::Path::new(&Arguments[1]);

	let Filter = Arguments.get(2).map(|Each| Each.as_str());

	let Rows = S!(Take_Ok(
		crate::Boundary::Read(Path),
		Rows,
		Why,
		Compositional::Fatal!("store: {Why}", 1)
	));

	let Shown:Vec<&crate::Boundary::Type> = Rows
		.iter()
		.filter(|Each| {
			match Filter {
				Some("noschema") => Each.Schemas.is_empty(),

				Some("channels") => !Each.Channels.is_empty(),

				Some(Needle) => Each.Service.contains(Needle),

				None => true,
			}
		})
		.collect();

	let With_Schemas =
		Shown.iter().filter(|Each| !Each.Schemas.is_empty()).count();

	let With_Channels =
		Shown.iter().filter(|Each| !Each.Channels.is_empty()).count();

	println!(
		"{} boundary(ies), {} with schemas, {} with channels",
		Shown.len(),
		With_Schemas,
		With_Channels
	);

	for Each in Shown.iter().take(20) {
		println!(
			"  {:<64} schemas={} channels={} proxies={} holes={}",
			Each.Service,
			Each.Schemas.len(),
			Each.Channels.len(),
			Each.Proxies.len(),
			Each.Holes
		);

		for ID in Each.Schemas.iter().take(6) {
			println!("    schema {ID}");
		}
	}
}

/// Print schema rows (`store schema <store> [filter]`): kind, module:line,
/// extends, members (kind name signature) and hole count.
fn Schema_Show(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	let Path = std::path::Path::new(&Arguments[1]);

	let Filter = Arguments.get(2).map(|Each| Each.as_str());

	let Rows = S!(Take_Ok(
		crate::Schema::Read(Path),
		Rows,
		Why,
		Compositional::Fatal!("store: {Why}", 1)
	));

	let Shown:Vec<&crate::Schema::Type> = Rows
		.iter()
		.filter(|Each| {
			match Filter {
				Some(Needle) => {
					Each.Name.contains(Needle) || Each.ID.contains(Needle)
				},

				None => true,
			}
		})
		.collect();

	println!("{} schema(s)", Shown.len());

	for Each in Shown.iter().take(12) {
		println!(
			"  {} {} {}:{} members={} holes={} extends={:?}",
			Each.Kind,
			Each.Name,
			Each.Module,
			S!(Each.Line.map(|L| L.to_string()) |> Default),
			Each.Members.len(),
			Each.Holes.len(),
			Each.Extends
		);

		for Member in Each.Members.iter().take(30) {
			println!(
				"    {:<9} {:<24} {}",
				Member.Kind, Member.Name, Member.Signature
			);
		}
	}
}

/// List the procedure steps (`store steps <store> [procedure]`).
fn Steps(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	let Path = std::path::Path::new(&Arguments[1]);

	let Filter = Arguments.get(2).map(|Each| Each.as_str());

	let Rows = S!(Take_Ok(
		crate::Step::Read(Path),
		Rows,
		Why,
		Compositional::Fatal!("store: {Why}", 1)
	));

	let Shown:Vec<&crate::Step::Type> = Rows
		.iter()
		.filter(|Each| {
			match Filter {
				Some(Prefix) => {
					Each.Procedure == Prefix || Each.ID.starts_with(Prefix)
				},

				None => true,
			}
		})
		.collect();

	println!("{} step(s)", Shown.len());

	for Each in Shown.iter() {
		println!(
			"  {:<34} {:<20} {:<14} {:<9} {:<22} {:<30} {}",
			Each.ID,
			Each.Procedure,
			Each.Profile,
			Each.Outcome,
			Each.Command,
			Each.Gate,
			Each.Digest.chars().take(12).collect::<String>()
		);
	}
}

/// List the channel -> service reach pairs (`store reach <store>`).
fn Reach(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	let Path = std::path::Path::new(&Arguments[1]);

	let Channels = S!(Take_Ok(
		crate::Channel::Read(Path),
		Rows,
		Why,
		Compositional::Fatal!("store: {Why}", 1)
	));

	let Services = S!(Take_Ok(
		crate::Service::Read(Path),
		Rows,
		Why,
		Compositional::Fatal!("store: {Why}", 1)
	));

	let Pairs:Vec<(String, String)> =
		crate::Channel::Reach(&Channels, &Services)
			.into_iter()
			.filter(|(Channel, Service)| {
				match Arguments.get(2) {
					Some(Filter) => {
						Service.contains(Filter) || Channel.contains(Filter)
					},

					None => true,
				}
			})
			.collect();

	println!("{} reach pair(s)", Pairs.len());

	for (Channel, Service) in Pairs.iter() {
		println!("  {Channel} -> {Service}");
	}
}

/// List the node-declared services joined with their consumer counts and
/// boundary holes (`store surface <store>`).
fn Surface(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	let Path = std::path::Path::new(&Arguments[1]);

	let Services = S!(Take_Ok(
		crate::Service::Read(Path),
		Rows,
		Why,
		Compositional::Fatal!("store: {Why}", 1)
	));

	let Consumers = S!(Take_Ok(
		crate::Consumer::Read(Path),
		Rows,
		Why,
		Compositional::Fatal!("store: {Why}", 1)
	));

	let Boundaries = S!(Take_Ok(
		crate::Boundary::Read(Path),
		Rows,
		Why,
		Compositional::Fatal!("store: {Why}", 1)
	));

	let Holes:BBTreeMap<String, usize> = Boundaries
		.iter()
		.map(|Each| (Each.Service.clone(), Each.Holes))
		.collect();

	let Channels = S!(Take_Ok(
		crate::Channel::Read(Path),
		Rows,
		Why,
		Compositional::Fatal!("store: {Why}", 1)
	));

	let Reached:BBTreeMap<String, usize> = {
		let mut Map:BBTreeMap<String, usize> = BBTreeMap::new();

		for (_, Service) in crate::Channel::Reach(&Channels, &Services) {
			*Map.entry(Service).or_default() += 1;
		}

		Map
	};

	let mut Counts:BBTreeMap<String, BBTreeMap<String, usize>> =
		BBTreeMap::new();

	for Row in &Consumers {
		*Counts
			.entry(Row.Service.clone())
			.or_default()
			.entry(Row.Context.clone())
			.or_default() += 1;
	}

	let mut Ranked:Vec<(&crate::Service::Type, usize, usize)> = Services
		.iter()
		.filter(|Each| Each.Side == "node")
		.map(|Each| {
			let Key = format!("{}@{}", Each.ID, Each.Module);

			let Mix = Counts.get(&Key);

			let Node =
				Mix.and_then(|Each| Each.get("node")).copied().unwrap_or(0);

			let Total =
				Mix.map(|Each| Each.values().sum::<usize>()).unwrap_or(0);

			(Each, Node, Total)
		})
		.collect();

	Ranked.sort_by(|A, B| {
		B.1.cmp(&A.1).then(B.2.cmp(&A.2)).then(A.0.ID.cmp(&B.0.ID))
	});

	println!("{} node-declared service(s)", Ranked.len());

	for (Each, Node, Total) in Ranked.iter().take(20) {
		let Key = format!("{}@{}", Each.ID, Each.Module);

		let Holes = Holes.get(&Key).copied().unwrap_or(0);

		let Text = S!(Counts
			.get(&Key)
			.map(|Mix| {
				Mix.iter()
					.map(|(Context, Count)| format!("{Context}={Count}"))
					.collect::<Vec<_>>()
					.join(" ")
			})
			|> Default);

		let Reach = Reached.get(&Key).copied().unwrap_or(0);

		println!(
			"  {:<52} node={Node:<4} total={Total:<4} holes={Holes:<2} \
			 reach={Reach:<2} {Text}",
			Key
		);
	}
}

/// Print the consumer rows of one service row key (`store consumer <store>
/// <service>`).
fn Consumer_Show(Arguments:&[String]) {
	if Arguments.len() < 3 {
		Usage();
	}

	let Key = &Arguments[2];

	match crate::Consumer::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			let Owned:Vec<&crate::Consumer::Type> =
				Rows.iter().filter(|Each| &Each.Service == Key).collect();

			println!("{} consumer(s) of {Key}", Owned.len());

			for Row in Owned {
				println!("  {:<12} {}", Row.Context, Row.Module);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

/// List the consumer rows: the total and the top services with their context
/// mix.
fn Consumers(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match crate::Consumer::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			let Filter = Arguments.get(2).map(|Each| Each.as_str());

			let Rows:Vec<&crate::Consumer::Type> = Rows
				.iter()
				.filter(|Each| {
					match Filter {
						Some(Context) => Each.Context == Context,

						None => true,
					}
				})
				.collect();

			println!("{} consumer(s)", Rows.len());

			let mut Context_Totals:BBTreeMap<String, usize> = BBTreeMap::new();

			let mut By_Service:BBTreeMap<String, BBTreeMap<String, usize>> =
				BBTreeMap::new();

			for Row in &Rows {
				*Context_Totals.entry(Row.Context.clone()).or_default() += 1;

				*By_Service
					.entry(Row.Service.clone())
					.or_default()
					.entry(Row.Context.clone())
					.or_default() += 1;
			}

			let Contexts = Context_Totals
				.iter()
				.map(|(Context, Count)| format!("{Context}={Count}"))
				.collect::<Vec<_>>()
				.join(" ");

			println!("contexts	{Contexts}");

			let mut Ranked:Vec<(String, usize)> = By_Service
				.iter()
				.map(|(Key, Mix)| (Key.clone(), Mix.values().sum::<usize>()))
				.collect();

			Ranked.sort_by(|A, B| B.1.cmp(&A.1).then(A.0.cmp(&B.0)));

			for (Key, Total) in Ranked.into_iter().take(15) {
				let Mix = By_Service.get(&Key).unwrap();

				let Text = Mix
					.iter()
					.map(|(Context, Count)| format!("{Context}={Count}"))
					.collect::<Vec<_>>()
					.join(" ");

				println!("  {:<48} {:>4}  {Text}", Key, Total);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

/// List the host adapters a dispersion packs for.
fn Hosts(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match crate::Host::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} host(s)", Rows.len());

			for Each in Rows {
				println!(
					"  {:<16} {:<24} {}",
					Each.ID, Each.Root, Each.FrontendDist
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

/// Print one host adapter and its entries as JSON: the reader for the non-Rust
/// Elements (Sky's build, scripts) that place artefacts from the contract.
fn Host(Arguments:&[String]) {
	if Arguments.len() < 3 {
		Usage();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	let ID = &Arguments[2];

	let Hosts = S!(Take_Ok(crate::Host::Read(Store), Rows, Why, {
		Compositional::Fatal!("store: {Why}", 1);
	}));

	let Host =
		S!(Let_Some(Hosts.into_iter().find(|Each| &Each.ID == ID), Host, {
			Compositional::Fatal!("store: no host `{ID}`", 1);
		}));

	let Entries = S!(Take_Ok(crate::Host::Entry::Read(Store), Rows, Why, {
		Compositional::Fatal!("store: {Why}", 1);
	}));

	let Entries:Vec<serde_json::Value> = Entries
		.into_iter()
		.filter(|Each| Each.Host == *ID)
		.map(|Each| {
			serde_json::json!({
				"From":Each.From,
				"Mode":Each.Mode,
				"To":Each.To,
			})
		})
		.collect();

	let Value = serde_json::json!({
		"Entries":Entries,
		"FrontendDist":Host.FrontendDist,
		"Id":Host.ID,
		"Root":Host.Root,
	});

	println!("{Value}");
}

fn Machines(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match crate::Machine::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} transition(s)", Rows.len());

			let mut Names:Vec<String> =
				Rows.iter().map(|Each| Each.Machine.clone()).collect();

			Names.sort();

			Names.dedup();

			for Name in Names {
				let States = crate::Machine::States::Fn(&Rows, &Name);

				println!(
					"  {Name}: {} state(s), {} transition(s)",
					States.len(),
					Rows.iter().filter(|Each| Each.Machine == Name).count()
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Machine(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	let mut Rows = crate::Machine::Defaults();

	for Each in crate::Port::Defaults() {
		for Row in crate::Port::Lifecycle(&Each) {
			if Rows.iter().any(|Known| Known.Key() == Row.Key()) {
				continue;
			}

			Rows.push(Row);
		}
	}

	match crate::Machine::Write(std::path::Path::new(&Arguments[1]), &Rows) {
		Ok(Count) => println!("machine\t{Count} transition(s) written"),

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Advance(Arguments:&[String]) {
	if Arguments.len() < 5 {
		Usage();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	match crate::Machine::Read(Store) {
		Ok(Rows) => {
			match crate::Machine::Advance::Fn(
				&Rows,
				&Arguments[2],
				&Arguments[3],
				&Arguments[4],
			) {
				Ok(To) => {
					println!(
						"advance\t{}:{} --{}--> {To}",
						Arguments[2], Arguments[3], Arguments[4]
					)
				},

				Err(Why) => {
					Compositional::Fatal!("store: {Why}", 1);
				},
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Channels(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match crate::Channel::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			let Filter = Arguments.get(2).map(|Each| Each.as_str());

			let Shown:Vec<&crate::Channel::Type> = Rows
				.iter()
				.filter(|Each| {
					match Filter {
						Some(ID) => Each.ID == ID,

						None => true,
					}
				})
				.collect();

			println!("{} channel(s)", Shown.len());

			for Each in Shown.iter().take(20) {
				let Target:String = Each
					.Target
					.chars()
					.take(70)
					.collect::<String>()
					.replace('\n', " ");

				println!(
					"  {:<32} {:<24} {:<8} {:<44} {}",
					Each.ID, Each.Service, Each.Side, Each.Module, Target
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Services(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match crate::Service::Read(std::path::Path::new(&Arguments[1])) {
		Ok(mut Rows) => {
			Rows.sort_by(|A, B| {
				B.Dependents.cmp(&A.Dependents).then(A.ID.cmp(&B.ID))
			});

			println!("{} service(s)", Rows.len());

			for Each in Rows.iter().take(12) {
				println!(
					"  {:<36} {:<8} {:>4} dependents  {}",
					Each.ID, Each.Side, Each.Dependents, Each.Module
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

fn Ask(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match crate::Ask::Fn(std::path::Path::new(&Arguments[1])) {
		Ok(Artefacts) => {
			println!("{} artefact(s) published", Artefacts.len());

			for Each in &Artefacts {
				println!(
					"  {:<12} {:<8} {:<44} {}",
					Each.Element, Each.Kind, Each.At, Each.Digest
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

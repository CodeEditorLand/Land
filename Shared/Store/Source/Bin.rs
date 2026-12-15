//! # Store::Bin: the two calls a shell build can make
//!
//! ## What this is
//!
//! `store publish <store> <Element> <Kind> <At> [Variant]` - the write half,
//! callable from a build script that is not Rust. `store ask <store>` lists
//! what the store holds.
//!
//! ## Why it exists
//!
//! A Rust Element calls `Store::Publish::Fn` in-process. Sky, Worker and Cocoon
//! are driven by `pnpm` and shell, so without a tool they could not publish at
//! all - and the daisy chain would stop at the first non-Rust Element.
//!
//! ## What it refuses
//!
//! - Fewer arguments than the call needs: usage on stderr, exit 2 - a tool that
//!   guesses its arguments is a tool that publishes the wrong thing.
//! - An unknown subcommand: refused by name rather than defaulting to a read.
//! - An absent address: `Publish` refuses it, and the exit code is non-zero so
//!   a build script stops instead of continuing with a lie.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code
)]

fn main() {
	let Arguments:Vec<String> = std::env::args().skip(1).collect();

	match Arguments.first().map(|Each| Each.as_str()) {
		Some("publish") => Publish(&Arguments),

		Some("ask") => Ask(&Arguments),

		Some("poll") => Poll(&Arguments),

		Some("services") => Services(&Arguments),

		Some("channels") => Channels(&Arguments),

		Some("changes") => Changes(&Arguments),

		Some("machines") => Machines(&Arguments),

		Some("plans") => Plans(&Arguments),

		Some("routes") => Routes(&Arguments),

		Some("rails") => Rails(&Arguments),

		Some("project") => Project(&Arguments),

		Some("select") => Select(&Arguments),

		Some("subscriptions") => Subscriptions(&Arguments),

		Some("touches") => Touches(&Arguments),

		Some("manifests") => Manifests(&Arguments),

		Some("composition") => Composition(&Arguments),

		Some("verify") => Verify(&Arguments),

		Some("route") => Route(&Arguments),

		Some("plan") => Plan(&Arguments),

		Some("machine") => Machine(&Arguments),

		Some("advance") => Advance(&Arguments),

		Some("change") => Change(&Arguments),

		Some("land") => Land(&Arguments),

		Some("normalise") => Normalise(&Arguments),

		Some(Other) => {
			eprintln!(
				"store: unknown subcommand `{Other}`; expected `publish` or \
				 `ask`"
			);

			std::process::exit(2);
		},

		None => Usage(),
	}
}

fn Usage() -> ! {
	eprintln!("store change <store> <path> <before> <after> <predicate> <gate> <verdict> <at>");

	eprintln!("store land <store> <root> <path> <before> <predicate> <gate> <verdict> <at>");

	eprintln!("store normalise <store>");

	eprintln!("store machine <store>");

	eprintln!("store plan <store> <id> <file> <revision> [derivation]");

	eprintln!("store plans <store>");

	eprintln!("store route <store>");

	eprintln!("store routes <store>");

	eprintln!("store project <store> <element> <dir>");

	eprintln!("store rails <store>");

	eprintln!("store select <store> <composition>");

	eprintln!("store subscriptions <store>");

	eprintln!("store touches <store>");

	eprintln!("store manifests <store>");

	eprintln!("store composition <store> <id> [output path]");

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

	match Store::Publish::Fn(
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
			eprintln!("store: {Why}");

			std::process::exit(1);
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
	let Needs:Vec<Store::Poll::Need<'_>> = Parsed
		.iter()
		.map(|(From, Kind, Variant)| {
			Store::Poll::Need {
				From:From.as_str(),

				Kind:Kind.as_str(),

				Variant:Variant.as_str(),
			}
		})
		.collect();

	match Store::Poll::Fn(std::path::Path::new(Store), &Needs) {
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
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

fn Changes(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match Store::Change::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} change(s)", Rows.len());

			for Each in Rows.iter().take(12) {
				println!("  {:<48} {} {}", Each.Path, Each.Predicate, Each.Verdict);
			}
		},

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

fn Change(Arguments:&[String]) {
	// store change <store> <path> <before> <after> <predicate> <gate> <verdict> <at>
	if Arguments.len() < 9 {
		Usage();
	}

	let One = Store::Change::Type {
		Path:Arguments[2].clone(),

		Before:Arguments[3].clone(),

		After:Arguments[4].clone(),

		Predicate:Arguments[5].clone(),

		Gate:Arguments[6].clone(),

		Verdict:Arguments[7].clone(),

		At:Arguments[8].clone(),
	};

	match Store::Change::Write(std::path::Path::new(&Arguments[1]), &[One]) {
		Ok(Count) => println!("change\t{Count} record(s) written"),

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

fn Land(Arguments:&[String]) {
	// store land <store> <root> <path> <before> <predicate> <gate> <verdict> <at>
	if Arguments.len() < 9 {
		Usage();
	}

	match Store::Change::Landed(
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
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

fn Normalise(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match Store::Change::Normalise(std::path::Path::new(&Arguments[1])) {
		Ok(Count) => println!("normalise\t{Count} change record(s) rewritten"),

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

fn Composition(Arguments:&[String]) {
	// store composition <store> <id> [output path]
	if Arguments.len() < 3 {
		Usage();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	let Compositions = match Store::Composition::Read(Store) {
		Ok(Each) => Each,

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	};

	let Active = match Compositions.iter().find(|Each| Each.Id == Arguments[2]) {
		Some(Each) => Each,

		None => {
			eprintln!("store: composition `{}` is absent", Arguments[2]);

			std::process::exit(1);
		},
	};

	let Capabilities = Store::Capability::Read(Store).unwrap_or_default();

	let Text = match Store::Emit::Composition_Crate(Active, &Capabilities) {
		Ok(Each) => Each,

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	};

	let Out = Arguments
		.get(3)
		.map(|Each| Each.clone())
		.unwrap_or_else(|| String::from("Shared/Composition/Source/Library.rs"));

	let Path = std::path::Path::new(&Out);

	let Changed = std::fs::read_to_string(Path).map(|Each| Each != Text).unwrap_or(true);

	if Changed {
		if let Err(Why) = std::fs::write(Path, &Text) {
			eprintln!("store: {}: {Why}", Path.display());

			std::process::exit(1);
		}
	}

	println!(
		"composition\t{}\t{}\tchanged {}",
		Active.Id,
		Store::Model::Digest_Of(&Text),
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

	let Element = Arguments[2].clone();

	match Element.as_str() {
		"Mountain" => {
			let Rows = Store::Route::Read(Store).unwrap_or_default();

			let Text = Store::Model::Routes("Mountain", "working-tree", &Rows);

			match Store::Model::Write(Dir, "Commands.md", &Text) {
				Ok(At) => println!("project\tprojected {}", At.display()),

				Err(Why) => {
					eprintln!("store: {Why}");

					std::process::exit(1);
				},
			}

			let Active = Store::Selection::Active(Store).unwrap_or(Store::Selection::Type {
				Id:String::from("Active"),

				Composition:String::from("Desktop+Sky"),

				Destination:String::from("Desktop"),
			});

			let Capabilities = Store::Capability::Read(Store).unwrap_or_default();

			let Compositions = Store::Composition::Read(Store).unwrap_or_default();

			let (Rails, _) = Store::Rail::Reduce(&Capabilities, &Compositions, &Rows, &Active.Composition, &[])
				.unwrap_or((Vec::new(), Vec::new()));

			if let Some(Composition) = Compositions.iter().find(|Each| Each.Id == Active.Composition) {
				let Manifest = Store::Manifest::Derive_From_Rails(Composition, &Rails, &Capabilities, &Rows);

				let Text = Store::Model::Manifests("Mountain", "working-tree", &[Manifest]);

				match Store::Model::Write(Dir, "Manifest.md", &Text) {
					Ok(At) => println!("project\tprojected {}", At.display()),

					Err(Why) => {
						eprintln!("store: {Why}");

						std::process::exit(1);
					},
				}
			}

			let Rails = Store::Rail::Read(Store).unwrap_or_default();

			let Text = Store::Model::Rails("Mountain", "working-tree", &Rails);

			match Store::Model::Write(Dir, "Rails.md", &Text) {
				Ok(At) => println!("project\tprojected {}", At.display()),

				Err(Why) => {
					eprintln!("store: {Why}");

					std::process::exit(1);
				},
			}

			let Rows = Store::Capability::Read(Store).unwrap_or_default();

			let Text = Store::Model::Capabilities("Mountain", "working-tree", &Rows);

			match Store::Model::Write(Dir, "Capabilities.md", &Text) {
				Ok(At) => println!("project\tprojected {}", At.display()),

				Err(Why) => {
					eprintln!("store: {Why}");

					std::process::exit(1);
				},
			}
		},

		"Cocoon" => {
			let Rows = Store::Proxy::Read(Store).unwrap_or_default();

			let Text = Store::Model::Proxies("Cocoon", "working-tree", &Rows);

			match Store::Model::Write(Dir, "Proxies.md", &Text) {
				Ok(At) => println!("project\tprojected {}", At.display()),

				Err(Why) => {
					eprintln!("store: {Why}");

					std::process::exit(1);
				},
			}

			let Rows = Store::Service::Read(Store).unwrap_or_default();

			let Text = Store::Model::Services("Cocoon", "working-tree", &Rows);

			match Store::Model::Write(Dir, "Services.md", &Text) {
				Ok(At) => println!("project\tprojected {}", At.display()),

				Err(Why) => {
					eprintln!("store: {Why}");

					std::process::exit(1);
				},
			}
		},

		"Wind" => {
			let Rows = Store::Channel::Read(Store).unwrap_or_default();

			let Text = Store::Model::Channels("Wind", "working-tree", &Rows);

			match Store::Model::Write(Dir, "Channels.md", &Text) {
				Ok(At) => println!("project\tprojected {}", At.display()),

				Err(Why) => {
					eprintln!("store: {Why}");

					std::process::exit(1);
				},
			}

			let Rows = Store::Service::Read(Store).unwrap_or_default();

			let Text = Store::Model::Services("Wind", "working-tree", &Rows);

			match Store::Model::Write(Dir, "Services.md", &Text) {
				Ok(At) => println!("project\tprojected {}", At.display()),

				Err(Why) => {
					eprintln!("store: {Why}");

					std::process::exit(1);
				},
			}
		},

		"Sky" => {
			let Rows = Store::Route::Read(Store).unwrap_or_default();

			let Text = Store::Model::Routes("Sky", "working-tree", &Rows);

			match Store::Model::Write(Dir, "Commands.md", &Text) {
				Ok(At) => println!("project\tprojected {}", At.display()),

				Err(Why) => {
					eprintln!("store: {Why}");

					std::process::exit(1);
				},
			}
		},

		"Maintain" => {
			let Rows = Store::Reduction::Read(Store).unwrap_or_default();

			let Text = Store::Model::Reductions("Maintain", "working-tree", &Rows);

			match Store::Model::Write(Dir, "Reductions.md", &Text) {
				Ok(At) => println!("project\tprojected {}", At.display()),

				Err(Why) => {
					eprintln!("store: {Why}");

					std::process::exit(1);
				},
			}

			let Rows = Store::Feature::Read(Store).unwrap_or_default();

			let Text = Store::Model::Features("Maintain", "working-tree", &Rows);

			match Store::Model::Write(Dir, "Features.md", &Text) {
				Ok(At) => println!("project\tprojected {}", At.display()),

				Err(Why) => {
					eprintln!("store: {Why}");

					std::process::exit(1);
				},
			}
		},

		Other => {
			eprintln!("store: unknown element `{Other}` (expected `Mountain`, `Cocoon`, `Wind`, `Sky` or `Maintain`)");

			std::process::exit(1);
		},
	}

	Record_Projection(Store, &Element, Dir);
}

/// Record one `store project` run as a Receipt row: the digest of every file the
/// run wrote, so a projection run leaves a receipt like a derivation does.
fn Record_Projection(Store:&std::path::Path, Element:&str, Dir:&std::path::Path) {
	let Names:&[&str] = match Element {
		"Mountain" => &["Commands.md", "Manifest.md", "Rails.md", "Capabilities.md"],

		"Cocoon" => &["Proxies.md", "Services.md"],

		"Wind" => &["Channels.md", "Services.md"],

		"Sky" => &["Commands.md"],

		"Maintain" => &["Reductions.md", "Features.md"],

		_ => &[],
	};

	if Names.is_empty() {
		return;
	}

	let mut Parts:Vec<String> = Vec::new();

	for Name in Names {
		let At = Dir.join("Model").join(Name);

		let Text = std::fs::read_to_string(&At).unwrap_or_default();

		Parts.push(format!("{Name}={}", Store::Model::Digest_Of(&Text)));
	}

	let Output = Store::Model::Digest_Of(&Parts.join(";"));

	let Short:String = Output.chars().take(12).collect();

	let Row = Store::Receipt::Type {
		Element:Element.to_string(),

		Id:format!("project:{Short}"),

		Rule:String::from("store:project"),

		Revision:String::from("working-tree"),

		Output,

		Gate:String::from("cargo test -p Build"),

		Verdict:String::from("projected"),
	};

	let Projection = format!("Element/{Element}/Model");

	if let Err(Why) = Store::Receipt::Write(Store, &[Row], "store:project", &Projection) {
		eprintln!("store: receipt refused: {Why}");
	}
}

fn Rails(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	let Active = match Store::Selection::Active(Store) {
		Ok(Each) => Each.Composition,

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	};

	let Capabilities = Store::Capability::Read(Store).unwrap_or_default();

	let Compositions = Store::Composition::Read(Store).unwrap_or_default();

	let Routes = Store::Route::Read(Store).unwrap_or_default();

	let Existing = Store::Rail::Read(Store).unwrap_or_default();

	let (Rows, Touches) = match Store::Rail::Reduce(&Capabilities, &Compositions, &Routes, &Active, &Existing) {
		Ok(Each) => Each,

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	};

	if let Err(Why) = Store::Rail::Write(Store, &Rows) {
		eprintln!("store: {Why}");

		std::process::exit(1);
	}

	if let Err(Why) = Store::Rail::Write_Touches(Store, &Touches) {
		eprintln!("store: {Why}");

		std::process::exit(1);
	}

	println!("rails\t{} rail(s), {} touch(es) for {}", Rows.len(), Touches.len(), Active);
}

fn Select(Arguments:&[String]) {
	// store select <store> <composition>
	if Arguments.len() < 3 {
		Usage();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	let Compositions = Store::Composition::Read(Store).unwrap_or_default();

	if !Compositions.iter().any(|Each| Each.Id == Arguments[2]) {
		eprintln!("store: composition `{}` is absent", Arguments[2]);

		std::process::exit(1);
	}

	let mut Rows = Store::Selection::Read(Store).unwrap_or_default();

	if Rows.is_empty() {
		Rows = Store::Selection::Defaults();
	}

	for Each in Rows.iter_mut() {
		if Each.Id == "Active" {
			Each.Composition = Arguments[2].clone();
		}
	}

	if let Err(Why) = Store::Selection::Write(Store, &Rows) {
		eprintln!("store: {Why}");

		std::process::exit(1);
	}

	let Capabilities = Store::Capability::Read(Store).unwrap_or_default();

	let Routes = Store::Route::Read(Store).unwrap_or_default();

	let Existing = Store::Rail::Read(Store).unwrap_or_default();

	let (Rails, Touches) = match Store::Rail::Reduce(&Capabilities, &Compositions, &Routes, &Arguments[2], &Existing) {
		Ok(Each) => Each,

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	};

	let _ = Store::Rail::Write(Store, &Rails);

	let _ = Store::Rail::Write_Touches(Store, &Touches);

	println!("select\t{} · {} rail(s), {} touch(es)", Arguments[2], Rails.len(), Touches.len());
}

fn Subscriptions(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match Store::Subscription::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} subscription(s)", Rows.len());

			for Each in Rows {
				println!("  {:<24} {:<32} {:<12} {}", Each.Id, Each.Rail, Each.Consumer, Each.Detail);
			}
		},

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

fn Touches(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match Store::Rail::Read_Touches(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} touch(es)", Rows.len());

			for Each in Rows.iter().rev().take(16) {
				println!("  {:<44} {} {} #{}", Each.Rail, Each.Event, Each.State, Each.Seq);
			}
		},

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

fn Manifests(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match Store::Manifest::Read(std::path::Path::new(&Arguments[1])) {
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
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

fn Verify(Arguments:&[String]) {
	// store verify <store> <composition> <binary>
	if Arguments.len() < 4 {
		Usage();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	let Manifests = match Store::Manifest::Read(Store) {
		Ok(Each) => Each,

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	};

	let Manifest = match Manifests.iter().find(|Each| Each.Composition == Arguments[2]) {
		Some(Each) => Each,

		None => {
			eprintln!("store: manifest `{}` is absent", Arguments[2]);

			std::process::exit(1);
		},
	};

	let Capabilities = Store::Capability::Read(Store).unwrap_or_default();

	let Report = match Store::Manifest::Verify(Manifest, &Capabilities, std::path::Path::new(&Arguments[3])) {
		Ok(Each) => Each,

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	};

	let Clean = Report.Clean();

	let Digest = Store::Model::Digest_Of(&format!(
		"{}|{}|{:?}|{:?}|{:?}",
		Report.Composition,
		Report.Binary_Bytes,
		Report.Forbidden_Hits,
		Report.Missing_Included,
		Report.Missing_Tokens
	));

	let Receipt = Store::Receipt::Type {
		Element:String::from("Build"),

		Id:format!("manifest:{}", Report.Composition),

		Rule:String::from("manifest:verify"),

		Revision:Report.Composition.clone(),

		Output:Digest,

		Gate:String::from("Manifest::Verify"),

		Verdict:String::from(if Clean { "admitted" } else { "refused" }),
	};

	if let Err(Why) = Store::Receipt::Write(Store, &[Receipt], "manifest:verify", "receipts") {
		eprintln!("store: {Why}");

		std::process::exit(1);
	}

	println!(
		"verify\t{} bytes {} forbidden_hits {} missing_included {} missing_tokens {} => {}",
		Report.Composition,
		Report.Binary_Bytes,
		Report.Forbidden_Hits.len(),
		Report.Missing_Included.len(),
		Report.Missing_Tokens.len(),
		if Clean { "admitted" } else { "refused" }
	);

	if !Clean {
		for Each in Report.Forbidden_Hits.iter() {
			println!("  forbidden present: {Each}");
		}

		for Each in Report.Missing_Included.iter() {
			println!("  included missing: {Each}");
		}

		for Each in Report.Missing_Tokens.iter() {
			println!("  token missing: {Each}");
		}

		std::process::exit(1);
	}
}

fn Routes(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match Store::Route::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} route(s)", Rows.len());

			for Each in Rows {
				println!("  {:<44} {:<18} {:<10} {:<14} {}", Each.Command, Each.Handler, Each.Owner, Each.Capability, Each.State);
			}
		},

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

fn Route(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match Store::Route::Write(std::path::Path::new(&Arguments[1]), &Store::Route::Defaults()) {
		Ok(Count) => println!("route\t{Count} record(s) written"),

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

fn Plans(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match Store::Plan::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} plan(s)", Rows.len());

			for Each in Rows {
				println!("  {:<16} {:<24} {} {}", Each.Id, Each.Schema, Each.Digest, Each.Revision);
			}
		},

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

fn Plan(Arguments:&[String]) {
	// store plan <store> <id> <file> <revision> [derivation]
	if Arguments.len() < 5 {
		Usage();
	}

	let Derivation = Arguments.get(5).map(|Each| Each.as_str()).unwrap_or("ingest");

	match Store::Plan::Ingest(
		std::path::Path::new(&Arguments[1]),
		&Arguments[2],
		std::path::Path::new(&Arguments[3]),
		&Arguments[4],
		Derivation,
	) {
		Ok(Count) => println!("plan\t{Count} record(s) written"),

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

fn Machines(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match Store::Machine::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} transition(s)", Rows.len());

			let mut Names:Vec<String> = Rows.iter().map(|Each| Each.Machine.clone()).collect();

			Names.sort();

			Names.dedup();

			for Name in Names {
				let States = Store::Machine::States(&Rows, &Name);

				println!("  {Name}: {} state(s), {} transition(s)", States.len(), Rows.iter().filter(|Each| Each.Machine == Name).count());
			}
		},

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

fn Machine(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	let Rows = Store::Machine::Defaults();

	match Store::Machine::Write(std::path::Path::new(&Arguments[1]), &Rows) {
		Ok(Count) => println!("machine\t{Count} transition(s) written"),

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

fn Advance(Arguments:&[String]) {
	if Arguments.len() < 5 {
		Usage();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	match Store::Machine::Read(Store) {
		Ok(Rows) => match Store::Machine::Advance(&Rows, &Arguments[2], &Arguments[3], &Arguments[4]) {
			Ok(To) => println!("advance\t{}:{} --{}--> {To}", Arguments[2], Arguments[3], Arguments[4]),

			Err(Why) => {
				eprintln!("store: {Why}");

				std::process::exit(1);
			},
		},

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

fn Channels(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match Store::Channel::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} channel(s)", Rows.len());

			for Each in Rows.iter().take(12) {
				println!(
					"  {:<32} {:<24} {:<8} {}",
					Each.Id, Each.Service, Each.Side, Each.Module
				);
			}
		},

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

fn Services(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match Store::Service::Read(std::path::Path::new(&Arguments[1])) {
		Ok(mut Rows) => {
			Rows.sort_by(|A, B| {
				B.Dependents.cmp(&A.Dependents).then(A.Id.cmp(&B.Id))
			});

			println!("{} service(s)", Rows.len());

			for Each in Rows.iter().take(12) {
				println!(
					"  {:<36} {:<8} {:>4} dependents  {}",
					Each.Id, Each.Side, Each.Dependents, Each.Module
				);
			}
		},

		Err(Why) => {
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

fn Ask(Arguments:&[String]) {
	if Arguments.len() < 2 {
		Usage();
	}

	match Store::Ask::Fn(std::path::Path::new(&Arguments[1])) {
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
			eprintln!("store: {Why}");

			std::process::exit(1);
		},
	}
}

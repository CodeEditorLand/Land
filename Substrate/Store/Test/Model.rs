//! # Store::Test::Model: the requirements projection and markdown model rendering
//!
//! ## Contract
//!
//! - Store `Source` code MUST NOT contain the domain names `createDecorator` or
//!   `registerChannel` outside comments.
//! - `Model::Requirement(<Element>, <Revision>, <Records>)` MUST equal the
//!   rendered `Requirement.md`, and `Model::Gate` MUST accept only a file whose
//!   content matches the computed text (mechanism: `Result`).
//! - `Model::Family` MUST render a JSON cell containing spaces as inline code;
//!   `Model::Render` MUST escape HTML in plain cells, preserve comments, and
//!   break key chords into indented code spans.
//! - `Manifest::Verify` MUST report forbidden and missing included entries by
//!   name and pass a clean binary.
//! - When `Target/Knowledge.redb` exists, the store's projections, checks and
//!   replay MUST be current and checks MUST pass; otherwise those assertions
//!   are skipped. This gate is ignored because Store is retired in favor of
//!   Water Flow/Policy/Selfcheck.
//!
//! ## Limits
//!
//! - Most store-dependent assertions return early when `Target/Knowledge.redb`
//!   is absent, and the test writes `.md` projection files into the crate
//!   directory when it is present.
//! - The source scan reads only top-level `.rs` files in `Source` and skips
//!   comments.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::Path;

mod Support;

use Support::Scratch;

#[test]
fn no_domain_names_in_store_source() {
	let Dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("Source");

	let mut Bad:Vec<String> = Vec::new();

	let Ok(Entries) = std::fs::read_dir(&Dir) else {
		return;
	};

	for Each in Entries.flatten() {
		let Path = Each.path();

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		let Text = std::fs::read_to_string(&Path).unwrap_or_default();

		for (Index, Line) in Text.lines().enumerate() {
			let Trim = Line.trim_start();

			if Trim.starts_with("//") {
				continue;
			}

			if Line.contains("createDecorator")
				|| Line.contains("registerChannel")
			{
				Bad.push(format!("{}:{}", Path.display(), Index + 1));
			}
		}
	}

	assert!(Bad.is_empty(), "domain names in Store code: {Bad:?}");
}

// Retired with Store: live-store checks are superseded by Water's Flow,
// Policy and Selfcheck gates.
#[test]
#[ignore = "Store retired in favor of Water"]
fn the_store_requirements_projection_is_current() {
	let CrateDir = Path::new(env!("CARGO_MANIFEST_DIR"));

	Store::Spec::Emit(CrateDir, "working-tree").expect("emits");

	let Expected = Store::Model::Requirement(
		"Store",
		"working-tree",
		&Store::Spec::Record(),
	);

	Projective::File::Gate(CrateDir, "Requirement.md", &Expected)
		.expect("the store requirement projection is current");

	// The declaration is also rows in the store: the Console's `requirement`
	// observer and every consumer read the same table, not a code constant.
	let Store = match std::env::var("LAND_STORE") {
		Ok(Path) => std::path::PathBuf::from(Path),

		Err(_) => CrateDir.join("../..").join("Target/Knowledge.redb"),
	};

	if !Store.is_file() {
		return;
	}

	Store::Requirement::Write_With(
		&Store,
		&Store::Spec::Record(),
		"store:requirement",
		"Substrate/Store/Model/Requirement.md",
	)
	.expect("writes store requirements");

	let Landed = Store::Requirement::Read(&Store).expect("reads requirements");

	assert!(
		Landed
			.iter()
			.any(|Each| Each.Element == "Store" && Each.Id == "Rail_Coverage"),
		"store requirements are rows in the Requirement table"
	);

	// The source-change journal: every landed edit to Land code is a row.
	let Store = match std::env::var("LAND_STORE") {
		Ok(Path) => std::path::PathBuf::from(Path),

		Err(_) => CrateDir.join("../../Target/Knowledge.redb"),
	};

	if Store.is_file() {
		let Row = Store::Change::Read(&Store).expect("reads changes");

		let Land = CrateDir.join("../..");

		let Text = Store::Model::Changes("Land", "working-tree", &Row);

		Projective::File::Write(&Land, "Changes.md", &Text)
			.expect("writes changes");

		Projective::File::Gate(&Land, "Changes.md", &Text)
			.expect("the change journal projection is current");

		// The protocol machines: defaults are authored; the projection is
		// generated.
		let mut Machines = Store::Machine::Defaults();

		for Port in Store::Port::Defaults() {
			Machines.extend(Store::Port::Lifecycle(&Port));
		}

		Store::Machine::Write(&Store, &Machines).expect("writes machines");

		let Row = Store::Machine::Read(&Store).expect("reads machines");

		let Text = Store::Model::Machines("Store", "working-tree", &Row);

		Projective::File::Write(CrateDir, "Machines.md", &Text)
			.expect("writes machines");

		Projective::File::Gate(CrateDir, "Machines.md", &Text)
			.expect("the machines projection is current");

		let Text = Store::Model::States("Store", "working-tree", &Row);

		Projective::File::Write(CrateDir, "States.md", &Text)
			.expect("writes states");

		Projective::File::Gate(CrateDir, "States.md", &Text)
			.expect("the states projection is current");

		// Trees, capabilities, compositions and the expected compile manifest.
		let Trees = Store::Tree::Derive(&Store).expect("derives trees");

		Store::Tree::Write(&Store, &Trees).expect("writes trees");

		let Tree_Row = Store::Tree::JSON_Rows(&Store).expect("reads trees");

		let Text = Projective::Render::Family(
			"Store",
			"working-tree",
			&Store::Tree::Descriptor(),
			&Tree_Row,
		);

		Projective::File::Write(CrateDir, "Trees.md", &Text)
			.expect("writes trees projection");

		Projective::File::Gate(CrateDir, "Trees.md", &Text)
			.expect("the trees projection is current");

		let Derived =
			Store::Capability::Derive(&Store).expect("derives capabilities");

		Store::Capability::Write(&Store, &Derived)
			.expect("writes capabilities");

		let Capabilities =
			Store::Capability::Read(&Store).expect("reads capabilities");

		let Text =
			Store::Model::Capabilities("Store", "working-tree", &Capabilities);

		Projective::File::Write(CrateDir, "Capabilities.md", &Text)
			.expect("writes capabilities");

		Projective::File::Gate(CrateDir, "Capabilities.md", &Text)
			.expect("the capabilities projection is current");

		// Authored routes: command -> handler, owner, required capability
		// (written after capabilities: validation checks the capability
		// exists).
		Store::Route::Write(&Store, &Store::Route::Defaults())
			.expect("writes routes");

		let Row = Store::Route::Read(&Store).expect("reads routes");

		let Text = Store::Model::Routes("Store", "working-tree", &Row);

		Projective::File::Write(CrateDir, "Routes.md", &Text)
			.expect("writes routes");

		Projective::File::Gate(CrateDir, "Routes.md", &Text)
			.expect("the routes projection is current");

		Store::Composition::Write(&Store, &Store::Composition::Defaults())
			.expect("writes compositions");

		let Compositions =
			Store::Composition::Read(&Store).expect("reads compositions");

		let Text =
			Store::Model::Compositions("Store", "working-tree", &Compositions);

		Projective::File::Write(CrateDir, "Compositions.md", &Text)
			.expect("writes compositions");

		Projective::File::Gate(CrateDir, "Compositions.md", &Text)
			.expect("the compositions projection is current");

		let Routes = Store::Route::Read(&Store).expect("reads routes");

		let Manifests:Vec<Store::Manifest::Type> = Compositions
			.iter()
			.map(|One| {
				let (Rails, _) = Store::Rail::Reduce(
					&Capabilities,
					&Compositions,
					&Routes,
					&One.Id,
					&[],
				)
				.expect("reduces rails");

				Store::Manifest::Derive_From_Rails(
					One,
					&Rails,
					&Capabilities,
					&Routes,
				)
			})
			.collect();

		Store::Manifest::Write(&Store, &Manifests).expect("writes manifests");

		let Row = Store::Manifest::Read(&Store).expect("reads manifests");

		let Text = Store::Model::Manifests("Store", "working-tree", &Row);

		Projective::File::Write(CrateDir, "Manifests.md", &Text)
			.expect("writes manifests");

		Projective::File::Gate(CrateDir, "Manifests.md", &Text)
			.expect("the manifests projection is current");

		// Rails: selections, subscriptions, reducer, journal.
		Store::Constraint::Write(&Store, &Store::Constraint::Defaults())
			.expect("writes constraints");

		Store::Selection::Write(&Store, &Store::Selection::Defaults())
			.expect("writes selections");

		let Subscriptions = Store::Subscription::Derive(&Capabilities);

		Store::Subscription::Write(&Store, &Subscriptions)
			.expect("writes subscriptions");

		let Active =
			Store::Selection::Active(&Store).expect("active selection");

		let Existing = Store::Rail::Read(&Store).unwrap_or_default();

		let (Rails, Touches) = Store::Rail::Reduce(
			&Capabilities,
			&Compositions,
			&Routes,
			&Active.Composition,
			&Existing,
		)
		.expect("reduces rails");

		Store::Rail::Write(&Store, &Rails).expect("writes rails");

		Store::Rail::Write_Touches(&Store, &Touches).expect("writes touches");

		let Row = Store::Rail::Read(&Store).expect("reads rails");

		let Text = Store::Model::Rails("Store", "working-tree", &Row);

		Projective::File::Write(CrateDir, "Rails.md", &Text)
			.expect("writes rails");

		Projective::File::Gate(CrateDir, "Rails.md", &Text)
			.expect("the rails projection is current");

		let Row = Store::Rail::Read_Touches(&Store).expect("reads touches");

		let Text = Store::Model::Touches("Store", "working-tree", &Row);

		Projective::File::Write(CrateDir, "Touches.md", &Text)
			.expect("writes touches");

		Projective::File::Gate(CrateDir, "Touches.md", &Text)
			.expect("the touches projection is current");

		let Row =
			Store::Subscription::Read(&Store).expect("reads subscriptions");

		let Text = Store::Model::Subscriptions("Store", "working-tree", &Row);

		Projective::File::Write(CrateDir, "Subscriptions.md", &Text)
			.expect("writes subscriptions");

		Projective::File::Gate(CrateDir, "Subscriptions.md", &Text)
			.expect("the subscriptions projection is current");

		let Row = Store::Selection::Read(&Store).expect("reads selections");

		let Text = Store::Model::Selections("Store", "working-tree", &Row);

		Projective::File::Write(CrateDir, "Selections.md", &Text)
			.expect("writes selections");

		Projective::File::Gate(CrateDir, "Selections.md", &Text)
			.expect("the selections projection is current");

		// Checks, diagnostics and the reduction journal.
		Store::Check::Write(&Store, &Store::Check::Defaults())
			.expect("writes checks");

		let Digest = Projective::File::Digest_Of(
			&Store::Rail::Read(&Store)
				.expect("reads rails")
				.iter()
				.map(|Each| format!("{}={}", Each.Id, Each.State))
				.collect::<Vec<_>>()
				.join(";"),
		);

		Store::Reduction::Append(&Store, "Rail::Reduce", &Digest, &[])
			.expect("appends reduction");

		Store::Need::Write(&Store, &Store::Need::Defaults())
			.expect("writes needs");

		Store::Terminal::Write(&Store, &Store::Terminal::Defaults())
			.expect("writes terminals");

		Store::Connection::Write(&Store, &Store::Connection::Defaults())
			.expect("writes connections");

		Store::Reducer::Run(&Store, "Connection::Derive")
			.expect("derives connections");

		Store::View::Write(
			&Store,
			&Store::View::Derive(&Store).expect("derives views"),
		)
		.expect("writes views");

		Store::Column::Write(
			&Store,
			&Store::Column::Derive(&Store).expect("derives columns"),
		)
		.expect("writes columns");

		Store::Index::Write(
			&Store,
			&Store::Index::Derive(&Store).expect("derives indexes"),
		)
		.expect("writes indexes");

		Store::Listener::Write(
			&Store,
			&Store::Listener::Derive(&Store).expect("derives listeners"),
		)
		.expect("writes listeners");

		Store::Error::Write(&Store, &Store::Error::Defaults())
			.expect("writes errors");

		let mut Families = Store::StateFamily::Read(&Store).unwrap_or_default();

		for Each in
			Store::StateFamily::From_Machines(&Store).unwrap_or_default()
		{
			if !Families
				.iter()
				.any(|One| One.Name == Each.Name && One.Module == Each.Module)
			{
				Families.push(Each);
			}
		}

		Store::StateFamily::Write(&Store, &Families)
			.expect("writes state families");

		Store::Position::Write(
			&Store,
			&Store::Position::Derive(&Store).expect("derives positions"),
		)
		.expect("writes positions");

		Store::Env::Write(
			&Store,
			&Store::Env::Derive(&Land).expect("derives env keys"),
		)
		.expect("writes env keys");

		Store::Require::Write(
			&Store,
			&Store::Require::Derive(&Land).expect("derives requirements"),
		)
		.expect("writes requirements");

		Store::Reference::Write(&Store, &Store::Reference::Defaults())
			.expect("writes references");

		Store::Decision::Write(&Store, &Store::Decision::Defaults())
			.expect("writes decisions");

		Store::Host::Write(&Store, &Store::Host::Defaults())
			.expect("writes hosts");

		Store::Host::Entry::Write(&Store, &Store::Host::Entry::Defaults())
			.expect("writes host entries");

		Store::Boundary::Write(
			&Store,
			&Store::Boundary::Derive(&Store).expect("derives boundaries"),
		)
		.expect("writes boundaries");

		Store::Substitution::Write(&Store, &Store::Substitution::Defaults())
			.expect("writes substitutions");

		let Keys = Store::Key::Collect(&Store).expect("collects keys");

		Store::Key::Write(&Store, &Keys).expect("writes keys");

		Store::Reducer::Write(&Store, &Store::Reducer::Defaults())
			.expect("writes reducers before checks");

		let Keys =
			Store::Key::Collect(&Store).expect("collects keys after reducers");

		Store::Key::Write(&Store, &Keys).expect("writes keys after reducers");

		Store::Family::Rehash(&Store).expect("rehashes family digests");

		let Diagnostics = Store::Check::Run(&Store).expect("runs checks");

		assert!(Diagnostics.is_empty(), "checks must pass: {Diagnostics:?}");

		let Row = Store::Check::Read(&Store).expect("reads checks");

		let Text = Store::Model::Checks("Store", "working-tree", &Row);

		Projective::File::Write(CrateDir, "Checks.md", &Text)
			.expect("writes checks");

		Projective::File::Gate(CrateDir, "Checks.md", &Text)
			.expect("the checks projection is current");

		let Row =
			Store::Check::Read_Diagnostics(&Store).expect("reads diagnostics");

		let Text = Store::Model::Diagnostics("Store", "working-tree", &Row);

		Projective::File::Write(CrateDir, "Diagnostics.md", &Text)
			.expect("writes diagnostics");

		Projective::File::Gate(CrateDir, "Diagnostics.md", &Text)
			.expect("the diagnostics projection is current");

		let Row = Store::Reduction::Read(&Store).expect("reads reductions");

		let Text = Store::Model::Reductions("Store", "working-tree", &Row);

		Projective::File::Write(CrateDir, "Reductions.md", &Text)
			.expect("writes reductions");

		Projective::File::Gate(CrateDir, "Reductions.md", &Text)
			.expect("the reductions projection is current");

		// Reducers and features: the registries the Console and gates read.
		Store::Reducer::Write(&Store, &Store::Reducer::Defaults())
			.expect("writes reducers");

		let Row = Store::Reducer::Read(&Store).expect("reads reducers");

		let Text = Store::Model::Reducers("Store", "working-tree", &Row);

		Projective::File::Write(CrateDir, "Reducers.md", &Text)
			.expect("writes reducers");

		Projective::File::Gate(CrateDir, "Reducers.md", &Text)
			.expect("the reducers projection is current");

		let Order =
			Store::Cascade::Order(&Store).expect("derives the cascade order");

		assert_eq!(
			Order,
			vec![
				"Tree::Derive",
				"Capability::Derive",
				"Subscription::Derive",
				"Position::Derive",
				"Selection::Derive",
				"Rail::Reduce",
				"Manifest::Derive_From_Rails",
				"Feature::Derive",
				"Check::Run",
				"S2::Reflow",
				"Freeze::Run",
				"Lock::Verify"
			],

			"the cascade order is derived from the Reducer graph"
		);

		// Seed only when empty: a derived Feature table (Feature::Derive from
		// the VSCode Schema) must survive a re-run of this gate.
		if Store::Feature::Read(&Store)
			.map(|Row| Row.is_empty())
			.unwrap_or(true)

		{
			let Seeded =
				Store::Feature::Derive(&Store).expect("derives features");

			Store::Feature::Write(&Store, &Seeded).expect("writes features");
		}

		let Row = Store::Feature::Read(&Store).expect("reads features");

		let Text = Store::Model::Features("Store", "working-tree", &Row);

		Projective::File::Write(CrateDir, "Features.md", &Text)
			.expect("writes features");

		Projective::File::Gate(CrateDir, "Features.md", &Text)
			.expect("the features projection is current");

		Store::Port::Write(&Store, &Store::Port::Defaults())
			.expect("writes ports");

		// Commitlog is not projected: its `Writes` field carries the full
		// added/removed key list per transaction, so the table grows without
		// bound and cannot be committed.
		for Family in [
			Store::Adapter::Descriptor(),

			Store::Candidate::Descriptor(),

			Store::Tool::Descriptor(),

			Store::Session::Descriptor(),

			Store::Turn::Descriptor(),

			Store::FactKind::Descriptor(),

			Store::Mined::Descriptor(),

			Store::Port::Descriptor(),

			Store::Step::Descriptor(),

			Store::Constraint::Descriptor(),

			Store::Boundary::Descriptor(),

			Store::Host::Descriptor(),

			Store::Host::Entry::Descriptor(),

			Store::Consumer::Descriptor(),

			Store::Schedule::Descriptor(),

			Store::Connection::Descriptor(),

			Store::Freeze::Descriptor(),

			Store::Lock::Descriptor(),

			Store::View::Descriptor(),

			Store::ProducedBy::Descriptor(),

			Store::Concept::Descriptor(),

			Store::Column::Descriptor(),

			Store::Filter::Descriptor(),

			Store::Listener::Descriptor(),

			Store::Index::Descriptor(),
		] {
			let Row = (Family.Rows)(&Store).expect("reads family rows");

			let Text = Projective::Render::Family(
				"Store",

				"working-tree",

				&Family,

				&Row,
			);

			let File = format!("{}.md", Family.Title);

			Projective::File::Write(CrateDir, &File, &Text)
				.expect("writes family projection");

			Projective::File::Gate(CrateDir, &File, &Text)
				.expect("the family projection is current");
		}

		let State = Store::Replay::Fn(&Store).expect("replays the store");

		let Text = Store::Model::Replay("Store", "working-tree", &State);

		Projective::File::Write(CrateDir, "Replay.md", &Text)
			.expect("writes replay");

		Projective::File::Gate(CrateDir, "Replay.md", &Text)
			.expect("the replay projection is current");
	}
}

#[test]
fn a_json_cell_with_spaces_renders_as_inline_code() {

	let Row = vec![serde_json::json!({
		"Id": "motif-probe",
		"Subject": "probe",
		"Kind": "FactKind",
		"Phase": "review",
		"Score": 0,
		"Why": "proposed during review",
		"Evidence": ["count=15 modules=5 sample=vs/file.ts:89"],
		"Gate": "Rest-facts",
		"Status": "Proposed",
		"Tool": "",
		"Input": "",
		"Output": "",
	})];

	let Text = Projective::Render::Family(
		"Store",

		"working-tree",

		&Store::Candidate::Descriptor(),

		&Row,
	);

	assert!(
		Text.contains("`[\"count=15 modules=5 sample=vs/file.ts:89\"]`"),

		"a JSON cell with spaces is inline code: {Text}"
	);

	assert!(
		Text.contains("| proposed during review |"),

		"prose stays plain: {Text}"
	);
}

#[test]
fn a_plain_cell_escapes_html_and_when_keeps_comments() {

	let Text = Projective::Render::Render(
		"Store",

		"Probe",

		"working-tree",

		&["When", "Why"],

		&[vec![
			String::from(
				"ContextKeyExpr.and(\n\t// note, with ( paren\n\tA,\n\tB\n)",
			),

			String::from("Element/<X>/ prefix"),
		]],
	);

	assert!(
		Text.contains("`// note, with ( paren`"),

		"a comment stays one code span: {Text}"
	);

	assert!(
		Text.contains("&lt;X>"),

		"a placeholder renders instead of vanishing as a tag: {Text}"
	);
}

#[test]
fn a_key_chord_is_broken_and_indented() {

	let Text = Projective::Render::Render(
		"Store",

		"Probe",

		"working-tree",

		&["Key"],

		&[vec![String::from(
			"KeyMod.CtrlCmd | KeyMod.Shift | KeyCode.LeftArrow",
		)]],
	);

	assert!(
		Text.contains(
			"`KeyMod.CtrlCmd`<br>&nbsp;&nbsp;&nbsp;&nbsp;`\\| \
			 KeyMod.Shift`<br>&nbsp;&nbsp;&nbsp;&nbsp;`\\| KeyCode.LeftArrow`"
		),

		"a chord breaks one key part per indented line: {Text}"
	);
}

#[test]
fn manifest_verify_names_leaks() {

	let Dir = Scratch("manifest-verify");

	let Capabilities = Store::Capability::Defaults();

	let Routes = Store::Route::Defaults();

	let Headless = Store::Composition::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Headless")
		.expect("Headless composition");

	let Manifest = Store::Manifest::Derive(&Headless, &Capabilities, &Routes);

	let mut Clean:String = String::new();

	for Item in &Manifest.Included {
		if let Some(Rest) = Item.strip_prefix("route:") {
			Clean.push_str(Rest.split('|').next().unwrap_or(""));

			Clean.push(' ');
		}
	}

	for Capability in &Capabilities {
		if Manifest
			.Included
			.iter()
			.any(|Each| *Each == format!("cap:{}", Capability.Id))

		{
			for Token in &Capability.Tokens {
				Clean.push_str(Token);

				Clean.push(' ');
			}
		}
	}

	std::fs::write(&Dir, Clean.as_bytes()).expect("writes probe");

	let Report = Store::Manifest::Verify(&Manifest, &Capabilities, &Dir)
		.expect("verifies");

	assert!(Report.Clean(), "clean binary must pass: {Report:?}");

	std::fs::write(&Dir, b"leaked sky://command/execute and CloseDocument")
		.expect("writes probe");

	let Report = Store::Manifest::Verify(&Manifest, &Capabilities, &Dir)
		.expect("verifies");

	assert!(!Report.Clean());

	assert!(
		Report
			.Forbidden_Hits
			.iter()
			.any(|Each| Each == "sky://command/execute")
	);

	assert!(Report.Forbidden_Hits.iter().any(|Each| Each == "CloseDocument"));

	let Desktop = Store::Composition::Defaults()
		.into_iter()
		.find(|Each| Each.Id == "Desktop+Sky")
		.expect("Desktop composition");

	let Manifest = Store::Manifest::Derive(&Desktop, &Capabilities, &Routes);

	std::fs::write(
		&Dir,

		b"binary with sky://command/execute and CloseDocument",
	)
	.expect("writes probe");

	let Report = Store::Manifest::Verify(&Manifest, &Capabilities, &Dir)
		.expect("verifies");

	assert!(
		Report.Forbidden_Hits.is_empty(),

		"Desktop must have no forbidden hits"
	);

	assert!(
		Report
			.Missing_Included
			.iter()
			.any(|Each| Each.contains("workbench.action.files.save")),

		"missing included routes must be named: {Report:?}"
	);
}

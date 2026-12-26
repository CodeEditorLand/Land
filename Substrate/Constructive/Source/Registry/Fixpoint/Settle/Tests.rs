//! # Constructive::Registry::Fixpoint::Settle::Tests: ordered batch write parity
//!
//! ## Contract
//!
//! - `Write_All_With(<Templates>, <Dir>, 1)` MUST write the same bytes as the
//!   serial `Output::Write` loop, in template order, and report each file's
//!   `changed` flag in that order.
//! - `Write_All_With(<Templates>, <Dir>, <N>)` MUST return the same flags and
//!   bytes as one worker for every template count, and a rerun through either
//!   entry point MUST report every file unchanged.
//! - A failing template MUST return the first error in template order, equal to
//!   the error the sequential loop returns, for one or many workers.
//! - Duplicate template file names MUST fall back to sequential input order so
//!   the last template's bytes win.
//! - `Jobs_Of` MUST keep template order and stamp the shared producer.
//! - `Write_Targets_Under(<Expanded>, <Out_Dir>, 1)` MUST write the same bytes
//!   as the serial `Output::Write_Target` loop into `<Out_Dir>/Expanded/`, in
//!   expanded order, and report each file's `changed` flag in that order.
//! - `Write_Targets_Under(<Expanded>, <Out_Dir>, <N>)` MUST return the same
//!   flags and bytes as one worker for every target count, and a rerun through
//!   either worker count MUST report every target unchanged.
//! - A failing target MUST return the first error in expanded order, equal to
//!   the error the serial target loop returns, for one or many workers.
//! - Duplicate target file names MUST fall back to sequential input order so
//!   the last target's bytes win.
//! - `Target_Paths_From` MUST mirror `Output::Write_Target`
//!   (`OUT_DIR/Expanded/<File>`), return `Ok` for an empty target set even
//!   without `OUT_DIR`, and keep `"OUT_DIR is not set"` for a non-empty set
//!   without `OUT_DIR`.
//!
//! ## Limits
//!
//! - Emits `.rs` templates and expanded targets into scratch directories under
//!   the system temp directory; does not run the full `Settle::Fn` fixed point
//!   (the build script gate owns that).
//! - Target tests pass an explicit `Out_Dir` to `Write_Targets_Under` and
//!   compare against a serial `Emit::Write` reference mirroring
//!   `Output::Write_Target`; they never mutate the process `OUT_DIR`
//!   environment variable, so they cannot race other tests.
//! - Worker counts are passed explicitly through `Emit::Batch::Fn_With`; the
//!   env knob parsing itself is gated in `Eliminate::Stage::Emit::Batch`.

use super::*;

/// A fresh scratch root removed on drop.
struct Temp {
	Root:PathBuf,
}

impl Temp {
	/// Create an empty scratch root for one test.
	fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir().join(format!(
			"constructive-fixpoint-settle-{}-{Name}",
			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch root");

		Self { Root }
	}

	/// One named output directory under the scratch root.
	fn Dir(&self, Name:&str) -> PathBuf { self.Root.join(Name) }
}

impl Drop for Temp {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

/// The pre-batch serial target loop with `OUT_DIR` replaced by an explicit
/// root: writes every expanded `(File, Text)` to `<Out_Dir>/Expanded/<File>`
/// through `Emit::Write` with the shared provenance producer, exactly as
/// `Output::Write_Target::Fn` does, and returns the first error as its
/// `String`.
fn Serial_Targets(
	Expanded:&[(String, String)],

	Out_Dir:&Path,
) -> Result<(), String> {
	for (File, Text) in Expanded {
		Eliminate::Stage::Emit::Write(
			&Out_Dir.join("Expanded").join(File),
			Text,
			super::Producer,
		)
		.map(|_| ())
		.map_err(|Each| Each.to_string())?;
	}

	Ok(())
}

/// `Count` valid Rust templates in deterministic order.
fn Templates(Count:usize) -> Vec<(String, String)> {
	(0..Count)
		.map(|Index| {
			(
				format!("Registry_{Index:02}.rs"),
				format!(
					"pub const COUNT:usize = {Index};\n\
					 pub const ALL:&[usize] = &[{Index}];\n"
				),
			)
		})
		.collect()
}

/// The default worker count runs the unchanged serial loop: byte-identical to
/// `Output::Write::Fn` for every template, and a rerun reports every file
/// unchanged.
#[test]
fn Sequential_Write_All_Matches_The_Serial_Write_Loop() {
	let Temp = Temp::New("sequential");

	let Reference = Temp.Dir("reference");

	let Dir = Temp.Dir("batch");

	let Templates = Templates(6);

	for (File, Text) in &Templates {
		crate::Registry::Output::Write::Fn(File, Text, Some(&Reference))
			.expect("serial reference emit");
	}

	let Flags = Write_All_With(&Templates, Some(&Dir), 1)
		.expect("sequential batch emit");

	assert_eq!(vec![true; Templates.len()], Flags, "every file is new");

	for (File, _) in &Templates {
		assert_eq!(
			std::fs::read(Reference.join(File)).expect("reference read"),
			std::fs::read(Dir.join(File)).expect("batch read"),
			"{File} bytes match the serial Output::Write loop"
		);
	}

	assert_eq!(
		vec![false; Templates.len()],
		Write_All_With(&Templates, Some(&Dir), 1).expect("sequential rerun"),
		"a rerun reports every file unchanged in template order"
	);
}

/// Parallel emit returns the sequential flags and writes byte-identical files;
/// a rerun through the explicit or the env-configured entry point reports
/// every file unchanged.
#[test]
fn Parallel_Write_All_Matches_Sequential_Bytes_And_Flags() {
	let Temp = Temp::New("parallel");

	let Sequential = Temp.Dir("sequential");

	let Parallel = Temp.Dir("parallel");

	let Templates = Templates(24);

	let Sequential_Flags = Write_All_With(&Templates, Some(&Sequential), 1)
		.expect("sequential emit");

	let Parallel_Flags =
		Write_All_With(&Templates, Some(&Parallel), 8).expect("parallel emit");

	assert_eq!(vec![true; 24], Sequential_Flags);

	assert_eq!(
		Sequential_Flags, Parallel_Flags,
		"flags stay in template order"
	);

	for (File, _) in &Templates {
		assert_eq!(
			std::fs::read(Sequential.join(File)).expect("sequential read"),
			std::fs::read(Parallel.join(File)).expect("parallel read"),
			"{File} bytes match for 1 and 8 workers"
		);
	}

	assert_eq!(
		vec![false; 24],
		Write_All_With(&Templates, Some(&Parallel), 8).expect("parallel rerun"),
		"a rerun reports every file unchanged"
	);

	assert_eq!(
		vec![false; 24],
		Write_All(&Templates, Some(&Parallel)).expect("env-configured rerun"),
		"the env-configured entry point reports every file unchanged"
	);
}

/// Changed flags follow template order even when only some templates are
/// already up to date: odd templates pre-exist, even ones are new.
#[test]
fn Flags_Follow_Template_Order() {
	let Temp = Temp::New("flags-order");

	let Dir = Temp.Dir("generated");

	let Templates = Templates(8);

	let Pre_Emit:Vec<(String, String)> = Templates
		.iter()
		.enumerate()
		.filter(|(Index, _)| Index % 2 == 1)
		.map(|(_, Each)| Each.clone())
		.collect();

	assert_eq!(
		vec![true; Pre_Emit.len()],
		Write_All_With(&Pre_Emit, Some(&Dir), 1)
			.expect("pre-emit odd templates")
	);

	let Flags =
		Write_All_With(&Templates, Some(&Dir), 8).expect("parallel emit");

	let Expected:Vec<bool> =
		(0..Templates.len()).map(|Index| Index % 2 == 0).collect();

	assert_eq!(
		Expected, Flags,
		"changed flags follow template order, not worker completion order"
	);
}

/// The first invalid template in input order is the error for one or many
/// workers, and its text equals the sequential refusal.
#[test]
fn First_Error_In_Input_Order_Matches_Sequential() {
	let Temp = Temp::New("error-order");

	// Both runs target one directory so the file path embedded in the refusal
	// is the same; the error text then differs only if the wrong job failed.
	let Dir = Temp.Dir("generated");

	let Templates = vec![
		("A.rs".to_string(), "pub const A:usize = 1;\n".to_string()),
		("B.rs".to_string(), "pub fn Broken( {\n".to_string()),
		("C.rs".to_string(), "pub fn Also_Broken( {\n".to_string()),
		("D.rs".to_string(), "pub const D:usize = 4;\n".to_string()),
	];

	let Sequential_Error = Write_All_With(&Templates, Some(&Dir), 1)
		.expect_err("sequential refuses B.rs");

	let Parallel_Error = Write_All_With(&Templates, Some(&Dir), 8)
		.expect_err("parallel refuses B.rs");

	assert!(
		Sequential_Error.contains("B.rs"),
		"the first invalid template names B.rs: {Sequential_Error}"
	);

	assert!(
		!Sequential_Error.contains("C.rs"),
		"the later invalid template is not the returned error: \
		 {Sequential_Error}"
	);

	assert_eq!(
		Sequential_Error, Parallel_Error,
		"the first error in template order matches the sequential error"
	);

	assert!(
		Dir.join("A.rs").is_file(),
		"A.rs is written before the error in both runs"
	);
}

/// Two templates naming one file fall back to sequential input order, so the
/// last template's bytes win as they did in the serial loop.
#[test]
fn Duplicate_Template_Path_Falls_Back_Sequential() {
	let Temp = Temp::New("duplicate");

	let Dir = Temp.Dir("generated");

	let Reference = Temp.Dir("reference");

	let First = "pub const WHO:&str = \"first\";\n";

	let Second = "pub const WHO:&str = \"second\";\n";

	let Templates = vec![
		("Same.rs".to_string(), First.to_string()),
		("Same.rs".to_string(), Second.to_string()),
	];

	let Flags =
		Write_All_With(&Templates, Some(&Dir), 8).expect("duplicate emit");

	assert_eq!(vec![true, true], Flags);

	Write_All_With(&[Templates[1].clone()], Some(&Reference), 1)
		.expect("reference emit of the last writer");

	assert_eq!(
		std::fs::read(Reference.join("Same.rs")).expect("reference read"),
		std::fs::read(Dir.join("Same.rs")).expect("duplicate read"),
		"the last template in input order wins as it does sequentially"
	);
}

/// Job construction keeps template order, resolves every path under `Dir`, and
/// carries each template's text with the shared provenance producer.
#[test]
fn Jobs_Reflect_Template_Order_And_Producer() {
	let Temp = Temp::New("jobs");

	let Templates = vec![
		("First.rs".to_string(), "pub const FIRST:usize = 1;\n".to_string()),
		("Second.rs".to_string(), "pub const SECOND:usize = 2;\n".to_string()),
	];

	let Dir = Temp.Dir("generated");

	let Paths = Paths_Of(&Templates, Some(&Dir)).expect("paths");

	assert_eq!(vec![Dir.join("First.rs"), Dir.join("Second.rs")], Paths);

	let Jobs = Jobs_Of(&Paths, &Templates);

	assert_eq!(2, Jobs.len());

	for (Index, (At, Text, Stamped)) in Jobs.iter().enumerate() {
		assert_eq!(
			Paths[Index].as_path(),
			*At,
			"job {Index} keeps template order"
		);

		assert_eq!(
			Templates[Index].1.as_str(),
			*Text,
			"job {Index} carries the template text"
		);

		assert_eq!(
			super::Producer,
			*Stamped,
			"job {Index} carries the shared producer"
		);
	}
}

/// The default one-worker target batch writes the same bytes as the serial
/// `Output::Write_Target` loop, in expanded order, into `Expanded/`, and a
/// rerun reports every target unchanged.
#[test]
fn Sequential_Write_Targets_Matches_The_Serial_Target_Loop() {
	let Temp = Temp::New("target-sequential");

	let Reference = Temp.Dir("reference");

	let Out_Dir = Temp.Dir("target");

	let Expanded = Templates(6);

	Serial_Targets(&Expanded, &Reference)
		.expect("serial reference target emit");

	let Flags = Write_Targets_Under(&Expanded, &Out_Dir, 1)
		.expect("sequential target batch emit");

	assert_eq!(vec![true; Expanded.len()], Flags, "every target is new");

	for (File, _) in &Expanded {
		assert_eq!(
			std::fs::read(Reference.join("Expanded").join(File))
				.expect("reference target read"),
			std::fs::read(Out_Dir.join("Expanded").join(File))
				.expect("batch target read"),
			"{File} target bytes match the serial Output::Write_Target loop"
		);
	}

	assert_eq!(
		vec![false; Expanded.len()],
		Write_Targets_Under(&Expanded, &Out_Dir, 1)
			.expect("sequential target rerun"),
		"a rerun reports every target unchanged in expanded order"
	);
}

/// Parallel target emit returns the sequential flags and writes byte-identical
/// files under `Expanded/`; a rerun through either worker count reports every
/// target unchanged.
#[test]
fn Parallel_Write_Targets_Matches_Sequential_Bytes_And_Flags() {
	let Temp = Temp::New("target-parallel");

	let Sequential = Temp.Dir("sequential");

	let Parallel = Temp.Dir("parallel");

	let Expanded = Templates(24);

	let Sequential_Flags = Write_Targets_Under(&Expanded, &Sequential, 1)
		.expect("sequential target emit");

	let Parallel_Flags = Write_Targets_Under(&Expanded, &Parallel, 8)
		.expect("parallel target emit");

	assert_eq!(vec![true; 24], Sequential_Flags);

	assert_eq!(
		Sequential_Flags, Parallel_Flags,
		"target flags stay in expanded order"
	);

	for (File, _) in &Expanded {
		assert_eq!(
			std::fs::read(Sequential.join("Expanded").join(File))
				.expect("sequential target read"),
			std::fs::read(Parallel.join("Expanded").join(File))
				.expect("parallel target read"),
			"{File} target bytes match for 1 and 8 workers"
		);
	}

	assert_eq!(
		vec![false; 24],
		Write_Targets_Under(&Expanded, &Parallel, 8)
			.expect("parallel target rerun"),
		"a rerun reports every target unchanged"
	);

	assert_eq!(
		vec![false; 24],
		Write_Targets_Under(&Expanded, &Parallel, 1)
			.expect("sequential target rerun"),
		"the one-worker rerun also reports every target unchanged"
	);
}

/// Target changed flags follow expanded order even when only some targets are
/// already up to date: odd targets pre-exist, even ones are new.
#[test]
fn Target_Flags_Follow_Expanded_Order() {
	let Temp = Temp::New("target-flags-order");

	let Out_Dir = Temp.Dir("target");

	let Expanded = Templates(8);

	let Pre_Emit:Vec<(String, String)> = Expanded
		.iter()
		.enumerate()
		.filter(|(Index, _)| Index % 2 == 1)
		.map(|(_, Each)| Each.clone())
		.collect();

	assert_eq!(
		vec![true; Pre_Emit.len()],
		Write_Targets_Under(&Pre_Emit, &Out_Dir, 1)
			.expect("pre-emit odd targets")
	);

	let Flags = Write_Targets_Under(&Expanded, &Out_Dir, 8)
		.expect("parallel target emit");

	let Expected:Vec<bool> =
		(0..Expanded.len()).map(|Index| Index % 2 == 0).collect();

	assert_eq!(
		Expected, Flags,
		"changed flags follow expanded target order, not worker completion \
		 order"
	);
}

/// The first invalid target in expanded input order is the error for one or
/// many workers, and its text equals the sequential refusal.
#[test]
fn Target_First_Error_In_Input_Order_Matches_Sequential() {
	let Temp = Temp::New("target-error-order");

	let Out_Dir = Temp.Dir("target");

	let Expanded = vec![
		("A.rs".to_string(), "pub const A:usize = 1;\n".to_string()),
		("B.rs".to_string(), "pub fn Broken( {\n".to_string()),
		("C.rs".to_string(), "pub fn Also_Broken( {\n".to_string()),
		("D.rs".to_string(), "pub const D:usize = 4;\n".to_string()),
	];

	let Sequential_Error = Serial_Targets(&Expanded, &Out_Dir)
		.expect_err("serial loop refuses B.rs");

	let Parallel_Error = Write_Targets_Under(&Expanded, &Out_Dir, 8)
		.expect_err("parallel target batch refuses B.rs");

	assert!(
		Sequential_Error.contains("B.rs"),
		"the first invalid target names B.rs: {Sequential_Error}"
	);

	assert!(
		!Sequential_Error.contains("C.rs"),
		"the later invalid target is not the returned error: \
		 {Sequential_Error}"
	);

	assert_eq!(
		Sequential_Error, Parallel_Error,
		"the first error in expanded target order matches the sequential error"
	);

	assert!(
		Out_Dir.join("Expanded").join("A.rs").is_file(),
		"A.rs is written before the error in both runs"
	);
}

/// Two targets naming one expanded file fall back to sequential input order,
/// so the last target's bytes win as they did in the serial loop.
#[test]
fn Duplicate_Target_Path_Falls_Back_Sequential() {
	let Temp = Temp::New("target-duplicate");

	let Out_Dir = Temp.Dir("target");

	let Reference = Temp.Dir("reference");

	let First = "pub const WHO:&str = \"first\";\n";

	let Second = "pub const WHO:&str = \"second\";\n";

	let Expanded = vec![
		("Same.rs".to_string(), First.to_string()),
		("Same.rs".to_string(), Second.to_string()),
	];

	let Flags = Write_Targets_Under(&Expanded, &Out_Dir, 8)
		.expect("duplicate target emit");

	assert_eq!(vec![true, true], Flags);

	Serial_Targets(&[Expanded[1].clone()], &Reference)
		.expect("reference emit of the last writer");

	assert_eq!(
		std::fs::read(Reference.join("Expanded").join("Same.rs"))
			.expect("reference target read"),
		std::fs::read(Out_Dir.join("Expanded").join("Same.rs"))
			.expect("duplicate target read"),
		"the last target in input order wins as it does sequentially"
	);
}

/// Target path resolution mirrors `Output::Write_Target`:
/// `OUT_DIR/Expanded/<File>` in expanded order; an empty target set is `Ok`
/// without `OUT_DIR`, and a missing `OUT_DIR` for a non-empty set keeps
/// `"OUT_DIR is not set"`.
#[test]
fn Target_Paths_Mirror_Write_Target_And_Empty_Set_Is_Ok() {
	let Temp = Temp::New("target-paths");

	let Out_Dir = Temp.Dir("out");

	let Expanded = vec![
		("First.rs".to_string(), "pub const FIRST:usize = 1;\n".to_string()),
		(
			"Settlement.rs".to_string(),
			"pub const SETTLEMENT:usize = 2;\n".to_string(),
		),
	];

	let Expected = vec![
		Out_Dir.join("Expanded").join("First.rs"),
		Out_Dir.join("Expanded").join("Settlement.rs"),
	];

	assert_eq!(
		Expected,
		Target_Paths_In(&Expanded, &Out_Dir),
		"targets resolve under Expanded in input order"
	);

	assert_eq!(
		Expected,
		Target_Paths_From(&Expanded, Out_Dir.to_str())
			.expect("explicit OUT_DIR resolves targets"),
		"the explicit OUT_DIR path matches the environment wrapper's join"
	);

	let Empty:Vec<(String, String)> = Vec::new();

	assert_eq!(
		Ok(Vec::new()),
		Target_Paths_From(&Empty, None),
		"an empty target set is Ok even without OUT_DIR"
	);

	assert_eq!(
		Err("OUT_DIR is not set".to_string()),
		Target_Paths_From(&Expanded, None),
		"a non-empty target set without OUT_DIR keeps the serial refusal"
	);

	assert_eq!(
		Ok(Vec::new()),
		Write_Targets_Under(&Empty, &Out_Dir, 8),
		"an empty target set writes nothing"
	);

	assert!(
		!Out_Dir.join("Expanded").exists(),
		"an empty target set creates no Expanded directory"
	);
}

/// Target job construction keeps expanded order and stamps the shared
/// provenance producer on every expanded target.
#[test]
fn Target_Jobs_Reflect_Expanded_Order_And_Producer() {
	let Temp = Temp::New("target-jobs");

	let Out_Dir = Temp.Dir("out");

	let Expanded = vec![
		("First.rs".to_string(), "pub const FIRST:usize = 1;\n".to_string()),
		(
			"Settlement.rs".to_string(),
			"pub const SETTLEMENT:usize = 2;\n".to_string(),
		),
	];

	let Paths = Target_Paths_In(&Expanded, &Out_Dir);

	let Jobs = Jobs_Of(&Paths, &Expanded);

	assert_eq!(2, Jobs.len());

	for (Index, (At, Text, Stamped)) in Jobs.iter().enumerate() {
		assert_eq!(
			Paths[Index].as_path(),
			*At,
			"job {Index} keeps expanded target order"
		);

		assert_eq!(
			Expanded[Index].1.as_str(),
			*Text,
			"job {Index} carries the expanded target text"
		);

		assert_eq!(
			super::Producer,
			*Stamped,
			"job {Index} carries the shared producer"
		);
	}
}

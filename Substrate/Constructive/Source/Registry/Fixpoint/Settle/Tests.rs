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
//!
//! ## Limits
//!
//! - Emits `.rs` templates into scratch directories under the system temp
//!   directory; does not run the full `Settle::Fn` fixed point (the build
//!   script gate owns that) and does not touch `OUT_DIR`.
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

// # Eliminate::Stage::Emit::Batch::Tests: order, error and worker-knob checks

use super::*;

/// A fresh scratch directory removed on drop.
struct Temp {
	Root:std::path::PathBuf,
}

impl Temp {
	/// Create an empty scratch directory for one test.
	fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir().join(format!(
			"eliminate-emit-batch-{}-{Name}",
			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch root");

		Self { Root }
	}

	/// Absolute path of one job output.
	fn Out(&self, Name:&str) -> std::path::PathBuf {
		self.Root.join("out").join(Name)
	}
}

impl Drop for Temp {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

/// Twenty-four passthrough `.json` jobs with deterministic text.
fn Jobs<'a, T:AsRef<str>>(
	Paths:&'a [std::path::PathBuf],

	Texts:&'a [T],
) -> Vec<(&'a std::path::Path, &'a str, &'a str)> {
	Paths
		.iter()
		.zip(Texts.iter())
		.map(|(At, Text)| (At.as_path(), Text.as_ref(), "Test"))
		.collect()
}

/// Sequential and parallel emits return the same flags and write identical
/// bytes, in input order, and a rerun reports every file unchanged.
#[test]
fn Parallel_Matches_Sequential_Order() {
	let Left = Temp::New("order-seq");

	let Right = Temp::New("order-par");

	let Names:Vec<String> =
		(0..24).map(|Index| format!("Job_{Index:02}.json")).collect();

	let Paths_Left:Vec<std::path::PathBuf> =
		Names.iter().map(|Name| Left.Out(Name)).collect();

	let Paths_Right:Vec<std::path::PathBuf> =
		Names.iter().map(|Name| Right.Out(Name)).collect();

	let Texts:Vec<String> = (0..24)
		.map(|Index| {
			format!(
				"{{\"index\":{Index},\"pad\":\"{}\"}}\n",
				"x".repeat(Index * 7)
			)
		})
		.collect();

	let Jobs_Left = Jobs(&Paths_Left, &Texts);

	let Jobs_Right = Jobs(&Paths_Right, &Texts);

	let Sequential = Fn_With(&Jobs_Left, 1).expect("sequential emit");

	let Parallel = Fn_With(&Jobs_Right, 8).expect("parallel emit");

	assert_eq!(Sequential, vec![true; 24]);

	assert_eq!(Sequential, Parallel);

	for (Name, Text) in Names.iter().zip(Texts.iter()) {
		assert_eq!(
			Text,
			&std::fs::read_to_string(Left.Out(Name)).expect("sequential read"),
			"{Name} sequential bytes"
		);

		assert_eq!(
			Text,
			&std::fs::read_to_string(Right.Out(Name)).expect("parallel read"),
			"{Name} parallel bytes"
		);
	}

	assert_eq!(
		vec![false; 24],
		Fn_With(&Jobs_Right, 8).expect("parallel rerun"),
		"a rerun reports every unchanged file"
	);
}

/// The first failing job in input order is the error a batch returns for every
/// worker count.
#[test]
fn First_Error_In_Input_Order() {
	let Names = ["A.json", "B.rs", "C.rs", "D.json"];

	let Texts = ["{\"a\":1}\n", "fn f( {\n", "fn g( {\n", "{\"d\":4}\n"];

	let Temp = Temp::New("error-order");

	let Paths:Vec<std::path::PathBuf> =
		Names.iter().map(|Name| Temp.Out(Name)).collect();

	let Jobs = Jobs(&Paths, &Texts);

	let Sequential = Fn_With(&Jobs, 1).expect_err("sequential error");

	let Parallel = Fn_With(&Jobs, 4).expect_err("parallel error");

	let Sequential_Text = Sequential.to_string();

	let Parallel_Text = Parallel.to_string();

	assert!(
		Sequential_Text.contains("B.rs"),
		"the first invalid job names B.rs: {Sequential_Text}"
	);

	assert_eq!(Sequential_Text, Parallel_Text);

	assert!(
		Temp.Out("A.json").is_file(),
		"the valid job before the error is written"
	);
}

/// Repeated output paths fall back to the sequential input order, so the last
/// job's text is the file's final content.
#[test]
fn Duplicate_Path_Falls_Back_Sequential() {
	let Temp = Temp::New("duplicate");

	let At = Temp.Out("Same.json");

	let First = "{\"writer\":\"first\"}\n";

	let Second = "{\"writer\":\"second\"}\n";

	let Jobs = [(At.as_path(), First, "Test"), (At.as_path(), Second, "Test")];

	let Flags = Fn_With(&Jobs, 8).expect("duplicate emit");

	assert_eq!(vec![true, true], Flags);

	assert_eq!(
		Second,
		&std::fs::read_to_string(&At).expect("read duplicate output"),
		"the second job wins as it does sequentially"
	);
}

/// The worker knob: unset, malformed and zero mean sequential; positive values
/// are clamped to the worker ceiling.
#[test]
fn Parse_Workers_Clamps_And_Defaults() {
	assert_eq!(1, Parse_Workers(None));

	assert_eq!(1, Parse_Workers(Some("")));

	assert_eq!(1, Parse_Workers(Some("0")));

	assert_eq!(1, Parse_Workers(Some("not-a-number")));

	assert_eq!(1, Parse_Workers(Some("-3")));

	assert_eq!(4, Parse_Workers(Some("4")));

	assert_eq!(4, Parse_Workers(Some(" 4 ")));

	assert_eq!(MAX_WORKERS, Parse_Workers(Some("999")));
}

/// Lexically aliased output paths (`sub/../Same.json` names the same file as
/// `Same.json`) fall back to the sequential input order, so the last job's
/// text is the file's final content.
#[test]
fn Lexically_Aliased_Paths_Fall_Back_Sequential() {
	let Temp = Temp::New("aliases");

	std::fs::create_dir_all(Temp.Root.join("out").join("sub"))
		.expect("alias dir");

	let First = Temp.Out("Same.json");

	let Alias = Temp.Root.join("out").join("sub").join("..").join("Same.json");

	let Jobs = [
		(First.as_path(), "{\"writer\":\"first\"}\n", "Test"),
		(Alias.as_path(), "{\"writer\":\"second\"}\n", "Test"),
	];

	let Flags = Fn_With(&Jobs, 8).expect("aliased emit");

	assert_eq!(vec![true, true], Flags);

	assert_eq!(
		"{\"writer\":\"second\"}\n",
		std::fs::read_to_string(&First).expect("read aliased output"),
		"the last job in input order wins through the lexical alias"
	);
}

/// An empty batch writes nothing and returns no flags; a single job runs and
/// reports its flag even when the worker count is larger than the batch.
#[test]
fn Empty_And_Single_Job_Batches_Report_In_Order() {
	let Temp = Temp::New("sizes");

	let Empty:[(&std::path::Path, &str, &str); 0] = [];

	assert_eq!(Vec::<bool>::new(), Fn_With(&Empty, 8).expect("empty batch"));

	let At = Temp.Out("Only.json");

	let Jobs = [(At.as_path(), "{\"only\":1}\n", "Test")];

	assert_eq!(vec![true], Fn_With(&Jobs, 32).expect("single job"));

	assert_eq!(
		"{\"only\":1}\n",
		std::fs::read_to_string(&At).expect("read single output")
	);
}

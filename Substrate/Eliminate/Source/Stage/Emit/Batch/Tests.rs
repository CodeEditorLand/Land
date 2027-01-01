// # Eliminate::Stage::Emit::Batch::Tests: order, error and worker-knob checks

use super::*;

/// A fresh scratch directory removed on drop.
struct Temp {

	Root:std::path::PathBuf,
}

impl Temp {

	/// Create an empty scratch directory for one test.
	fn New(Name:&str) -> Self {
		let Root = TestSupport::Scratch::Dir::Fn("eliminate-emit-batch", Name);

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
fn Match_Parallel_To_Sequential_Order() {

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

	assert_eq!(Sequential, vec![true; 24]);

	assert_eq!(Sequential, Fn_With(&Jobs_Right, 8).expect("parallel emit"));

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
fn Report_First_Error_In_Input_Order() {

	let Names = ["A.json", "B.rs", "C.rs", "D.json"];

	let Texts = ["{\"a\":1}\n", "fn f( {\n", "fn g( {\n", "{\"d\":4}\n"];

	let Temp = Temp::New("error-order");

	let Paths:Vec<std::path::PathBuf> =
		Names.iter().map(|Name| Temp.Out(Name)).collect();

	let Jobs = Jobs(&Paths, &Texts);

	let Sequential = Fn_With(&Jobs, 1).expect_err("sequential error");

	let Sequential_Text = Sequential.to_string();

	assert!(
		Sequential_Text.contains("B.rs"),

		"the first invalid job names B.rs: {Sequential_Text}"
	);

	assert_eq!(
		Sequential_Text,

		Fn_With(&Jobs, 4).expect_err("parallel error").to_string()
	);

	assert!(
		Temp.Out("A.json").is_file(),

		"the valid job before the error is written"
	);
}

/// Repeated output paths fall back to the sequential input order, so the last
/// job's text is the file's final content.
#[test]
fn Fall_Back_Sequential_On_Duplicate_Path() {

	let Temp = Temp::New("duplicate");

	let At = Temp.Out("Same.json");

	let Second = "{\"writer\":\"second\"}\n";

	assert_eq!(
		vec![true, true],

		Fn_With(
			&[
				(At.as_path(), "{\"writer\":\"first\"}\n", "Test"),

				(At.as_path(), Second, "Test")
			],

			8
		)
		.expect("duplicate emit")
	);

	assert_eq!(
		Second,

		&std::fs::read_to_string(&At).expect("read duplicate output"),

		"the second job wins as it does sequentially"
	);
}

/// The worker knob: unset, malformed and zero mean sequential; positive values
/// are clamped to the worker ceiling.
#[test]
fn Clamp_And_Default_Parse_Workers() {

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
fn Fall_Back_Sequential_On_Lexically_Aliased_Paths() {

	let Temp = Temp::New("aliases");

	std::fs::create_dir_all(Temp.Root.join("out").join("sub"))
		.expect("alias dir");

	let First = Temp.Out("Same.json");

	assert_eq!(
		vec![true, true],

		Fn_With(
			&[
				(First.as_path(), "{\"writer\":\"first\"}\n", "Test"),

				(
					Temp.Root
						.join("out")
						.join("sub")
						.join("..")
						.join("Same.json")
						.as_path(),

					"{\"writer\":\"second\"}\n",

					"Test"
				),
			],

			8
		)
		.expect("aliased emit")
	);

	assert_eq!(
		"{\"writer\":\"second\"}\n",

		std::fs::read_to_string(&First).expect("read aliased output"),

		"the last job in input order wins through the lexical alias"
	);
}

/// An empty batch writes nothing and returns no flags; a single job runs and
/// reports its flag even when the worker count is larger than the batch.
#[test]
fn Report_Empty_And_Single_Job_Batches_In_Order() {

	let Temp = Temp::New("sizes");

	let Empty:[(&std::path::Path, &str, &str); 0] = [];

	assert_eq!(Vec::<bool>::new(), Fn_With(&Empty, 8).expect("empty batch"));

	let At = Temp.Out("Only.json");

	assert_eq!(
		vec![true],

		Fn_With(&[(At.as_path(), "{\"only\":1}\n", "Test")], 32)
			.expect("single job")
	);

	assert_eq!(
		"{\"only\":1}\n",

		std::fs::read_to_string(&At).expect("read single output")
	);
}

/// Contract law rows: batch flag additivity, options row round-trip and closed
/// status family.
#[test]
fn Emit_Held_Law_Rows_For_Batch_Additivity_And_Options_Row() {

	let Options = crate::Contract::Options::New::Fn();

	let Row = Options.clone();

	assert!(Row.Validate().is_ok());

	let Temp = Temp::New("contract-laws");

	let Paths = [Temp.Out("a.json"), Temp.Out("b.json")];

	let Texts = ["{\"a\":1}", "{\"b\":2}"];

	let Jobs = Jobs(&Paths, &Texts);

	let Flags = Fn(&Jobs).expect("batch emits");

	let mut Rows = crate::Carrier::Contract_Law_Rows();

	Rows.push(crate::Carrier::Verify_Measurement_Additivity(Flags.len(), Jobs.len(), "batch returns one flag per job"));

		Rows.push(crate::Carrier::Verify_Round_Trip(Options.Body.MaxSize as u64, Row.Body.MaxSize as u64, "options row preserves max size"));

	assert!(crate::Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
}

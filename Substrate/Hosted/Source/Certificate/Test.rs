//! # Hosted::Certificate::Test: certificate unit tests (read reuse and section state roots)
//!
//! ## Contract
//!
//! - `Read_Reuses_Valid_Certificate_And_Preserves_Invalid_Errors`: valid
//!   certificate read reuse and invalid/missing error paths.
//! - `Track_Current_Section_Root_For_Unchanged_Changed_And_Removed_Rows`:
//!   section-root tracking for unchanged, changed and removed rows.
//!
//! ## Limits
//!
//! - Temporary OS directories only; removed on drop.

#[allow(unused_imports)]
use super::*;


struct Temp {
	Root: std::path::PathBuf,
}

impl Temp {
	fn Create(Label: &str) -> Self {
		static NEXT: std::sync::atomic::AtomicUsize =
			std::sync::atomic::AtomicUsize::new(0);

		let Root = std::env::temp_dir().join(format!(
			"hosted-certificate-{Label}-{}-{}",
			std::process::id(),
			NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("create temporary root");

		Temp { Root }
	}
}

impl Drop for Temp {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

#[test]
fn Read_Reuses_Valid_Certificate_And_Preserves_Invalid_Errors() {
	let Temp = Temp::Create("read");

	let Root = &Temp.Root;

	let Input_Key = crate::Derivation::Key::Of(&[b"read-test".as_slice()]);

	let Output_Key = crate::Derivation::Machine::Fold_Key(&Input_Key, &[]);

	let Cert = Certificate {
		Schema: Schema.to_string(),

		Machine: crate::Derivation::MachineVersion.to_string(),

		Domain: String::from("Maintain.Test"),

		Generator: String::from("Maintain Test"),

		Version: String::from("test/1"),

		Input: Input_Key,

		Key: Output_Key,

		Dependencies: Vec::new(),

		Stages: Vec::new(),

		Inputs: Vec::new(),

		Outputs: Vec::new(),

		Findings: Vec::new(),

		Invariants: Vec::new(),

		Regen: String::from("Maintain Test"),

		Policy: String::from("CheckedIn"),

		Metadata: Default::default(),
	};

	let Text = JSON(&Cert).expect("render certificate");

	std::fs::write(Root.join("Cert.json"), &Text)
		.expect("write certificate");

	assert_eq!(Read(Root, "Cert.json").expect("read certificate"), Cert);

	std::fs::write(Root.join("Bad.json"), "{ not json")
		.expect("write invalid certificate");

	let Invalid = Read(Root, "Bad.json").expect_err("invalid certificate");

	assert!(Invalid.contains("certificate"), "{Invalid}");

	let Missing =
		Read(Root, "Absent.json").expect_err("missing certificate");

	assert!(Missing.contains("Absent.json"), "{Missing}");
}

#[test]
fn Track_Current_Section_Root_For_Unchanged_Changed_And_Removed_Rows() {
	let Temp = Temp::Create("section-root");

	let Root = &Temp.Root;

	std::fs::write(Root.join("Input.txt"), "one\n").expect("write input");

	std::fs::create_dir_all(Root.join("Tree")).expect("create tree");

	std::fs::write(Root.join("Tree/Child.txt"), "child\n")
		.expect("write child");

	let Rows = vec![
		DigestRow::From_File(Root, "Input.txt").expect("file row"),
		DigestRow::From_Directory(Root, "Tree").expect("directory row"),
		DigestRow {
			Path: String::from("Custom"),

			Kind: String::from("File"),

			SHA256: String::from("aa"),

			Bytes: 1,

			Policy: String::new(),
		},
	];

	let Resolve = |Row: &DigestRow,

	               _: &Path|
	 -> Option<Result<(String, u64), String>> {
		match Row.Path.as_str() {
			"Custom" => Some(Ok((String::from("bb"), 2))),

			_ => None,
		}
	};

	let First = Current_Section_Root::Fn(Root, &Rows, &Resolve);

	assert_eq!(First, Current_Section_Root::Fn(Root, &Rows, &Resolve));

	// A changed file row changes the section root.
	std::fs::write(Root.join("Input.txt"), "two\n").expect("change input");

	assert_ne!(First, Current_Section_Root::Fn(Root, &Rows, &Resolve));

	std::fs::write(Root.join("Input.txt"), "one\n").expect("restore input");

	assert_eq!(First, Current_Section_Root::Fn(Root, &Rows, &Resolve));

	// A removed directory child changes the section root.
	std::fs::remove_file(Root.join("Tree/Child.txt"))
		.expect("remove child");

	assert_ne!(First, Current_Section_Root::Fn(Root, &Rows, &Resolve));

	// A resolver-owned row's current digest changes the section root.
	let Other_Resolve = |Row: &DigestRow,

	                     _: &Path|
	 -> Option<Result<(String, u64), String>> {
		match Row.Path.as_str() {
			"Custom" => Some(Ok((String::from("cc"), 2))),

			_ => None,
		}
	};

	assert_ne!(First, Current_Section_Root::Fn(Root, &Rows, &Other_Resolve));
}
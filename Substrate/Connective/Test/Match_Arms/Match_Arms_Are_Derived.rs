//! # Connective::Test::Match_Arms::Match_Arms_Are_Derived

use std::path::{Path, PathBuf};
use bbtree::unsync::BBTreeMap;

use crate::Support::Contract::Kind::Enum as Kind;
use crate::Support::Contract::Token::Struct as Token;
use crate::Support::Contract::Duplicate::Struct as Duplicate;
use crate::Support::Check::CheckSource::Fn as Check_Source;
use crate::Support::Check::CollectTables::Fn as Collect_Tables;
use crate::Support::Check::CollectRows::Fn as Collect_Rows;
use crate::Support::Check::CollectHandWrittenArms::Fn as Collect_Hand_Written_Arms;
use crate::Support::Check::AtArrow::Fn as At_Arrow;
use crate::Support::Check::FindTopLevel::Fn as Find_Top_Level;
use crate::Support::Check::SplitTopLevel::Fn as Split_Top_Level;
use crate::Support::Check::MatchingClose::Fn as Matching_Close;
use crate::Support::Scan::Tokenize::Fn as Tokenize;
use crate::Support::Scan::WalkRustFiles::Fn as Walk_Rust_Files;
use crate::Support::Scan::LandRoot::Fn as Land_Root;
use crate::Support::Contract::Allowlisted::Const as Allowlisted;

#[test]
fn Match_Arms_Are_Derived() {
	let Root = Land_Root();

	let mut Files = Vec::new();

	Walk_Rust_Files(&Root.join("Substrate"), &mut Files);

	Walk_Rust_Files(&Root.join("Element"), &mut Files);

	Files.sort();

	let mut Failures = Vec::new();

	let mut Allowed_Hits = Vec::new();

	for Path in &Files {
		let Ok(Source) = std::fs::read_to_string(Path) else {
			continue;
		};

		let Relative = Path
			.strip_prefix(&Root)
			.unwrap_or(Path)
			.to_string_lossy()
			.replace('\\', "/");

		for mut Duplicate in Check_Source(&Source) {
			Duplicate.File = Relative.clone();

			let Is_Allowed = Allowlisted.iter().any(|(File, Literal)| {
				*File == Relative && *Literal == Duplicate.Literal
			});

			if Is_Allowed {
				Allowed_Hits.push(Duplicate);
			} else {
				Failures.push(Duplicate);
			}
		}
	}

	for Duplicate in &Allowed_Hits {
		println!(
			"allowlisted duplicate: {} literal {:?} at line {} (declared row \
			 at line {})",
			Duplicate.File,
			Duplicate.Literal,
			Duplicate.Line,
			Duplicate.Row_Line
		);
	}

	if !Failures.is_empty() {
		let mut Message = String::from(
			"Match_Arms_Are_Derived: a hand-written match arm duplicates a \
			 declared row:\n",
		);

		for Duplicate in &Failures {
			Message.push_str(&format!(
				"  {}: literal {:?} at line {} duplicates declared row at \
				 line {}\n",
				Duplicate.File,
				Duplicate.Literal,
				Duplicate.Line,
				Duplicate.Row_Line
			));
		}

		panic!("{}", Message);
	}

	println!(
		"Match_Arms_Are_Derived: {} files scanned, {} duplicates, {} \
		 allowlisted",
		Files.len(),
		Failures.len(),
		Allowed_Hits.len()
	);
}

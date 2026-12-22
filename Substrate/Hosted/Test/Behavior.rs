//! # Hosted::Test::Behavior: regression gates for reviewed edge cases
//!
//! ## Contract
//!
//! - `Code::EnvKey::Fn` MUST try every prefix when an earlier prefix matches
//!   but its tail is invalid.
//! - `ExtHostRPC::Split` MUST refuse a method segment containing `/`.
//! - `Text::Splice` MUST refuse edits whose boundaries split a UTF-8 character.
//! - `Markdown::Format::Fn` MUST close an element whose only child is
//!   whitespace-only text.
//! - `Markdown::Row` and `Markdown::Rule` MUST not panic when fewer widths than
//!   cells/alignments are supplied.
//! - `File::Canonical::Fn` MUST drop a Windows `\\?\` verbatim disk prefix and
//!   MUST still fall back to the original path when canonicalisation fails.
//!
//! ## Limits
//!
//! - Focused regression cases only; broader module behavior is covered by the
//!   per-module test files.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Hosted::{Code, ExtHostRPC, Markdown, Text};

#[test]
fn Code_Env_Key_Tries_Later_Prefixes_After_Invalid_Tail() {

	assert!(Code::EnvKey::Fn("API_X", &["API", "API_"]));

	assert!(!Code::EnvKey::Fn("API_", &["API", "API_"]));

	assert!(Code::EnvKey::Fn("API_1", &["API", "API_"]));
}

#[test]
fn ExtHostRPC_Split_Refuses_Embedded_Slash_In_Method() {

	assert_eq!(
		ExtHostRPC::Split::Fn("ExtHostRPC/Main"),

		Some(("Main".to_string(), None))
	);

	assert_eq!(
		ExtHostRPC::Split::Fn("ExtHostRPC/Main/$foo"),

		Some(("Main".to_string(), Some("$foo".to_string())))
	);

	assert_eq!(ExtHostRPC::Split::Fn("ExtHostRPC/Main/$foo/extra"), None);

	assert_eq!(ExtHostRPC::Split::Fn("ExtHostRPC/Main/foo"), None);
}

#[test]
fn Text_Splice_Refuses_Multibyte_Boundary() {

	assert!(
		Text::Splice::Fn("é", &vec![(1usize, 1usize, "x".to_string())])
			.is_err()
	);

	assert_eq!(Text::Splice::Fn("é", &[(0, 2, "e".to_string())]).unwrap(), "e");

	assert_eq!(
		Text::Splice::Fn("aé b", &[(0, 1, "A".to_string())]).unwrap(),

		"Aé b"
	);
}

#[test]
fn Markdown_Format_Closes_Whitespace_Only_Child() {

	assert_eq!(
		Markdown::Format::Fn("<table><tr><td> </td></tr></table>"),

		concat!(
			"<table>\n",

			"\t<tr>\n",

			"\t\t<td>\n",

			"\t\t</td>\n",

			"\t</tr>\n",

			"</table>"
		)
	);
}

#[test]
fn Markdown_Row_And_Rule_Tolerate_Short_Widths() {

	assert_eq!(
		Markdown::Row::Fn(&["a".to_string(), "b".to_string()], &[5]),

		"| a     | b |"
	);

	assert_eq!(
		Markdown::Rule::Fn(
			&[Markdown::Align::Plain, Markdown::Align::Center],

			&[5]
		),

		"| ----- | :-: |"
	);
}

#[test]
fn File_Canonical_Drops_Windows_Verbatim_Prefix() {

	let Root = std::env::temp_dir()
		.join(format!("HostedCanonical-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("scratch root");

	let At = Hosted::File::Canonical::Fn(&Root);

	#[cfg(windows)]
	{
		assert!(
			!At.to_string_lossy().starts_with("\\\\?\\"),

			"canonical path kept a verbatim prefix: {At:?}"
		);
	}

	#[cfg(not(windows))]
	{
		assert_eq!(At, std::fs::canonicalize(&Root).expect("canonical"));
	}

	let Missing = Root.join("missing");

	assert_eq!(Hosted::File::Canonical::Fn(&Missing), Missing);

	let _ = std::fs::remove_dir_all(&Root);
}

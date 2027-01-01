//! # Hosted::Environment::Toolchain::Version: parse and render one tool version
//!
//! ## Contract
//!
//! - `Version`: `Major`, `Minor`, `Patch` and an optional prerelease word.
//! - `Parse(Text)`: find the first digit run, read `major[.minor[.patch]]` and
//!   an optional `-prerelease`; returns `None` when no digit starts a version.
//! - `Text`: render `major.minor.patch[-prerelease]`.
//!
//! ## Limits
//!
//! - Build metadata (`+...`) is ignored; non-numeric channels (`nightly`) live
//!   in the prerelease word or are matched by `Requirement::Channel`.

/// One parsed tool version.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
	/// Major component.
	pub Major: u32,

	/// Minor component, zero when absent.
	pub Minor: u32,

	/// Patch component, zero when absent.
	pub Patch: u32,

	/// Prerelease word after `-`, empty when absent.
	pub Pre: String,
}

impl Version {
	/// Parse the first version-like token of one probe line.
	pub fn Parse(Text: &str) -> Option<Version> {
		let Start = Text.find(|Each: char| Each.is_ascii_digit())?;

		let Rest = &Text[Start..];

		let End = Rest
			.find(|Each: char| !Each.is_ascii_digit() && Each != '.')
			.unwrap_or(Rest.len());

		let (Core, Tail) = Rest.split_at(End);

		let mut Parts = Core.split('.');

		let Major = Parts.next()?.parse::<u32>().ok()?;

		let Minor = match Parts.next() {
			Some(Value) if !Value.is_empty() => Value.parse::<u32>().ok()?,

			_ => 0,
		};

		let Patch = match Parts.next() {
			Some(Value) if !Value.is_empty() => Value.parse::<u32>().ok()?,

			_ => 0,
		};

		let Pre = match Tail.strip_prefix('-') {
			Some(Rest) => {
				Rest.split(|Each: char| {
					Each.is_whitespace() || Each == '(' || Each == '+'
				})
				.next()
				.unwrap_or("")
				.to_string()
			},

			None => String::new(),
		};

		Some(Version { Major, Minor, Patch, Pre })
	}

	/// Render the canonical `major.minor.patch[-prerelease]` text.
	pub fn Text(&self) -> String {
		match self.Pre.is_empty() {
			true => format!("{}.{}.{}", self.Major, self.Minor, self.Patch),

			false => {
				format!(
					"{}.{}.{}-{}",
					self.Major, self.Minor, self.Patch, self.Pre
				)
			},
		}
	}
}

impl fmt::Display for Version {
	fn fmt(&self, Formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(&self.Text())
	}
}

use std::fmt;

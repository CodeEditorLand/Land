//! # LibraryStore::Build::Freeze::Platform::Values: evaluate platform.ts flags
//!
//! ## Contract
//!
//! - `Fn(Source, Target, Variant) -> Result<Vec<Flag>, String>`: evaluate every
//!   boolean export of the pinned `platform.ts` for the target. With no source
//!   text the eleven host flags are returned so scratch stores keep working.
//! - The six core flags (`Core`) MUST be exported by a present source;
//!   otherwise the derivation refuses, naming the missing flag.
//! - `MUST NOT` freeze a flag whose value the target cannot decide: an unknown
//!   expression or an unresolved identifier is skipped, never guessed.
//!
//! ## Limits
//!
//! - The expression evaluator understands boolean literals, known `_is*`
//!   identifiers, `!`, `&&`, `||` and parentheses. Anything else falls back to
//!   the name-based table for the flags VS Code defines today and is skipped
//!   otherwise.
//! - Browser user-agent probes (`isChrome`, `isFirefox`, `isSafari`, `isEdge`,
//!   `isAndroid`, `hasElectronUserAgent`) are frozen `false` only for a native
//!   target, where `platform.ts` leaves `userAgent` undefined.

use serde::{Deserialize, Serialize};

use super::Target::Target;

/// The flags a present `platform.ts` must export for the fold to be sound.
pub const Core: &[&str] =
	&["isWindows", "isMacintosh", "isLinux", "isNative", "isElectron", "isWeb"];

/// The flags emitted when the pinned source is absent (scratch stores).
pub const Fallback: &[&str] = &[
	"isWindows",
	"isMacintosh",
	"isLinux",
	"isLinuxSnap",
	"isChromeOS",
	"isNative",
	"isElectron",
	"isWeb",
	"isIOS",
	"isMobile",
	"isCI",
];

/// One frozen platform flag.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flag {
	/// The `platform.ts` export name.
	pub Key: String,

	/// The frozen boolean value.
	pub Value: bool,

	/// The target label (`host/windows`, `web/linux`, ...).
	pub Derivation: String,
}

/// Evaluate the boolean exports for one target.
///
/// # Errors
///
/// Returns a message naming the missing export when a present source no
/// longer exports a core flag.
pub fn Fn(
	Source: Option<&str>,

	Target: &Target,

	_Variant: &str,
) -> Result<Vec<Flag>, String> {
	let Label = Target.Label();

	match Source {
		Some(Text) => {
			let Exports = super::Source::Exports(Text);

			for Required in Core {
				if !Exports.iter().any(|Each| Each.Name == *Required) {
					return Err(format!(
						"platform.ts no longer exports `{Required}`; update \
						 Store::Build::Freeze::Platform::Values"
					));
				}
			}

			let mut Out: Vec<Flag> = Vec::new();

			for Export in Exports {
				if let Some(Value) =
					Decide(&Export.Name, &Export.Expression, Target)
				{
					Out.push(Flag {
						Key: Export.Name,

						Value,

						Derivation: Label.clone(),
					});
				}
			}

			Ok(Out)
		},

		None => {
			Ok(Fallback
				.iter()
				.filter_map(|Name| {
					Decide(Name, Name, Target).map(|Value| {
						Flag {
							Key: (*Name).to_string(),

							Value,

							Derivation: Label.clone(),
						}
					})
				})
				.collect())
		},
	}
}

fn Decide(Name: &str, Expression: &str, Target: &Target) -> Option<bool> {
	if Name == "isWebWorker" && Expression.contains("importScripts") {
		return Some(Target.Worker);
	}

	if let Some(Value) = Evaluate(Expression, Target) {
		return Some(Value);
	}

	By_Name(Name, Target)
}

fn By_Name(Name: &str, Target: &Target) -> Option<bool> {
	match Name {
		"isWindows" => Some(Target.OS == "windows"),

		"isMacintosh" => Some(Target.OS == "macos"),

		"isLinux" => Some(Target.OS == "linux"),

		"isLinuxSnap" => Some(Target.LinuxSnap),

		"isChromeOS" => Some(Target.ChromeOS),

		"isNative" => Some(Target.Native),

		"isElectron" => Some(Target.Electron),

		"isWeb" => Some(Target.Web),

		"isWebWorker" => Some(Target.Worker),

		"isIOS" => Some(Target.IOS),

		"isMobile" => Some(Target.Mobile),

		"isCI" => Some(Target.CI),

		"isChrome"
		| "isFirefox"
		| "isSafari"
		| "isEdge"
		| "isAndroid"
		| "hasElectronUserAgent" => {
			match Target.Native {
				true => Some(false),

				false => None,
			}
		},

		_ => None,
	}
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Token {
	Ident(String),

	And,

	Or,

	Not,

	Left,

	Right,
}

fn Tokenize(Text: &str) -> Option<Vec<Token>> {
	let Bytes = Text.as_bytes();

	let mut Index = 0usize;

	let mut Out: Vec<Token> = Vec::new();

	while Index < Bytes.len() {
		let Byte = Bytes[Index];

		if Byte.is_ascii_whitespace() {
			Index += 1;

			continue;
		}

		if Byte == b'&' {
			if Bytes.get(Index + 1) == Some(&b'&') {
				Out.push(Token::And);

				Index += 2;

				continue;
			}

			return None;
		}

		if Byte == b'|' {
			if Bytes.get(Index + 1) == Some(&b'|') {
				Out.push(Token::Or);

				Index += 2;

				continue;
			}

			return None;
		}

		if Byte == b'!' {
			Out.push(Token::Not);

			Index += 1;

			continue;
		}

		if Byte == b'(' {
			Out.push(Token::Left);

			Index += 1;

			continue;
		}

		if Byte == b')' {
			Out.push(Token::Right);

			Index += 1;

			continue;
		}

		if Byte.is_ascii_alphabetic() || Byte == b'_' || Byte == b'$' {
			let Start = Index;

			while Index < Bytes.len() {
				let Each = Bytes[Index];

				if Each.is_ascii_alphanumeric() || Each == b'_' || Each == b'$'
				{
					Index += 1;
				} else {
					break;
				}
			}

			Out.push(Token::Ident(Text[Start..Index].to_string()));

			continue;
		}

		return None;
	}

	Some(Out)
}

struct Parser<'a> {
	Tokens: &'a [Token],

	At: usize,

	Axes: &'a Target,
}

impl Parser<'_> {
	fn Or(&mut self) -> Option<bool> {
		let mut Left = self.And()?;

		while self.Tokens.get(self.At) == Some(&Token::Or) {
			self.At += 1;

			let Right = self.And()?;

			Left = Left || Right;
		}

		Some(Left)
	}

	fn And(&mut self) -> Option<bool> {
		let mut Left = self.Not()?;

		while self.Tokens.get(self.At) == Some(&Token::And) {
			self.At += 1;

			let Right = self.Not()?;

			Left = Left && Right;
		}

		Some(Left)
	}

	fn Not(&mut self) -> Option<bool> {
		if self.Tokens.get(self.At) == Some(&Token::Not) {
			self.At += 1;

			return self.Not().map(|Each| !Each);
		}

		self.Atom()
	}

	fn Atom(&mut self) -> Option<bool> {
		match self.Tokens.get(self.At)?.clone() {
			Token::Ident(Name) => {
				self.At += 1;

				self.Value(&Name)
			},

			Token::Left => {
				self.At += 1;

				let Value = self.Or()?;

				if self.Tokens.get(self.At) == Some(&Token::Right) {
					self.At += 1;

					Some(Value)
				} else {
					None
				}
			},

			_ => None,
		}
	}

	fn Value(&self, Name: &str) -> Option<bool> {
		match Name {
			"_isWindows" | "isWindows" => Some(self.Axes.OS == "windows"),

			"_isMacintosh" | "isMacintosh" => Some(self.Axes.OS == "macos"),

			"_isLinux" | "isLinux" => Some(self.Axes.OS == "linux"),

			"_isLinuxSnap" | "isLinuxSnap" => Some(self.Axes.LinuxSnap),

			"_isChromeOS" | "isChromeOS" => Some(self.Axes.ChromeOS),

			"_isNative" | "isNative" => Some(self.Axes.Native),

			"_isElectron" | "isElectron" => Some(self.Axes.Electron),

			"_isWeb" | "isWeb" => Some(self.Axes.Web),

			"_isIOS" | "isIOS" => Some(self.Axes.IOS),

			"_isMobile" | "isMobile" => Some(self.Axes.Mobile),

			"_isCI" | "isCI" => Some(self.Axes.CI),

			"isWebWorker" => Some(self.Axes.Worker),

			"true" => Some(true),

			"false" => Some(false),

			_ => None,
		}
	}
}

fn Evaluate(Expression: &str, Target: &Target) -> Option<bool> {
	let Tokens = Tokenize(Expression)?;

	if Tokens.is_empty() {
		return None;
	}

	let mut Parser = Parser { Tokens: &Tokens, At: 0, Axes: Target };

	let Value = Parser.Or()?;

	match Parser.At == Tokens.len() {
		true => Some(Value),

		false => None,
	}
}

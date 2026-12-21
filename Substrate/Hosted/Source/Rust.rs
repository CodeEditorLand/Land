//! # Hosted::Rust: structured Rust emitter nodes
//!
//! ## Contract
//!
//! - `Quote(<Value>) -> String`: one Rust string literal, escaped.
//! - `Field(<Name>, <Type>) -> String`: `pub <Name>:<Type>,`.
//! - `Struct(<Name>, <Fields>) -> String`: `pub struct <Name> { ... }` with the
//!   fields indented one tab.
//! - `Value(<Type>, <Fields>) -> String`: `Type { Name:Value, ... }` on one
//!   line (a struct literal or a pattern row).
//! - `Const_Table(<Name>, <Type>, <Rows>) -> String`: `pub const <Name>:
//!   &[<Type>] = &[ ... ];` with the rows indented one tab.
//! - `Block(<Statements>) -> String`: a brace block with the statements
//!   indented one tab; `{}` when empty.
//! - `Fn(<Signature>, <Body>) -> String`: `<Signature> <Body>`.
//! - `Doc(<Text>) -> String`: `/// <Text>`.
//! - `Blank() -> String`: the empty line.
//!
//! ## Limits
//!
//! - Pure string builders: no parsing or validation of the Rust they receive;
//!   indentation is tabs only.
//! - Callers MUST compose nodes and never embed whole Rust blocks in string
//!   literals.
//!
//! Because: every Element that emits generated Rust (a row struct, a const
//! table, a small accessor) composes the same nodes, so the generated shape
//! and indentation stay identical across Elements.

/// Indents every non-empty line by `Levels` tabs.
fn Indent(Text:&str, Levels:usize) -> String {
	let Prefix = "\t".repeat(Levels);

	Text.lines()
		.map(|Line| {
			if Line.is_empty() {
				String::new()
			} else {
				format!("{Prefix}{Line}")
			}
		})
		.collect::<Vec<_>>()
		.join("\n")
}

/// Renders one Rust string literal, escaped.
pub fn Quote(Value:&str) -> String {
	format!("\"{}\"", crate::Escape::Rust(Value))
}

/// Renders one public struct field.
pub fn Field(Name:&str, Type:&str) -> String { format!("pub {Name}:{Type},") }

/// Renders a public struct declaration with its fields indented one tab.
pub fn Struct(Name:&str, Fields:&[String]) -> String {
	let Body = Indent(&Fields.join("\n"), 1);

	format!("pub struct {Name} {{\n{Body}\n}}")
}

/// Renders one struct literal or pattern row on a single line.
pub fn Value(Type:&str, Fields:&[(&str, String)]) -> String {
	let Members:Vec<String> =
		Fields.iter().map(|(Name, Value)| format!("{Name}:{Value}")).collect();

	format!("{Type} {{ {} }}", Members.join(", "))
}

/// Renders a public const slice of rows, indented one tab, each row
/// comma-terminated.
pub fn Const_Table(Name:&str, Type:&str, Rows:&[String]) -> String {
	let Entries:Vec<String> = Rows
		.iter()
		.map(|Row| {
			match Row.trim_end().ends_with(',') {
				true => Row.clone(),

				false => format!("{Row},"),
			}
		})
		.collect();

	let Body = Indent(&Entries.join("\n"), 1);

	format!("pub const {Name}:&[{Type}] = &[\n{Body}\n];")
}

/// Renders a brace block with its statements indented one tab.
pub fn Block(Statements:&[String]) -> String {
	match Statements.is_empty() {
		true => String::from("{}"),

		false => format!("{{\n{}\n}}", Indent(&Statements.join("\n"), 1)),
	}
}

/// Renders one function or method with its body.
pub fn Fn(Signature:&str, Body:&str) -> String { format!("{Signature} {Body}") }

/// Renders one doc-comment line.
pub fn Doc(Text:&str) -> String { format!("/// {Text}") }

/// Renders the empty line.
pub fn Blank() -> String { String::new() }

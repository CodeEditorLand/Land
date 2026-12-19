//! # Hosted::TS: structured TypeScript emitter nodes
//!
//! ## Contract
//!
//! - `TypeAlias(<Name>, <Value>) -> String`: `type <Name> = <Value>;`.
//! - `Field(<Name>, <Type>, <Readonly>) -> String`: one interface field,
//!   prefixed with `readonly ` when set.
//! - `Method(<Signature>, <Body>) -> String`: `<Signature> <Body>` when a body
//!   is given, otherwise `<Signature>;`.
//! - `Interface(<Name>, <Members>) -> String`: interface with members indented
//!   one tab.
//! - `Declare(<Keyword>, <Body>) -> String`: `declare <Keyword> <Body>;`.
//! - `Const(<Name>, <Type>, <Value>) -> String`: `const <Name>[: <Type>] =
//!   <Value>;`.
//! - `Object(<Members>) -> String`: object literal with members indented and
//!   comma-terminated.
//! - `Call(<Target>, <Name>, <Args>, <Return>) -> String`:
//!   `<Target>.<Name>(<Args>);`, optionally prefixed with `return `.
//! - `Return(<Value>) -> String`: `return <Value>;`.
//! - `Block(<Statements>) -> String`: brace block with statements indented one
//!   tab; `{}` when empty.
//!
//! ## Limits
//!
//! - Pure string builders: no parsing or validation of the TypeScript they
//!   receive; indentation is tabs only.
//! - Callers MUST compose nodes and never embed whole TypeScript blocks in
//!   string literals.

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

/// Renders `type <Name> = <Value>;`.
pub fn TypeAlias(Name:&str, Value:&str) -> String {
	format!("type {Name} = {Value};")
}

/// Renders one interface field, prefixed with `readonly ` when set.
pub fn Field(Name:&str, Type:&str, Readonly:bool) -> String {
	let Prefix = if Readonly { "readonly " } else { "" };

	format!("{Prefix}{Name}: {Type};")
}

/// Renders a method signature; with a rendered `Body` block it becomes a
/// method implementation, otherwise the signature ends with `;`.
pub fn Method(Signature:&str, Body:Option<&str>) -> String {
	match Body {
		Some(Body) => format!("{Signature} {Body}"),

		None => format!("{Signature};"),
	}
}

/// Renders an interface declaration with its members indented.
pub fn Interface(Name:&str, Members:&[String]) -> String {
	let Body = Indent(&Members.join("\n"), 1);

	format!("interface {Name} {{\n{Body}\n}}")
}

/// Renders `declare <Keyword> <Body>;`.
pub fn Declare(Keyword:&str, Body:&str) -> String {
	format!("declare {Keyword} {Body};")
}

/// Renders `const <Name>[: <Type>] = <Value>;`.
pub fn Const(Name:&str, Type:Option<&str>, Value:&str) -> String {
	let Annotation = Type.map(|Type| format!(": {Type}")).unwrap_or_default();

	format!("const {Name}{Annotation} = {Value};")
}

/// Renders an object literal whose members are indented and comma-terminated.
pub fn Object(Members:&[String]) -> String {
	let Entries:Vec<String> = Members
		.iter()
		.map(|Member| {
			let Indented = Indent(Member, 1);

			let mut Lines:Vec<String> =
				Indented.lines().map(|Each| Each.to_string()).collect();

			if let Some(Last) = Lines.last_mut() {
				Last.push(',');
			}

			Lines.join("\n")
		})
		.collect();

	format!("{{\n{}\n}}", Entries.join("\n"))
}

/// Renders a call statement `<Target>.<Name>(<Args>);`, optionally prefixed
/// with `return `.
pub fn Call(Target:&str, Name:&str, Args:&str, Return:bool) -> String {
	let Prefix = if Return { "return " } else { "" };

	format!("{Prefix}{Target}.{Name}({Args});")
}

/// Renders `return <Value>;`.
pub fn Return(Value:&str) -> String { format!("return {Value};") }

/// Renders a brace block with its statements indented.
pub fn Block(Statements:&[String]) -> String {
	if Statements.is_empty() {
		return "{}".to_string();
	}

	format!("{{\n{}\n}}", Indent(&Statements.join("\n"), 1))
}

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
//! - `InlineObject(<Members>) -> String`: one-line object literal.
//! - `InlineArray(<Items>) -> String`: one-line array literal.
//! - `Call(<Target>, <Name>, <Args>, <Return>) -> String`:
//!   `<Target>.<Name>(<Args>);`, optionally prefixed with `return `.
//! - `Call_Function(<Name>, <Args>, <Return>) -> String`: `<Name>(<Args>);`,
//!   optionally prefixed with `return `.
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

	let Space = if Value.starts_with('\n') { "" } else { " " };

	format!("const {Name}{Annotation} ={Space}{Value};")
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

/// Renders a bare function call `<Name>(<Args>);`, optionally prefixed with
/// `return `.
pub fn Call_Function(Name:&str, Args:&str, Return:bool) -> String {

	let Prefix = if Return { "return " } else { "" };

	format!("{Prefix}{Name}({Args});")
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

/// Renders one `//` comment line; an empty text renders bare `//`.
pub fn Comment(Text:&str) -> String {

	if Text.is_empty() { "//".to_string() } else { format!("// {Text}") }
}

/// Renders one `//!` module comment line.
pub fn ModuleComment(Text:&str) -> String {

	if Text.is_empty() { "//!".to_string() } else { format!("//! {Text}") }
}

/// Renders one single-line `/** ... */` doc comment.
pub fn Doc(Text:&str) -> String { format!("/** {Text} */") }

/// Renders a multi-line `/** ... */` doc comment from its lines.
pub fn DocBlock(Lines:&[String]) -> String {

	match Lines.split_first() {
		Some((First, Rest)) => {
			let mut Out = format!("/** {First}");

			for Line in Rest {
				Out.push_str(&format!("\n * {Line}"));
			}

			Out.push_str(" */");

			Out
		},

		None => "/** */".to_string(),
	}
}

/// Renders a union type from its already-rendered members.
pub fn Union(Values:&[String]) -> String { Values.join(" | ") }

/// Renders a string as a JSON/TypeScript string literal.
pub fn Quote(Value:&str) -> String {

	serde_json::to_string(Value).unwrap_or_else(|_| "\"\"".to_string())
}

/// Renders `export <Declaration>`.
pub fn Export(Declaration:&str) -> String { format!("export {Declaration}") }

/// Renders `export default <Value>;`.
pub fn ExportDefault(Value:&str) -> String {

	format!("export default {Value};")
}

/// Renders one object property `Name: Value`.
pub fn Property(Name:&str, Value:&str) -> String { format!("{Name}: {Value}") }

/// Renders an inline object literal `{ A: 1, B: 2 }`.
pub fn InlineObject(Members:&[String]) -> String {

	if Members.is_empty() {
		"{}".to_string()
	} else {
		format!("{{ {} }}", Members.join(", "))
	}
}

/// Renders an inline array literal `[1, 2]`.
pub fn InlineArray(Items:&[String]) -> String {

	format!("[{}]", Items.join(", "))
}

/// Renders an object literal whose members are indented, comma-terminated
/// and separated by blank lines.
pub fn Object_Spaced(Members:&[String]) -> String {

	if Members.is_empty() {
		return "{\n}".to_string();
	}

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

	format!("{{\n{}\n\n}}", Entries.join("\n\n"))
}

/// Renders a multi-line array literal whose entries are comma-terminated.
pub fn Array(Items:&[String]) -> String {

	if Items.is_empty() {
		return "[]".to_string();
	}

	let Entries:Vec<String> = Items
		.iter()
		.map(|Item| {
			let Indented = Indent(Item, 1);

			let mut Lines:Vec<String> =
				Indented.lines().map(|Each| Each.to_string()).collect();

			if let Some(Last) = Lines.last_mut() {
				Last.push(',');
			}

			Lines.join("\n")
		})
		.collect();

	format!("[\n{}\n]", Entries.join("\n"))
}

/// Renders a multi-line array literal with blank lines between entries.
pub fn Array_Spaced(Items:&[String]) -> String {

	if Items.is_empty() {
		return "[]".to_string();
	}

	let Entries:Vec<String> = Items
		.iter()
		.map(|Item| {
			let Indented = Indent(Item, 1);

			let mut Lines:Vec<String> =
				Indented.lines().map(|Each| Each.to_string()).collect();

			if let Some(Last) = Lines.last_mut() {
				Last.push(',');
			}

			Lines.join("\n")
		})
		.collect();

	format!("[\n{}\n\n]", Entries.join("\n\n"))
}

/// Renders a multi-line object type literal.
pub fn TypeLiteral(Members:&[String]) -> String {

	if Members.is_empty() {
		return "{}".to_string();
	}

	format!("{{\n{}\n}}", Indent(&Members.join("\n"), 1))
}

/// Renders an inline object type literal.
pub fn InlineTypeLiteral(Members:&[String]) -> String {

	if Members.is_empty() {
		"{}".to_string()
	} else {
		format!("{{ {} }}", Members.join(" "))
	}
}

/// Renders `if (<Condition>) <Then>`, optionally followed by `else <Else>`.
pub fn If(Condition:&str, Then:&str, Else:Option<&str>) -> String {

	let mut Out = format!("if ({Condition}) {Then}");

	if let Some(Else) = Else {
		Out.push_str(&format!(" else {Else}"));
	}

	Out
}

/// Renders `for (const <Left> of <Iterable>) <Body>`.
pub fn ForOf(Left:&str, Iterable:&str, Body:&str) -> String {

	format!("for (const {Left} of {Iterable}) {Body}")
}

/// Renders `<Target> = <Value>;`.
pub fn Assign(Target:&str, Value:&str) -> String {

	format!("{Target} = {Value};")
}

/// Renders `try <Body> catch <Catch>`.
pub fn Try(Body:&str, Catch:&str) -> String {

	format!("try {Body} catch {Catch}")
}

/// Renders `<Target>.<Name>(<Args>)` without a trailing semicolon.
pub fn Invoke(Target:&str, Name:&str, Args:&str) -> String {

	format!("{Target}.{Name}({Args})")
}

/// Renders an empty line.
pub fn Blank() -> String { String::new() }

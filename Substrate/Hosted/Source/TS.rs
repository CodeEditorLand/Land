//! # Hosted::TS: structured TypeScript emitter nodes
//!
//! ## Contract
//!
//! - `TypeAlias(<Name>, <Value>) -> String`: `type <Name> = <Value>;`.
//! - `TypeAlias_Lines(<Name>, <Values>) -> String`: `type <Name> =` followed
//!   by one `\t| <Value>` line per member and a trailing `;`.
//! - `Union_Lines(<Values>) -> String`: the multi-line union expression with
//!   one `\t| <Value>` line per member; empty yields `never`.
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
//! - `Document(<Blocks>) -> String`: trims blocks, drops empty ones, joins them
//!   with blank lines and ends with one newline; empty input yields `""`.
//! - `Lines(<Items>) -> String`: joins non-empty lines with one newline and
//!   ends with one newline.
//! - `Param(<Name>, <Type>) -> String`: `Name: Type`.
//! - `Param_Default(<Name>, <Type>, <Default>) -> String`: `Name: Type =
//!   Default`.
//! - `Signature(<Name>, <Params>, <Return>) -> String`: `<Name>(<Params>)` with
//!   an optional `: <Return>` suffix.
//! - `Function(<Name>, <Params>, <Return>, <Body>) -> String`: a function
//!   declaration with inline parameters.
//! - `Function_Lines(<Name>, <Params>, <Return>, <Body>) -> String`: a function
//!   declaration with one parameter per line and a trailing comma.
//! - `Arrow(<TypeParams>, <Params>, <Return>, <Body>) -> String`: an arrow
//!   function expression.
//! - `Generic(<Name>, <Args>) -> String`: `Name<arg, arg>`.
//! - `Member(<Target>, <Name>) -> String`: `Target.Name`.
//! - `Index(<Target>, <Key>) -> String`: `Target[Key]`.
//! - `Binary(<Left>, <Operator>, <Right>) -> String`: `Left Operator Right`.
//! - `Unary(<Operator>, <Value>) -> String`: `Operator Value` (or
//!   `OperatorValue` for punctuation operators).
//! - `Paren(<Value>) -> String`: `(Value)`.
//! - `Ternary(<Condition>, <Then>, <Else>) -> String`: `Condition ? Then :
//!   Else`.
//! - `Template(<Literals>, <Exprs>) -> String`: a backtick template literal
//!   with `${<Expr>}` interpolations between the literal fragments.
//! - `Invoke_Function(<Name>, <Args>) -> String`: `Name(Args)` without a
//!   semicolon.
//! - `New(<Name>, <Args>) -> String`: `new Name(Args)`.
//! - `Args(<Items>) -> String`: joins arguments with `, `.
//! - `Invoke_Lines(<Target>, <Name>, <Args>) -> String`: `Target.Name(...)`
//!   with one argument per line.
//! - `Call_Function_Lines(<Name>, <Args>) -> String`: `Name(...)` with one
//!   argument per line.
//! - `As(<Value>, <Type>) -> String`: `Value as Type`.
//! - `Const_Satisfies(<Value>, <Type>) -> String`: `Value as const satisfies
//!   Type`.
//! - `Bool(<Value>) -> String`: `true` or `false`.
//! - `Number(<Value>) -> String`: an unsigned decimal literal.
//! - `Null() -> String` and `Undefined() -> String`: the `null` and `undefined`
//!   literals.
//! - `Export_From(<Source>) -> String`: `export * from "<Source>";`.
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

/// Renders a multi-line union expression with one `| <Value>` line per member.
pub fn Union_Lines(Values:&[String]) -> String {
	if Values.is_empty() {
		return "never".to_string();
	}

	let Body:Vec<String> =
		Values.iter().map(|Value| format!("	| {Value}")).collect();

	format!("\n{}", Body.join("\n"))
}

/// Renders a multi-line union alias with one `| <Value>` line per member.
pub fn TypeAlias_Lines(Name:&str, Values:&[String]) -> String {
	format!("type {Name} = {};", Union_Lines(Values))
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

/// Joins top-level blocks with blank lines and ends the document with one
/// newline.
pub fn Document(Blocks:&[String]) -> String {
	let Blocks:Vec<&str> = Blocks
		.iter()
		.map(|Block| Block.trim())
		.filter(|Block| !Block.is_empty())
		.collect();

	if Blocks.is_empty() {
		return String::new();
	}

	format!("{}\n", Blocks.join("\n\n"))
}

/// Joins non-empty lines with one newline and ends with one newline.
pub fn Lines(Items:&[String]) -> String {
	let Items:Vec<&str> = Items
		.iter()
		.map(String::as_str)
		.filter(|Item| !Item.trim().is_empty())
		.collect();

	if Items.is_empty() {
		return String::new();
	}

	format!("{}\n", Items.join("\n"))
}

/// Renders one parameter declaration `Name: Type`.
pub fn Param(Name:&str, Type:&str) -> String { format!("{Name}: {Type}") }

/// Renders one parameter declaration with a default value.
pub fn Param_Default(Name:&str, Type:&str, Default:&str) -> String {
	format!("{Name}: {Type} = {Default}")
}

/// Renders one call or method signature with an optional return type.
pub fn Signature(Name:&str, Params:&[String], Return:Option<&str>) -> String {
	let Return = Return.map(|Type| format!(": {Type}")).unwrap_or_default();

	format!("{Name}({}){Return}", Params.join(", "))
}

/// Renders one function declaration with inline parameters.
pub fn Function(
	Name:&str,

	Params:&[String],

	Return:Option<&str>,

	Body:&str,
) -> String {
	let Return = Return.map(|Type| format!(": {Type}")).unwrap_or_default();

	format!("function {Name}({}){Return} {Body}", Params.join(", "))
}

/// Renders one function declaration with one parameter per line and a trailing
/// comma.
pub fn Function_Lines(
	Name:&str,

	Params:&[String],

	Return:Option<&str>,

	Body:&str,
) -> String {
	let Params = match Params.is_empty() {
		true => String::from("()"),

		false => format!("(\n\t{},\n)", Params.join(",\n\t")),
	};

	let Return = Return.map(|Type| format!(": {Type}")).unwrap_or_default();

	format!("function {Name}{Params}{Return} {Body}")
}

/// Renders an arrow function expression with an optional type-parameter list
/// and return type.
pub fn Arrow(
	TypeParams:Option<&str>,

	Params:&[String],

	Return:Option<&str>,

	Body:&str,
) -> String {
	let Generic =
		TypeParams.map(|Each| format!("<{Each}>")).unwrap_or_default();

	let Return = Return.map(|Type| format!(": {Type}")).unwrap_or_default();

	format!("{Generic}({}){Return} => {Body}", Params.join(", "))
}

/// Renders a generic type reference `Name<arg, arg>`.
pub fn Generic(Name:&str, Args:&[String]) -> String {
	format!("{Name}<{}>", Args.join(", "))
}

/// Renders a member access expression `Target.Name`.
pub fn Member(Target:&str, Name:&str) -> String { format!("{Target}.{Name}") }

/// Renders an index access expression `Target[Key]`.
pub fn Index(Target:&str, Key:&str) -> String { format!("{Target}[{Key}]") }

/// Renders a binary expression `Left Operator Right`.
pub fn Binary(Left:&str, Operator:&str, Right:&str) -> String {
	format!("{Left} {Operator} {Right}")
}

/// Renders a unary expression, separating alphabetic operators from their
/// operand with a space and punctuation operators without one.
pub fn Unary(Operator:&str, Value:&str) -> String {
	let Space = match Operator.chars().last() {
		Some(Each) if Each.is_alphabetic() => " ",

		_ => "",
	};

	format!("{Operator}{Space}{Value}")
}

/// Renders a parenthesised expression `(Value)`.
pub fn Paren(Value:&str) -> String { format!("({Value})") }

/// Renders a conditional expression `Condition ? Then : Else`.
pub fn Ternary(Condition:&str, Then:&str, Else:&str) -> String {
	format!("{Condition} ? {Then} : {Else}")
}

/// Escapes literal text inside a backtick template literal.
fn Escape_Template(Text:&str) -> String {
	let mut Out = String::new();

	let mut Chars = Text.chars().peekable();

	while let Some(Each) = Chars.next() {
		match Each {
			'\\' => Out.push_str("\\\\"),

			'`' => Out.push_str("\\`"),

			'$' if Chars.peek() == Some(&'{') => Out.push_str("\\$"),

			Other => Out.push(Other),
		}
	}

	Out
}

/// Renders a backtick template literal with `${<Expr>}` interpolations between
/// the literal fragments; `Literals` has one more entry than `Exprs`.
pub fn Template(Literals:&[&str], Exprs:&[String]) -> String {
	let mut Out = String::from("`");

	for (Index, Literal) in Literals.iter().enumerate() {
		Out.push_str(&Escape_Template(Literal));

		if let Some(Expr) = Exprs.get(Index) {
			Out.push_str("${");

			Out.push_str(Expr);

			Out.push('}');
		}
	}

	Out.push('`');

	Out
}

/// Renders a bare function call expression `Name(Args)` without a semicolon.
pub fn Invoke_Function(Name:&str, Args:&str) -> String {
	format!("{Name}({Args})")
}

/// Renders a constructor expression `new <Name>(<Args>)`.
pub fn New(Name:&str, Args:&str) -> String { format!("new {Name}({Args})") }

/// Renders an argument list by joining arguments with `, `.
pub fn Args(Items:&[String]) -> String { Items.join(", ") }

/// Renders one argument list with one argument per line and a trailing comma.
fn Args_Lines(Args:&[String]) -> String {
	if Args.is_empty() {
		return String::new();
	}

	format!("\n\t{},\n", Args.join(",\n\t"))
}

/// Renders a receiver call expression with one argument per line.
pub fn Invoke_Lines(Target:&str, Name:&str, Args:&[String]) -> String {
	format!("{Target}.{Name}({})", Args_Lines(Args))
}

/// Renders a bare function call expression with one argument per line.
pub fn Call_Function_Lines(Name:&str, Args:&[String]) -> String {
	format!("{Name}({})", Args_Lines(Args))
}

/// Renders a type assertion `Value as Type`.
pub fn As(Value:&str, Type:&str) -> String { format!("{Value} as {Type}") }

/// Renders `Value as const satisfies Type`.
pub fn Const_Satisfies(Value:&str, Type:&str) -> String {
	format!("{Value} as const satisfies {Type}")
}

/// Renders a boolean literal.
pub fn Bool(Value:bool) -> String {
	match Value {
		true => "true".to_string(),

		false => "false".to_string(),
	}
}

/// Renders an unsigned decimal literal.
pub fn Number(Value:usize) -> String { Value.to_string() }

/// Renders the `null` literal.
pub fn Null() -> String { "null".to_string() }

/// Renders the `undefined` literal.
pub fn Undefined() -> String { "undefined".to_string() }

/// Renders a module re-export `export * from "<Source>";`.
pub fn Export_From(Source:&str) -> String {
	format!("export * from {};", Quote(Source))
}

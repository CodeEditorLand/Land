//! # Reactor::Test::Round::Schema_Canonical_Plane: typed schema descriptors, signature parsing and summaries
//!
//! ## Contract
//!
//! - `Signature::Parse` MUST handle generics, nested object literals, comments,
//!   string literals, optional and rest parameters, missing returns and
//!   malformed or empty text without panicking.
//! - `ReturnKind::Classify` MUST classify by the leading return-type token.
//! - `Schema::new` MUST sort by id, keep the first duplicate and support
//!   `find`, plane/mechanism/namespace filters and deterministic summaries.
//!
//! ## Limits
//!
//! - Textual parser tests only; no type resolution or runtime execution.

use bbtree::unsync::BBTreeSet;

use Reactor::{
	Capability::{Capability, Fallback},
	Routing::{Contract, Kind},
	Schema::{
		Descriptor,
		Mechanism,
		Param,
		Plane,
		ReturnKind,
		Schema,
		SchemaSummary,
		Signature,
	},
};

/// Shorthand for an expected parsed parameter.
fn Param_Of(Name:&str, Type:&str, Optional:bool, Rest:bool) -> Param {

	Param {
		name:Name.to_string(),

		ty:Type.to_string(),

		optional:Optional,

		rest:Rest,
	}
}

/// A descriptor skeleton with a conservative request contract and no signature.
fn Base(
	ID:&str,

	Plane:Plane,

	Mechanism:Mechanism,

	Namespace:&str,

	Name:&str,
) -> Descriptor {

	Descriptor {
		id:ID.to_string(),

		plane:Plane,

		mechanism:Mechanism,

		namespace:Namespace.to_string(),

		name:Name.to_string(),

		signature:None,

		contract:Contract::Request(),

		capability:None,

		fallback:None,

		provider:"test".to_string(),

		source:"test".to_string(),
	}
}

/// Conservative unknown contract used by generated surfaces.
fn Unknown_Contract() -> Contract {

	Contract {
		kind:Kind::Unknown,

		ordered:true,

		cancellable:false,

		mutating:true,

		idempotent:false,
	}
}

#[test]
fn Parse_Method_With_Generics() {

	let Raw = "getAccounts(providerId: string): Thenable<readonly AuthenticationSessionAccountInformation[]>";

	let Parsed = Signature::Parse(Raw);

	assert_eq!(Parsed.raw, Raw);

	assert_eq!(
		Parsed.returns,

		"Thenable<readonly AuthenticationSessionAccountInformation[]>"
	);

	assert_eq!(Parsed.return_kind, ReturnKind::Thenable);

	assert_eq!(
		Parsed.params,

		vec![Param_Of("providerId", "string", false, false)]
	);

	// A leading method name is skipped and nested generic commas stay inside
	// one parameter type.
	let Nested = Signature::Parse(
		"foo<T>(items: readonly Map<string, Array<T | undefined>>, options: { callback: (value: T) => void; nested?: { a: [number, string] } }): Thenable<readonly T[]>",
	);

	assert_eq!(Nested.params.len(), 2);

	assert_eq!(
		Nested.params[0],

		Param_Of(
			"items",

			"readonly Map<string, Array<T | undefined>>",

			false,

			false
		)
	);

	assert_eq!(
		Nested.params[1],

		Param_Of(
			"options",

			"{ callback: (value: T) => void; nested?: { a: [number, string] } }",

			false,

			false,
		)
	);

	assert_eq!(Nested.returns, "Thenable<readonly T[]>");

	assert_eq!(Nested.return_kind, ReturnKind::Thenable);
}

#[test]
fn Parse_Object_Literals_Arrow_Types_And_Comments() {

	let Parsed = Signature::Parse(
		"(x: {a:number; b:string}, y?: number, ...rest: string[]): void",
	);

	assert_eq!(Parsed.params.len(), 3);

	assert_eq!(
		Parsed.params[0],

		Param_Of("x", "{a:number; b:string}", false, false)
	);

	assert_eq!(Parsed.params[1], Param_Of("y", "number", true, false));

	assert_eq!(Parsed.params[2], Param_Of("rest", "string[]", false, true));

	assert_eq!(Parsed.returns, "void");

	assert_eq!(Parsed.return_kind, ReturnKind::Void);

	// A function-typed parameter contains a nested parameter list and an arrow.
	let Arrow = Signature::Parse(
		"registerTextEditorCommand(command: string, callback: (textEditor: TextEditor, edit: TextEditorEdit, ...args: any[]) => void, thisArg?: any): Disposable",
	);

	assert_eq!(Arrow.params.len(), 3);

	assert_eq!(Arrow.params[0], Param_Of("command", "string", false, false));

	assert_eq!(
		Arrow.params[1],

		Param_Of(
			"callback",

			"(textEditor: TextEditor, edit: TextEditorEdit, ...args: any[]) => void",

			false,

			false,
		)
	);

	assert_eq!(Arrow.params[2], Param_Of("thisArg", "any", true, false));

	assert_eq!(Arrow.returns, "Disposable");

	assert_eq!(Arrow.return_kind, ReturnKind::Disposable);

	// JSDoc comments inside an object literal may contain commas, brackets and
	// backticks; they are skipped while scanning but kept in the type text.
	let Commented = Signature::Parse(
		"registerWebviewViewProvider(viewId: string, provider: WebviewViewProvider, options?: { /** * Content, with (parens), } brace and `backticks`. */ readonly webviewOptions?: { /** nested ] and , comma */ readonly retainContextWhenHidden?: boolean; }; }): Disposable",
	);

	assert_eq!(Commented.params.len(), 3);

	assert_eq!(Commented.params[0], Param_Of("viewId", "string", false, false));

	assert_eq!(
		Commented.params[1],

		Param_Of("provider", "WebviewViewProvider", false, false)
	);

	assert_eq!(Commented.params[2].name, "options");

	assert!(Commented.params[2].optional);

	assert!(
		Commented.params[2]
			.ty
			.starts_with("{ /** * Content, with (parens), } brace")
	);

	assert!(
		Commented.params[2]
			.ty
			.ends_with("readonly retainContextWhenHidden?: boolean; }; }")
	);

	assert_eq!(Commented.returns, "Disposable");

	assert_eq!(Commented.return_kind, ReturnKind::Disposable);
}

#[test]
fn Parse_Optional_Rest_String_Literals_And_Unnamed_Params() {

	let Literals = Signature::Parse(
		"foo(x: \"a,b(c)\", y: 'd,e}', z: { a: number }, ...rest: string[]): Promise<string>",
	);

	assert_eq!(Literals.params.len(), 4);

	assert_eq!(Literals.params[0], Param_Of("x", "\"a,b(c)\"", false, false));

	assert_eq!(Literals.params[1], Param_Of("y", "'d,e}'", false, false));

	assert_eq!(
		Literals.params[2],

		Param_Of("z", "{ a: number }", false, false)
	);

	assert_eq!(Literals.params[3], Param_Of("rest", "string[]", false, true));

	assert_eq!(Literals.returns, "Promise<string>");

	assert_eq!(Literals.return_kind, ReturnKind::Thenable);

	// A template literal type hides its comma from the top-level splitter.
	let Template = Signature::Parse("bar(value: `a,b${string}`): void");

	assert_eq!(
		Template.params,

		vec![Param_Of("value", "`a,b${string}`", false, false)]
	);

	assert_eq!(Template.return_kind, ReturnKind::Void);

	// Parameters without a type, optional-only parameters and destructuring
	// patterns are kept verbatim.
	let Bare = Signature::Parse("baz(flag?, ...args): void");

	assert_eq!(
		Bare.params,

		vec![
			Param_Of("flag", "", true, false),

			Param_Of("args", "", false, true),
		]
	);

	assert_eq!(
		Signature::Parse("qux({ a: b }: Options): void").params,

		vec![Param_Of("{ a: b }", "Options", false, false)]
	);
}

#[test]
fn Parse_No_Return_And_Malformed_Input_Never_Panics() {

	// A valid parameter list without a return annotation.
	let No_Return = Signature::Parse("bar(x: number)");

	assert_eq!(No_Return.params, vec![Param_Of("x", "number", false, false)]);

	assert_eq!(No_Return.returns, "");

	assert_eq!(No_Return.return_kind, ReturnKind::Unknown);

	assert_eq!(No_Return.raw, "bar(x: number)");

	// Text with no `(` at all: parameters and return are both empty.
	for Raw in [
		"just text",

		"",

		"   ",

		"foo",

		"foo)",

		"foo(x: number",

		"foo(",

		"(((",

		"foo(x: \"unterminated, y: number): void",
	] {
		let Parsed = Signature::Parse(Raw);

		assert!(Parsed.params.is_empty(), "raw: {Raw:?}");

		assert_eq!(Parsed.returns, "", "raw: {Raw:?}");

		assert_eq!(Parsed.return_kind, ReturnKind::Unknown, "raw: {Raw:?}");

		assert_eq!(Parsed.raw, Raw, "raw: {Raw:?}");
	}

	// The first `)` closes the list; trailing junk that is not a top-level `:`
	// leaves the return empty and unknown.
	for Raw in [
		"foo(x: number)): void",

		"foo(x: number) => void",

		"foo(x: number) garbage",
	] {
		let Parsed = Signature::Parse(Raw);

		assert_eq!(
			Parsed.params,

			vec![Param_Of("x", "number", false, false)],

			"raw: {Raw:?}"
		);

		assert_eq!(Parsed.returns, "", "raw: {Raw:?}");

		assert_eq!(Parsed.return_kind, ReturnKind::Unknown, "raw: {Raw:?}");
	}

	// A colon with nothing after it is an empty unknown return.
	let Empty_Return = Signature::Parse("foo(x: number): ");

	assert_eq!(Empty_Return.returns, "");

	assert_eq!(Empty_Return.return_kind, ReturnKind::Unknown);

	// Empty parameter lists with and without a return annotation.
	let Unit = Signature::Parse("foo()");

	assert!(Unit.params.is_empty());

	assert_eq!(Unit.returns, "");

	assert_eq!(Unit.return_kind, ReturnKind::Unknown);

	let Void = Signature::Parse("foo(): void");

	assert!(Void.params.is_empty());

	assert_eq!(Void.returns, "void");

	assert_eq!(Void.return_kind, ReturnKind::Void);

	// Surrounding whitespace stays in `raw`; type text is trimmed.
	let Padded = Signature::Parse("  foo( x: number ):  string  ");

	assert_eq!(Padded.raw, "  foo( x: number ):  string  ");

	assert_eq!(Padded.params, vec![Param_Of("x", "number", false, false)]);

	assert_eq!(Padded.returns, "string");

	assert_eq!(Padded.return_kind, ReturnKind::Value);
}

#[test]
fn Parse_Skips_Parentheses_In_Quoted_Method_Names_And_Comments() {

	// A quoted method name may itself contain parentheses; the parameter list
	// starts at the first `(` outside the quoted name.
	let Quoted = Signature::Parse("\"open(close)\"(value: string): number");

	assert_eq!(Quoted.params, vec![Param_Of("value", "string", false, false)]);

	assert_eq!(Quoted.returns, "number");

	assert_eq!(Quoted.return_kind, ReturnKind::Value);

	let Single = Signature::Parse("'a(b)'(flag?: boolean): void");

	assert_eq!(Single.params, vec![Param_Of("flag", "boolean", true, false)]);

	assert_eq!(Single.returns, "void");

	assert_eq!(Single.return_kind, ReturnKind::Void);

	// A comment in the leading name may contain `(` as well.
	let Commented = Signature::Parse(
		"method /* (ignored) */ (path: string, line?: number): Thenable<void>",
	);

	assert_eq!(
		Commented.params,

		vec![
			Param_Of("path", "string", false, false),

			Param_Of("line", "number", true, false),
		]
	);

	assert_eq!(Commented.returns, "Thenable<void>");

	assert_eq!(Commented.return_kind, ReturnKind::Thenable);

	// An unterminated quote in the leading name leaves no usable parameter
	// list.
	let Unterminated = Signature::Parse("\"open(value: string): void");

	assert!(Unterminated.params.is_empty());

	assert_eq!(Unterminated.returns, "");

	assert_eq!(Unterminated.return_kind, ReturnKind::Unknown);
}

#[test]
fn ReturnKind_Classifies_By_Leading_Token() {

	for (Type, Expected) in [
		("Thenable<readonly T[]>", ReturnKind::Thenable),

		("Promise<void>", ReturnKind::Thenable),

		("  Thenable<X>  ", ReturnKind::Thenable),

		("Event<Uri>", ReturnKind::Event),

		("Disposable", ReturnKind::Disposable),

		("Disposable | undefined", ReturnKind::Disposable),

		("void", ReturnKind::Void),

		("undefined", ReturnKind::Void),

		("AsyncIterable<string>", ReturnKind::Stream),

		("Iterable<number>", ReturnKind::Stream),

		("ReadableStream<Uint8Array>", ReturnKind::Stream),

		("string", ReturnKind::Value),

		("{ a: number }", ReturnKind::Value),

		("", ReturnKind::Unknown),

		("   ", ReturnKind::Unknown),
	] {
		assert_eq!(ReturnKind::Classify(Type), Expected, "type: {Type:?}");
	}

	assert_eq!(ReturnKind::Value.as_str(), "Value");

	assert_eq!(ReturnKind::Thenable.as_str(), "Thenable");

	assert_eq!(ReturnKind::Event.as_str(), "Event");

	assert_eq!(ReturnKind::Disposable.as_str(), "Disposable");

	assert_eq!(ReturnKind::Void.as_str(), "Void");

	assert_eq!(ReturnKind::Stream.as_str(), "Stream");

	assert_eq!(ReturnKind::Unknown.as_str(), "Unknown");
}

#[test]
fn Schema_Sorts_Dedups_Filters_And_Summarizes() {

	let Event_Signature =
		Signature::Parse("onDidChange(handler: (e: Uri) => void): Event<Uri>");

	let Thenable_Signature = Signature::Parse("read(): Thenable<string>");

	let mut First_A =
		Base("a", Plane::RendererExtHost, Mechanism::VSCodeAPI, "ns", "a");

	First_A.signature = Some(Event_Signature);

	First_A.contract = Contract::Event();

	// A duplicate id with different metadata must be discarded, not merged.
	let mut Duplicate_A =
		Base("a", Plane::Unknown, Mechanism::EffectClaim, "kept-out", "a");

	Duplicate_A.contract = Unknown_Contract();

	let mut B =
		Base("b", Plane::RendererExtHost, Mechanism::VSCodeAPI, "ns", "b");

	B.signature = Some(Thenable_Signature);

	let mut C = Base("c", Plane::Wind, Mechanism::Descriptor, "file", "c");

	C.contract = Contract::ReadOnlyRequest();

	C.capability = Some(Capability::new("file.read"));

	C.fallback = Some(Fallback::Legacy);

	let Built =
		Schema::new(vec![B.clone(), First_A.clone(), Duplicate_A, C.clone()]);

	assert_eq!(Built.len(), 3);

	assert!(!Built.is_empty());

	let IDs:Vec<&str> =
		Built.iter().map(|Descriptor| Descriptor.id.as_str()).collect();

	assert_eq!(IDs, vec!["a", "b", "c"]);

	// The first descriptor for a duplicate id is kept.
	assert_eq!(Built.find("a"), Some(&First_A));

	assert_eq!(Built.find("b"), Some(&B));

	assert_eq!(Built.find("c"), Some(&C));

	assert_eq!(Built.find("missing"), None);

	assert_eq!(Built.find("").is_none(), true);

	let Plane_IDs = |Plane:Plane| -> Vec<String> {
		Built.by_plane(Plane).map(|Descriptor| Descriptor.id.clone()).collect()
	};

	assert_eq!(Plane_IDs(Plane::RendererExtHost), vec!["a", "b"]);

	assert_eq!(Plane_IDs(Plane::Wind), vec!["c"]);

	assert_eq!(Plane_IDs(Plane::State).len(), 0);

	let Mechanism_IDs = |Mechanism:Mechanism| -> Vec<String> {
		Built
			.by_mechanism(Mechanism)
			.map(|Descriptor| Descriptor.id.clone())
			.collect()
	};

	assert_eq!(Mechanism_IDs(Mechanism::VSCodeAPI), vec!["a", "b"]);

	assert_eq!(Mechanism_IDs(Mechanism::Descriptor), vec!["c"]);

	assert_eq!(Mechanism_IDs(Mechanism::EffectClaim).len(), 0);

	let Namespace_IDs = |Namespace:&str| -> Vec<String> {
		Built
			.by_namespace(Namespace)
			.map(|Descriptor| Descriptor.id.clone())
			.collect()
	};

	assert_eq!(Namespace_IDs("ns"), vec!["a", "b"]);

	assert_eq!(Namespace_IDs("file"), vec!["c"]);

	assert_eq!(Namespace_IDs("kept-out").len(), 0);

	let Summary = Built.summary();

	assert_eq!(Summary, SchemaSummary::Build(&Built));

	assert_eq!(Summary.total, Built.len());

	assert_eq!(Summary.total, 3);

	assert_eq!(
		Summary.by_plane,

		vec![
			(Plane::VSCodeAPI, 0),

			(Plane::RendererMain, 0),

			(Plane::RendererExtHost, 2),

			(Plane::ExtHostRPC, 0),

			(Plane::Wind, 1),

			(Plane::Contribution, 0),

			(Plane::State, 0),

			(Plane::Unknown, 0),
		]
	);

	assert_eq!(
		Summary.by_mechanism,

		vec![
			(Mechanism::VSCodeAPI, 2),

			(Mechanism::ChannelCall, 0),

			(Mechanism::ChannelEvent, 0),

			(Mechanism::ExtHostRPC, 0),

			(Mechanism::Command, 0),

			(Mechanism::Contribution, 0),

			(Mechanism::EffectClaim, 0),

			(Mechanism::Descriptor, 1),

			(Mechanism::Unknown, 0),
		]
	);

	assert_eq!(
		Summary.by_plane.iter().map(|(_, Count)| Count).sum::<usize>(),

		3
	);

	assert_eq!(
		Summary.by_mechanism.iter().map(|(_, Count)| Count).sum::<usize>(),

		3
	);

	assert_eq!(Summary.with_signature, 2);

	assert_eq!(Summary.without_signature, 1);

	assert_eq!(
		Summary.with_signature + Summary.without_signature,

		Summary.total
	);

	assert_eq!(Summary.events, 1);

	assert_eq!(Summary.thenables, 1);

	assert_eq!(Summary.descriptors_with_capability, 1);

	// An empty schema is valid and summarizes to zeros.
	let Empty = Schema::new(Vec::new());

	assert_eq!(Empty.len(), 0);

	assert!(Empty.is_empty());

	assert_eq!(Empty.iter().count(), 0);

	assert_eq!(Empty.find("a"), None);

	assert_eq!(Empty.by_plane(Plane::Unknown).count(), 0);

	assert_eq!(Empty.by_mechanism(Mechanism::Unknown).count(), 0);

	assert_eq!(Empty.by_namespace("ns").count(), 0);

	let Empty_Summary = Empty.summary();

	assert_eq!(Empty_Summary.total, 0);

	assert_eq!(Empty_Summary.by_plane.len(), Plane::ALL.len());

	assert_eq!(Empty_Summary.by_mechanism.len(), Mechanism::ALL.len());

	assert_eq!(
		Empty_Summary.by_plane.iter().map(|(_, Count)| Count).sum::<usize>(),

		0
	);

	assert_eq!(
		Empty_Summary
			.by_mechanism
			.iter()
			.map(|(_, Count)| Count)
			.sum::<usize>(),

		0
	);

	assert_eq!(Empty_Summary.with_signature, 0);

	assert_eq!(Empty_Summary.without_signature, 0);

	assert_eq!(Empty_Summary.events, 0);

	assert_eq!(Empty_Summary.thenables, 0);

	assert_eq!(Empty_Summary.descriptors_with_capability, 0);
}

#[test]
fn Plane_And_Mechanism_Labels_Round_Trip() {

	let Plane_Labels:Vec<&str> =
		Plane::ALL.iter().map(|Plane| Plane.as_str()).collect();

	assert_eq!(
		Plane_Labels,

		vec![
			"VSCodeAPI",

			"RendererMain",

			"RendererExtHost",

			"ExtHostRPC",

			"Wind",

			"Contribution",

			"State",

			"Unknown",
		]
	);

	for Plane in Plane::ALL {
		assert_eq!(Plane::From_Label(Plane.as_str()), Plane);
	}

	assert_eq!(Plane::From_Label("renderer-ext-host"), Plane::RendererExtHost);

	assert_eq!(Plane::From_Label("vscode-api"), Plane::VSCodeAPI);

	assert_eq!(Plane::From_Label("bogus"), Plane::Unknown);

	assert_eq!(
		Plane::ALL.iter().copied().collect::<BBTreeSet<_>>().len(),

		Plane::ALL.len()
	);

	let Mechanism_Labels:Vec<&str> =
		Mechanism::ALL.iter().map(|Mechanism| Mechanism.as_str()).collect();

	assert_eq!(
		Mechanism_Labels,

		vec![
			"VSCodeAPI",

			"ChannelCall",

			"ChannelEvent",

			"ExtHostRPC",

			"Command",

			"Contribution",

			"EffectClaim",

			"Descriptor",

			"Unknown",
		]
	);

	for Mechanism in Mechanism::ALL {
		assert_eq!(Mechanism::From_Label(Mechanism.as_str()), Mechanism);
	}

	assert_eq!(Mechanism::From_Label("vscode-api"), Mechanism::VSCodeAPI);

	assert_eq!(Mechanism::From_Label("channel-call"), Mechanism::ChannelCall);

	assert_eq!(Mechanism::From_Label("channel-event"), Mechanism::ChannelEvent);

	assert_eq!(Mechanism::From_Label("ext-host-rpc"), Mechanism::ExtHostRPC);

	assert_eq!(Mechanism::From_Label("command"), Mechanism::Command);

	assert_eq!(Mechanism::From_Label("contribution"), Mechanism::Contribution);

	assert_eq!(Mechanism::From_Label("effectClaims"), Mechanism::EffectClaim);

	assert_eq!(Mechanism::From_Label("descriptor"), Mechanism::Descriptor);

	assert_eq!(Mechanism::From_Label("bogus"), Mechanism::Unknown);

	assert_eq!(
		Mechanism::ALL.iter().copied().collect::<BBTreeSet<_>>().len(),

		Mechanism::ALL.len()
	);
}

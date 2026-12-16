//! # Store::FactKind: one fact family as a declaration
//!
//! ## What this is
//!
//! `FactKind` rows: `{ Id, Node, Callee, Arg, Fields, Key, Side, Derivation,
//! Claimed }` - a small pattern over the source AST (node kind, callee or
//! member name, argument position, field extraction) that one generic matcher
//! interprets. A mined candidate is a `FactKind` with `Claimed: false` until a
//! `Decision` promotes it.
//!
//! Declared through `Family!` (`Projection: "factkinds"`).

crate::Family! {
	FactKind,
	Schema: "Land.Knowledge.FactKind/dev",
	Table: FactKind,
	Title: "FactKinds",
	Projection: "factkinds",
	Fields {
		Id: String,
		Node: String,
		Callee: String,
		Arg: String,
		/// `Any` | `Member` | `Bare`: the callee form the pattern matches.
		#[serde(default)]
		Form: String,
		Fields: Vec<String>,
		Key: String,
		Side: String,
		Derivation: String,
		Claimed: bool,
	},
	Key: |Each: &Type| Each.Id.clone(),
	Defaults: Defaults_Decl(),
	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Node.is_empty() || Each.Derivation.is_empty() {
			return Err(String::from(
				"a fact kind needs an id, a node kind and a derivation",
			));
		}

		Ok(())
	},
	Message: "every fact kind names its id, node, callee, arg, fields, key, side and derivation",
}

/// The fact families declared as patterns over the source AST.
fn Defaults_Decl() -> Vec<Type> {
	let Row = |Id:&str,
	           Node:&str,
	           Callee:&str,
	           Arg:&str,
	           Form:&str,
	           Fields:&[&str],
	           Key:&str,
	           Derivation:&str| {
		Type {
			Id:String::from(Id),
			Node:String::from(Node),
			Callee:String::from(Callee),
			Arg:String::from(Arg),
			Form:String::from(Form),
			Fields:Fields.iter().map(|Each| Each.to_string()).collect(),
			Key:String::from(Key),
			Side:String::from("both"),
			Derivation:String::from(Derivation),
			Claimed:true,
		}
	};

	vec![
		Row(
			"Commands",
			"CallExpression",
			"registerCommand",
			"0",
			"Any",
			&["Id", "Module", "Line"],
			"Id",
			"oxc:registerCommand",
		),
		Row(
			"Services",
			"VariableDeclarator",
			"createDecorator",
			"0",
			"Any",
			&["Id", "Symbol", "Module", "Line"],
			"Id",
			"oxc:createDecorator",
		),
		Row(
			"Channels",
			"CallExpression",
			"registerChannel",
			"0",
			"Member",
			&["Id", "Service", "Module", "Line"],
			"Id",
			"oxc:registerChannel",
		),
		Row(
			"Proxies",
			"CallExpression",
			"createProxyIdentifier",
			"0",
			"Bare",
			&["Id", "Interface", "Module", "Line"],
			"Id",
			"oxc:createProxyIdentifier",
		),
		Row(
			"Keybindings",
			"CallExpression",
			"registerKeybindingRule",
			"0",
			"Any",
			&["Command", "Module", "Line"],
			"Command",
			"oxc:registerKeybindingRule",
		),
		Row(
			"ExtensionPoints",
			"CallExpression",
			"registerExtensionPoint",
			"0.extensionPoint",
			"Any",
			&["Id", "Owner", "Module", "Line"],
			"Id",
			"oxc:registerExtensionPoint",
		),
		Row(
			"Menus",
			"CallExpression",
			"appendMenuItem",
			"0",
			"Any",
			&["Command", "Group", "Module", "Line"],
			"Command",
			"oxc:appendMenuItem",
		),
	]
}

//! # LibraryStore::Build::Emit: shared build-script helpers (tokens, OUT_DIR, generated tables)
//!
//! ## Contract
//!
//! - `Render`/`Render_Header` MUST parse tokens through the strict
//!   `Hosted::Code::Try_Pretty::Fn` and format them; `Write`/`Out_At` MUST
//!   write only when bytes change; the command registry MUST build from
//!   `LibraryStore::Contract::Command`.
//! - A generated file built by string concatenation MUST be refused: every
//!   emitter composes `quote!`/`syn` tokens through `Render`/`Render_Header`/
//!   `Command_Registry`/`Terminal_Registry`; a stale `OUT_DIR` file MUST NOT be
//!   written.
//! - Every `Registry!` table MUST sort rows by their first column (tie-broken
//!   by the full row) before rendering `ALL`, the `$Template` text and the
//!   digest, so output is independent of input order.
//! - Every `Registry!` template MUST intern each `&'static str` column that
//!   repeats any value into one shared `STRINGS` pool with `u16` index columns,
//!   leaving all-unique string columns inline and preserving row values, row
//!   order and digests.
//!
//! ## Limits
//!
//! - One helper owns the token rule and write rule repeated by every Element
//!   build script.
//! - No second token renderer.

pub mod Cell_Token;

pub mod Lookup_Source;

pub mod Header_Asset;

pub mod Table_Header;

pub mod Unquoted;

pub mod Collapse_Whitespace;

pub mod Render;

pub mod Render_Header;

pub mod Render_Text;

pub mod Out;

pub mod Out_At;

pub mod Command_Registry;

pub mod Route_Registration;

pub mod Render_Cfg;

pub mod Cfg_Flags;

pub mod Route_Registration_For;

pub mod Composition_Crate;

pub mod Cfg_Flags_From;

pub mod Port;

pub mod Terminal_Registry;

pub mod Error_Enums;

pub mod Route_Dispatch;

pub mod Table_Header_Text;

pub mod Command_Header_Text;

pub mod Route_Header_Text;

pub mod Terminal_Header_Text;

/// Choose the documented header renderer for one generated table template:
/// the trailing `Fragment` marker selects plain `//` comments for an
/// `include!`d output (rustc refuses inner doc comments there, E0753).
macro_rules! Registry_Header {
	($Table:expr, $Tuple:expr, $Lookup:expr) => {
		Table_Header::Fn($Table, $Tuple, $Lookup)
	};

	($Table:expr, $Tuple:expr, $Lookup:expr,Fragment) => {
		Table_Header::Fragment::Fn($Table, $Tuple, $Lookup)
	};
}

/// Declare a registry emitter and its forward-pass template:
///
/// - `$Name(Rows)` renders the fully expanded Rust (`TABLE`, `DIGEST`, `COUNT`,
///   `ALL`, `Walk` and the lookup) - what the build writes into `Target` and
///   folds back to verify.
/// - `$Template(Rows)` renders the unexpanded store+walker as `quote!` tokens
///   through `Render_Header` (strict `Hosted::Code::Try_Pretty`): packed string
///   and column declarations plus a const `Build_All` builder and a `Table!`
///   invocation holding `Rows = Build_All()`, the digest and the lookup kind -
///   what the build writes into `Generated/` beside the `include!` sites.
///   Repeated string values in any column are interned once in one shared
///   `STRINGS` pool and referenced through `u16` index columns; all-unique
///   string columns remain inline.
/// - Every `Registry!`/`Compact_Registry!` template MUST build its Rust items
///   as `quote!` tokens through `Render_Header` and `Hosted::Code::Pool`; no
///   `.push_str` source text is assembled.
/// - A trailing `Fragment` marker on a `Registry!` declaration MUST emit the
///   template header with plain `//` comments: the output is `include!`d and
///   rustc refuses inner doc comments (`//!`) inside `include!` (E0753).
macro_rules! Registry {

	(
		$Name:ident,

		$Template:ident,

		$Table:literal,

		$Family:ident $(:: $Family_Sub:ident)*,

		$Lookup:ident,

		$Tuple:ty,

		( $First:expr $(, $Column:expr)* ) $(, $Fragment:ident)?
	) => {
		/// The expanded registry: `TABLE`, `DIGEST`, `COUNT`, `ALL`, `Walk`
		/// and the lookup.
		pub fn $Name(Rows:&[crate::$Family $(:: $Family_Sub)*::Type]) -> Result<String, String> {
			let mut Keyed:Vec<(String, String, &crate::$Family $(:: $Family_Sub)*::Type)> = Rows
				.iter()
				.map(|Each| {
					let Cells:Vec<String> = vec![
						($First)(Each).to_string(),
						$( ($Column)(Each).to_string() ),*
					];

					let Key = Cells[0].clone();

					let Line = Hosted::Text::Join::Fn(&Cells, "|");

					(Key, Line, Each)
				})
				.collect();

			Keyed.sort_by(|Left, Right| {
				(&Left.0, &Left.1).cmp(&(&Right.0, &Right.1))
			});

			let Ordered:Vec<&crate::$Family $(:: $Family_Sub)*::Type> =
				Keyed.iter().map(|(_, _, Each)| *Each).collect();

			let Cells:Vec<String> = Keyed
				.iter()
				.map(|(_, Line, _)| Line.clone())
				.collect();

			let List = Hosted::Line::Join::Fn(&Cells);

			let Digest = Projective::File::Digest_Of::Fn(&List);

			let Count = Ordered.len();

			let Rows_Tokens:Vec<TokenStream> = Ordered
				.iter()
				.copied()
				.map(|Each| {
					let Cells:Vec<TokenStream> = vec![
						{
							let Value = ($First)(Each);

							Value.Cell_Token()
						},
						$(
						{
							let Value = ($Column)(Each);

							Value.Cell_Token()
						}
					),*
					];

					quote! { (#(#Cells),*) }
				})
				.collect();

			let Lookup = crate::Build::Emit::Lookup_Source::Lookup_Source!($Lookup);

			let Tokens = quote! {
				pub const TABLE:&str = $Table;

				pub const DIGEST:&str = #Digest;

				pub const COUNT:usize = #Count;

				pub const ALL:&[$Tuple] = &[ #(#Rows_Tokens),* ];

				pub fn Walk(Mut:&mut impl FnMut(&'static $Tuple)) {
					for Each in ALL {
						Mut(Each);
					}
				}

				#Lookup
			};

			Render::Fn(Tokens)
		}

		/// The unexpanded store+walker: a `Table!` invocation with the rows.
		pub fn $Template(Rows:&[crate::$Family $(:: $Family_Sub)*::Type]) -> Result<String, String> {
			let mut Keyed:Vec<(String, String, &crate::$Family $(:: $Family_Sub)*::Type)> = Rows
				.iter()
				.map(|Each| {
					let Cells:Vec<String> = vec![
						($First)(Each).to_string(),
						$( ($Column)(Each).to_string() ),*
					];

					let Key = Cells[0].clone();

					let Line = Hosted::Text::Join::Fn(&Cells, "|");

					(Key, Line, Each)
				})
				.collect();

			Keyed.sort_by(|Left, Right| {
				(&Left.0, &Left.1).cmp(&(&Right.0, &Right.1))
			});

			let Ordered:Vec<&crate::$Family $(:: $Family_Sub)*::Type> =
				Keyed.iter().map(|(_, _, Each)| *Each).collect();

			let Cells:Vec<String> = Keyed
				.iter()
				.map(|(_, Line, _)| Line.clone())
				.collect();

			let List = Hosted::Line::Join::Fn(&Cells);

			let Digest = Projective::File::Digest_Of::Fn(&List);

			let Count = Ordered.len();

			let Tuple = Collapse_Whitespace::Fn(&stringify!($Tuple));

			let Tuple_Type = syn::parse_str::<syn::Type>(&Tuple)
				.map_err(|Why| format!("registry template tuple does not parse: {Why}"))?;

			let Table_Name = Unquoted::Fn($Table);

			let Table_Ident = syn::parse_str::<syn::Ident>(Table_Name)
				.map_err(|Why| format!("registry table `{Table_Name}` is not an identifier: {Why}"))?;

			let Lookup_Name = stringify!($Lookup);

			let Lookup_Ident = syn::parse_str::<syn::Ident>(Lookup_Name)
				.map_err(|Why| format!("registry lookup `{Lookup_Name}` is not an identifier: {Why}"))?;

			let Body = match Count {
				0 => quote! {
					const fn Build_All() -> [#Tuple_Type; 0] {
						[]
					}
				},

				_ => {
					let mut Column_Names:Vec<String> = Vec::new();

					let mut Column_Cells:Vec<Vec<TokenStream>> = Vec::new();

					let mut Column_Types:Vec<&'static str> = Vec::new();

					let mut Column_Defaults:Vec<&'static str> = Vec::new();

					{
						let Tokens:Vec<TokenStream> = Ordered
							.iter()
							.copied()
							.map(|Each| {
								let Value = ($First)(Each);

								Value.Cell_Token()
							})
							.collect();

						let Value = ($First)(Ordered[0]);

						Column_Names.push(String::from("COLUMN_0"));

						Column_Cells.push(Tokens);

						Column_Types.push(Value.Cell_Type());

						Column_Defaults.push(Value.Cell_Default());
					}

					let mut Column_Position = 1usize;

					$(
						{
							let Tokens:Vec<TokenStream> = Ordered
								.iter()
								.copied()
								.map(|Each| {
									let Value = ($Column)(Each);

									Value.Cell_Token()
								})
								.collect();

							let Value = ($Column)(Ordered[0]);

							Column_Names.push(format!("COLUMN_{Column_Position}"));

							Column_Cells.push(Tokens);

							Column_Types.push(Value.Cell_Type());

							Column_Defaults.push(Value.Cell_Default());

							Column_Position += 1;
						}
					)*

					let mut Pooled:Vec<bool> = Vec::new();

					for (Position, Cells) in Column_Cells.iter().enumerate() {
						let Repeated = Cells.iter().enumerate().any(|(Index, Cell)| {
							Cells[..Index].iter().any(|Other| {
								Other.to_string() == Cell.to_string()
							})
						});

						Pooled.push(
							Column_Types[Position] == "&'static str" && Repeated
						);
					}

					let mut Pool:Vec<TokenStream> = Vec::new();

					let mut Column_Tokens:Vec<TokenStream> = Vec::new();

					let mut Accessors:Vec<TokenStream> = Vec::new();

					for (Position, Cells) in Column_Cells.iter().enumerate() {
						let Name = &Column_Names[Position];

						let Ident = syn::parse_str::<syn::Ident>(Name).map_err(|Why| {
							format!("registry column `{Name}` is not an identifier: {Why}")
						})?;

						if Pooled[Position] {
							let mut Indices:Vec<u16> = Vec::new();

							for Cell in Cells {
								let Index = match Pool.iter().position(|Each| {
									Each.to_string() == Cell.to_string()
								}) {
									Some(Index) => Index,

									None => {
										Pool.push(Cell.clone());

										Pool.len() - 1
									},
								};

								Indices.push(u16::try_from(Index).map_err(|_| {
									String::from("registry string pool exceeds u16::MAX entries")
								})?);
							}

							Column_Tokens.push(Hosted::Code::Pool::Pool::Render_Column_u16(Name, &Indices));

							Accessors.push(quote! { Text(STRINGS, #Ident, Index) });
						} else {
							let Column_Type_Text = match Column_Types[Position] {
								"&'static str" => String::from("&[&'static str]"),

								Other => format!("&[{Other}]"),
							};

							let Column_Type = syn::parse_str::<syn::Type>(&Column_Type_Text)
								.map_err(|Why| {
									format!("registry column type `{Column_Type_Text}` does not parse: {Why}")
								})?;

							let Doc = format!("Packed column {Name} in row order.");

							Column_Tokens.push(quote! {
								#[doc = #Doc]
								const #Ident:#Column_Type = &[ #(#Cells),* ];
							});

							Accessors.push(quote! { #Ident[Index] });
						}
					}

					let Default_Tokens:Vec<TokenStream> = Column_Defaults
						.iter()
						.map(|Text| {
							Text.parse::<TokenStream>().map_err(|Why| {
								format!("registry default `{Text}` does not tokenize: {Why}")
							})
						})
						.collect::<Result<Vec<_>, String>>()?;

					let Pool_Tokens = match Pool.is_empty() {
						true => quote! {},

						false => quote! {
							#[doc = "Shared string pool for the packed string columns."]
							const STRINGS:&[&'static str] = &[ #(#Pool),* ];
						},
					};

					let Text_Fn = Hosted::Code::Pool::Pool::Render_Text_Fn("Text");

					quote! {
						#Pool_Tokens

						#(#Column_Tokens)*

						#Text_Fn

						const fn Build_All() -> [#Tuple_Type; #Count] {
							let mut Out:[#Tuple_Type; #Count] = [(#(#Default_Tokens,)*); #Count];

							let mut Index = 0usize;

							while Index < #Count {
								Out[Index] = (#(#Accessors,)*);

								Index += 1;
							}

							Out
						}
					}
				},
			};

			let Tokens = quote! {
				#Body

				Table! {
					Table = #Table_Ident,

					Tuple = #Tuple_Type,

					Digest = #Digest,

					Lookup = #Lookup_Ident,

					Rows = Build_All(),
				}
			};

			let Header =
				Registry_Header!(Table_Name, &Tuple, Lookup_Name $(, $Fragment)?);

			Render_Header::Fn(Tokens, &Header)
		}
	};
}

/// Declare a row-free registry emitter: the rows live in the store; the
/// generated projection keeps only the semantic count, digest and an empty
/// `ALL` (the typed rows are read through the store projection).
macro_rules! Compact_Registry {

	(
		$Name:ident,

		$Template:ident,

		$Table:literal,

		$Family:ident $(:: $Family_Sub:ident)*,

		$Tuple:ty,

		( $First:expr $(, $Column:expr)* )
	) => {
		/// The compact expanded registry: `TABLE`, `DIGEST`, `COUNT`,
		/// `STORED` and an empty `ALL`; no row data is compiled in.
		pub fn $Name(Rows:&[crate::$Family $(:: $Family_Sub)*::Type]) -> Result<String, String> {
			let mut Keyed:Vec<(String, String)> = Rows
				.iter()
				.map(|Each| {
					let Cells:Vec<String> = vec![
						($First)(Each).to_string(),
						$( ($Column)(Each).to_string() ),*
					];

					let Key = Cells[0].clone();

					let Line = Hosted::Text::Join::Fn(&Cells, "|");

					(Key, Line)
				})
				.collect();

			Keyed.sort();

			let Cells:Vec<String> =
				Keyed.iter().map(|(_, Line)| Line.clone()).collect();

			let List = Hosted::Line::Join::Fn(&Cells);

			let Digest = Projective::File::Digest_Of::Fn(&List);

			let Count = Keyed.len();

			let Tuple = Collapse_Whitespace::Fn(&stringify!($Tuple));

			Compact_Text($Table, &Tuple, &Digest, Count)
		}

		/// The compact unexpanded registry: identical row-free text.
		pub fn $Template(Rows:&[crate::$Family $(:: $Family_Sub)*::Type]) -> Result<String, String> {
			$Name(Rows)
		}
	};
}

/// The row-free generated table text: semantic count and digest over the
/// sorted `|`-joined rows, with no compiled row data.
fn Compact_Text(
	Table: &str,

	Tuple: &str,

	Digest: &str,

	Count: usize,
) -> Result<String, String> {
	let Tuple_Type = syn::parse_str::<syn::Type>(Tuple)
		.map_err(|Why| format!("compact table tuple does not parse: {Why}"))?;

	let Banner = format!(
		"//! # Surface::{Table}: the derived {Table} table\n//!\n//! ## Contract\n//!\n//! - `TABLE`, `DIGEST`, `COUNT` and `STORED` are emitted with an empty `ALL`: the rows live in `Target/Knowledge.redb` and are read through the typed Store projection; no row data is compiled in.\n//! - `DIGEST` is over the sorted `|`-joined tuples of the typed rows.\n//!\n//! ## Limits\n//!\n//! - Only as current as the last `Build` run; an absent store emits an empty `ALL` list.\n//! - `STORED` is `true`; callers read the rows through the Store projection, not `ALL`."
	);

	let Tokens = quote! {
		pub const TABLE:&str = #Table;

		pub const DIGEST:&str = #Digest;

		pub const COUNT:usize = #Count;

		pub const STORED:bool = true;

		pub const ALL:&[#Tuple_Type] = &[];
	};

	Render_Header::Fn(Tokens, &Banner)
}

Registry! {
	Service_Registry,

	Service_Template,

	"Services",

	Contract::Service,

	Known,

	(&'static str, &'static str, &'static str, &'static str, usize),

	(
		|Each:&crate::Contract::Service::Type| Each.ID.clone(),

		|Each:&crate::Contract::Service::Type| Each.Symbol.clone(),

		|Each:&crate::Contract::Service::Type| Each.Module.clone(),

		|Each:&crate::Contract::Service::Type| Each.Side.clone(),

		|Each:&crate::Contract::Service::Type| Each.Dependents
	)
}

Registry! {
	Boundary_Registry,

	Boundary_Template,

	"Boundaries",

	Interface::Boundary,

	Find,

	(&'static str, usize, usize, usize, usize),

	(
		|Each:&crate::Interface::Boundary::Type| Each.Service.clone(),

		|Each:&crate::Interface::Boundary::Type| Each.Schemas.len(),

		|Each:&crate::Interface::Boundary::Type| Each.Channels.len(),

		|Each:&crate::Interface::Boundary::Type| Each.Proxies.len(),

		|Each:&crate::Interface::Boundary::Type| Each.Holes
	)
}

Registry! {
	Channel_Registry,

	Channel_Template,

	"Channels",

	Contract::Channel,

	Known,

	(&'static str, &'static str, &'static str, &'static str),

	(
		|Each:&crate::Contract::Channel::Type| Each.ID.clone(),

		|Each:&crate::Contract::Channel::Type| Each.Service.clone(),

		|Each:&crate::Contract::Channel::Type| Each.Module.clone(),

		|Each:&crate::Contract::Channel::Type| Each.Side.clone()
	)
}

Registry! {
	Proxy_Registry,

	Proxy_Template,

	"Proxies",

	Contract::Proxy,

	Known,

	(&'static str, &'static str, &'static str, &'static str),

	(
		|Each:&crate::Contract::Proxy::Type| Each.ID.clone(),

		|Each:&crate::Contract::Proxy::Type| Each.Interface.clone(),

		|Each:&crate::Contract::Proxy::Type| Each.Module.clone(),

		|Each:&crate::Contract::Proxy::Type| Each.Side.clone()
	),

	Fragment
}

Registry! {
	ExtensionPoint_Registry,

	ExtensionPoint_Template,

	"ExtensionPoints",

	Interface::ExtensionPoint,

	Known,

	(&'static str, &'static str, &'static str),

	(
		|Each:&crate::Interface::ExtensionPoint::Type| Each.ID.clone(),

		|Each:&crate::Interface::ExtensionPoint::Type| Each.Owner.clone(),

		|Each:&crate::Interface::ExtensionPoint::Type| Each.Module.clone()
	)
}

Registry! {
	StateFamily_Registry,

	StateFamily_Template,

	"StateFamilies",

	Lifecycle::StateFamily,

	Known,

	(&'static str, &'static str, usize),

	(
		|Each:&crate::Lifecycle::StateFamily::Type| Each.Name.clone(),

		|Each:&crate::Lifecycle::StateFamily::Type| Each.Module.clone(),

		|Each:&crate::Lifecycle::StateFamily::Type| Each.Members.len()
	)
}

Registry! {
	Menu_Registry,

	Menu_Template,

	"Menus",

	Inventory::Menu,

	For,

	(&'static str, &'static str, &'static str, &'static str),

	(
		|Each:&crate::Inventory::Menu::Type| Each.Command.clone(),

		|Each:&crate::Inventory::Menu::Type| Each.Group.clone(),

		|Each:&crate::Inventory::Menu::Type| Each.When.clone(),

		|Each:&crate::Inventory::Menu::Type| Each.Module.clone()
	)
}

Registry! {
	Host_Registry,

	Host_Template,

	"Hosts",

	Interface::Host,

	Known,

	(&'static str, &'static str, &'static str),

	(
		|Each:&crate::Interface::Host::Type| Each.ID.clone(),

		|Each:&crate::Interface::Host::Type| Each.Root.clone(),

		|Each:&crate::Interface::Host::Type| Each.FrontendDist.clone()
	)
}

Registry! {
	HostEntry_Registry,

	HostEntry_Template,

	"HostEntries",

	Interface::Host::Declaration::Entry,

	For,

	(&'static str, &'static str, &'static str, &'static str),

	(
		|Each:&crate::Interface::Host::Declaration::Entry::Type| Each.Host.clone(),

		|Each:&crate::Interface::Host::Declaration::Entry::Type| Each.From.clone(),

		|Each:&crate::Interface::Host::Declaration::Entry::Type| Each.To.clone(),

		|Each:&crate::Interface::Host::Declaration::Entry::Type| Each.Mode.clone()
	)
}

Registry! {
	Capability_Registry,

	Capability_Template,

	"Capabilities",

	Contract::Capability,

	Known,

	(&'static str, bool, &'static str, &'static str, usize),

	(
		|Each:&crate::Contract::Capability::Type| Each.ID.clone(),

		|Each:&crate::Contract::Capability::Type| Each.Compiled,

		|Each:&crate::Contract::Capability::Type| Each.Feature.clone(),

		|Each:&crate::Contract::Capability::Type| Each.Tree.clone(),

		|Each:&crate::Contract::Capability::Type| Each.Tokens.len()
	)
}

Registry! {
	Event_Registry,

	Event_Template,

	"Events",

	Lifecycle::Event,

	Known,

	(&'static str, &'static str, &'static str),

	(
		|Each:&crate::Lifecycle::Event::Type| Each.Name.clone(),

		|Each:&crate::Lifecycle::Event::Type| Each.Service.clone(),

		|Each:&crate::Lifecycle::Event::Type| Each.Module.clone()
	)
}

Registry! {
	Condition_Registry,

	Condition_Template,

	"Conditions",

	Contract::Condition,

	None,

	(&'static str, &'static str, &'static str),

	(
		|Each:&crate::Contract::Condition::Type| Each.Kind.clone(),

		|Each:&crate::Contract::Condition::Type| Each.Module.clone(),

		|Each:&crate::Contract::Condition::Type| Each.Expression.clone()
	)
}

Registry! {
	Extension_Registry,

	Extension_Template,

	"Extensions",

	Interface::Extension,

	Known,

	(&'static str, &'static str, &'static str, &'static str),

	(
		|Each:&crate::Interface::Extension::Type| Each.ID.clone(),

		|Each:&crate::Interface::Extension::Type| Each.Directory.clone(),

		|Each:&crate::Interface::Extension::Type| Each.Version.clone(),

		|Each:&crate::Interface::Extension::Type| Each.Publisher.clone()
	)
}

Registry! {
	Keybinding_Registry,

	Keybinding_Template,

	"Keybindings",

	Inventory::Keybinding,

	For,

	(&'static str, &'static str, &'static str, &'static str),

	(
		|Each:&crate::Inventory::Keybinding::Type| Each.Command.clone(),

		|Each:&crate::Inventory::Keybinding::Type| Each.Key.clone(),

		|Each:&crate::Inventory::Keybinding::Type| Each.When.clone(),

		|Each:&crate::Inventory::Keybinding::Type| Each.Platform.clone()
	)
}

Registry! {
	Mined_Registry,

	Mined_Template,

	"Mined",

	Knowledge::Mined,

	Known,

	(&'static str, u64, u64, bool),

	(
		|Each:&crate::Knowledge::Mined::Type| Each.Motif.clone(),

		|Each:&crate::Knowledge::Mined::Type| Each.Count,

		|Each:&crate::Knowledge::Mined::Type| Each.Modules,

		|Each:&crate::Knowledge::Mined::Type| Each.Claimed
	)
}

Registry! {
	Requirement_Registry,

	Requirement_Template,

	"Requirement",

	Projection::Requirement,

	Known,

	(&'static str, &'static str, &'static str, &'static str),

	(
		|Each:&crate::Projection::Requirement::Type| Each.ID.clone(),

		|Each:&crate::Projection::Requirement::Type| Each.Element.clone(),

		|Each:&crate::Projection::Requirement::Type| Each.Gate.clone(),

		|Each:&crate::Projection::Requirement::Type| Each.Status.clone()
	)
}

Registry! {
	Hook_Registry,

	Hook_Template,

	"Hooks",

	Flow::Hook,

	Known,

	(&'static str, &'static str, &'static str, &'static str, &'static str, &'static str, u32),

	(
		|Each:&crate::Flow::Hook::Type| Each.ID.clone(),

		|Each:&crate::Flow::Hook::Type| Each.Module.clone(),

		|Each:&crate::Flow::Hook::Type| Each.Table.clone(),

		|Each:&crate::Flow::Hook::Type| Each.Phase.clone(),

		|Each:&crate::Flow::Hook::Type| Each.Event.clone(),

		|Each:&crate::Flow::Hook::Type| Each.Reducer.clone(),

		|Each:&crate::Flow::Hook::Type| Each.Order
	)
}

Compact_Registry! {
	Consumer_Registry,

	Consumer_Template,

	"Consumers",

	Projection::Consumer,

	(&'static str, &'static str, &'static str, &'static str),

	(
		|Each:&crate::Projection::Consumer::Type| Each.Service.clone(),

		|Each:&crate::Projection::Consumer::Type| Each.Symbol.clone(),

		|Each:&crate::Projection::Consumer::Type| Each.Module.clone(),

		|Each:&crate::Projection::Consumer::Type| Each.Context.clone()
	)
}

Compact_Registry! {
	Schema_Registry,

	Schema_Template,

	"Schemas",

	Contract::Schema,

	(&'static str, &'static str, &'static str, &'static str),

	(
		|Each:&crate::Contract::Schema::Type| Each.Name.clone(),

		|Each:&crate::Contract::Schema::Type| Each.Kind.clone(),

		|Each:&crate::Contract::Schema::Type| Each.Module.clone(),

		|Each:&crate::Contract::Schema::Type| Each.Side.clone()
	)
}

Registry! {
	Composition_Registry,

	Composition_Template,

	"Compositions",

	Contract::Composition,

	Known,

	(&'static str, usize, usize),

	(
		|Each:&crate::Contract::Composition::Type| Each.ID.clone(),

		|Each:&crate::Contract::Composition::Type| Each.Capabilities.len(),

		|Each:&crate::Contract::Composition::Type| Each.Roots.len()
	)
}

Registry! {
	Selection_Registry,

	Selection_Template,

	"Selections",

	Contract::Selection,

	Known,

	(&'static str, &'static str, &'static str),

	(
		|Each:&crate::Contract::Selection::Type| Each.ID.clone(),

		|Each:&crate::Contract::Selection::Type| Each.Composition.clone(),

		|Each:&crate::Contract::Selection::Type| Each.Host.clone()
	)
}

Registry! {
	Rail_Registry,

	Rail_Template,

	"Rails",

	Flow::Rail,

	Known,

	(&'static str, &'static str, u64, &'static str),

	(
		|Each:&crate::Flow::Rail::Type| Each.ID.clone(),

		|Each:&crate::Flow::Rail::Type| Each.State.clone(),

		|Each:&crate::Flow::Rail::Type| Each.Seq,

		|Each:&crate::Flow::Rail::Type| Each.Digest.clone()
	)
}

Registry! {
	Subscription_Registry,

	Subscription_Template,

	"Subscriptions",

	Projection::Subscription,

	Known,

	(&'static str, &'static str, &'static str, &'static str),

	(
		|Each:&crate::Projection::Subscription::Type| Each.ID.clone(),

		|Each:&crate::Projection::Subscription::Type| Each.Rail.clone(),

		|Each:&crate::Projection::Subscription::Type| Each.Consumer.clone(),

		|Each:&crate::Projection::Subscription::Type| Each.Detail.clone()
	)
}

Registry! {
	Connection_Registry,

	Connection_Template,

	"Connections",

	Flow::Connection,

	Known,

	(&'static str, &'static str, &'static str, &'static str, u32),

	(
		|Each:&crate::Flow::Connection::Type| Each.ID.clone(),

		|Each:&crate::Flow::Connection::Type| Each.From.clone(),

		|Each:&crate::Flow::Connection::Type| Each.To.clone(),

		|Each:&crate::Flow::Connection::Type| Each.Kind.clone(),

		|Each:&crate::Flow::Connection::Type| Each.Order
	)
}

Registry! {
	Freeze_Registry,

	Freeze_Template,

	"Freezes",

	Build::Freeze,

	Known,

	(&'static str, &'static str, &'static str, &'static str, &'static str, &'static str, &'static str, &'static str),

	(
		|Each:&crate::Build::Freeze::Type| Each.ID.clone(),

		|Each:&crate::Build::Freeze::Type| Each.Variant.clone(),

		|Each:&crate::Build::Freeze::Type| Each.Kind.clone(),

		|Each:&crate::Build::Freeze::Type| Each.Target.clone(),

		|Each:&crate::Build::Freeze::Type| Each.Key.clone(),

		|Each:&crate::Build::Freeze::Type| Each.Value.clone(),

		|Each:&crate::Build::Freeze::Type| Each.Digest.clone(),

		|Each:&crate::Build::Freeze::Type| Each.Derivation.clone()
	),

	Fragment
}

Registry! {
	Lock_Registry,

	Lock_Template,

	"Locks",

	Build::Lock,

	Known,

	(&'static str, &'static str, u32, &'static str, &'static str),

	(
		|Each:&crate::Build::Lock::Type| Each.ID.clone(),

		|Each:&crate::Build::Lock::Type| Each.Variant.clone(),

		|Each:&crate::Build::Lock::Type| Each.Count,

		|Each:&crate::Build::Lock::Type| Each.Digest.clone(),

		|Each:&crate::Build::Lock::Type| Each.Derivation.clone()
	)
}

Registry! {
	View_Registry,

	View_Template,

	"Views",

	Projection::View,

	Known,

	(&'static str, &'static str, &'static str, usize),

	(
		|Each:&crate::Projection::View::Type| Each.ID.clone(),

		|Each:&crate::Projection::View::Type| Each.Element.clone(),

		|Each:&crate::Projection::View::Type| Each.Output.clone(),

		|Each:&crate::Projection::View::Type| Each.Reads.len()
	)
}

Registry! {
	Concept_Registry,

	Concept_Template,

	"Concepts",

	Knowledge::Concept,

	Known,

	(&'static str, &'static str, &'static str, &'static str, &'static str),

	(
		|Each:&crate::Knowledge::Concept::Type| Each.ID.clone(),

		|Each:&crate::Knowledge::Concept::Type| Each.Title.clone(),

		|Each:&crate::Knowledge::Concept::Type| Each.Family.clone(),

		|Each:&crate::Knowledge::Concept::Type| Each.Source.clone(),

		|Each:&crate::Knowledge::Concept::Type| Each.Status.clone()
	)
}

Registry! {
	Column_Registry,

	Column_Template,

	"Columns",

	Projection::Column,

	Known,

	(&'static str, &'static str, &'static str, &'static str),

	(
		|Each:&crate::Projection::Column::Type| Each.Table.clone(),

		|Each:&crate::Projection::Column::Type| Each.Name.clone(),

		|Each:&crate::Projection::Column::Type| Each.Type.clone(),

		|Each:&crate::Projection::Column::Type| Each.Default.clone()
	)
}

Registry! {
	Filter_Registry,

	Filter_Template,

	"Filters",

	Projection::Filter,

	Known,

	(&'static str, &'static str, &'static str),

	(
		|Each:&crate::Projection::Filter::Type| Each.ID.clone(),

		|Each:&crate::Projection::Filter::Type| Each.Table.clone(),

		|Each:&crate::Projection::Filter::Type| Each.Expr.clone()
	)
}

Registry! {
	Listener_Registry,

	Listener_Template,

	"Listeners",

	Projection::Listener,

	Known,

	(&'static str, &'static str, &'static str, &'static str),

	(
		|Each:&crate::Projection::Listener::Type| Each.ID.clone(),

		|Each:&crate::Projection::Listener::Type| Each.Table.clone(),

		|Each:&crate::Projection::Listener::Type| Each.Where.clone(),

		|Each:&crate::Projection::Listener::Type| Each.View.clone()
	)
}

Registry! {
	Index_Registry,

	Index_Template,

	"Indexes",

	Projection::Index,

	Known,

	(&'static str, &'static str, &'static str, bool),

	(
		|Each:&crate::Projection::Index::Type| Each.Table.clone(),

		|Each:&crate::Projection::Index::Type| Each.Name.clone(),

		|Each:&crate::Projection::Index::Type| Each.Columns.join(","),

		|Each:&crate::Projection::Index::Type| Each.Unique
	)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;
use Cell_Token::EmitCell_Token as _;

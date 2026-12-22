//! # LibraryStore::Model: the projection template every owner uses
//!
//! ## Contract
//!
//! - `Projection!` MUST emit a `Plan` with `Column` templates and render from
//!   the Store rows.
//! - `Check` MUST refuse a missing or stale projection and name both digests.
//! - `Requirement` MUST project the generated `Projection_Current` requirement.
//!
//! ## Limits
//!
//! - Shared projection template only; the generic renderer and file gate live
//!   in `Projective`.
//! - An empty file name or non-deterministic render is refused.

use std::path::Path;

use crate::{Receipt, Requirement};

/// Declare one Model projection from one declaration: the plan (columns and
/// `{Field}` templates) and the render function that reads the rows.
///
/// The plan const lives inside the generated function, so a projection is one
/// invocation instead of a plan const, a render function and a registry entry
/// at three sites. `$Rows` is the store reader (`LibraryStore::X::Read`); `$Title` is
/// the projection title the requirements and the Model file use.
#[macro_export]
macro_rules! Projection {

	(
		$Name:ident,

		$Title:literal,

		$Rows:path,

		[$(($Header:literal, $Template:literal)),+ $(,)?]
		$(, Selection: $Selection:expr)? $(,)?
	) => {
		/// Render this projection from the store rows.
		pub fn $Name(
			Store:&std::path::Path,

			Revision:&str,
		) -> Result<String, String> {
			const PLAN:Projective::Render::Plan = Projective::Render::Plan {
				Element:env!("CARGO_PKG_NAME"),

				Title:$Title,

				Destination:"",

				Selection:"",

				Columns:&[
					$(Projective::Render::Column {
						Header:$Header,
						Template:$Template,
					}),+
				],
			};

			let Rows = $Rows(Store)?;

			let Values:Vec<serde_json::Value> = Rows
				.iter()
				.map(|One| {
					serde_json::to_value(One)
						.map_err(|Each| format!("{Each}"))
				})
				.collect::<Result<Vec<_>, String>>()?
				.into_iter()

				$( .filter($Selection) )?
				.collect();

			Ok(Projective::Render::Table(&PLAN, Revision, &Values))
		}
	};
}

/// Render the VSCode declarations table (ID, Kind, Side, Module:Line).
pub fn Schemas(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Schema::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Kind.clone(),
				Each.Side.clone(),
				format!("{}:{}", Each.Module, Each.Line.unwrap_or(0)),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Schemas",

		Revision,

		&["Id", "Kind", "Side", "Module:Line"],

		&Table,
	)
}

/// Render the host-condition sites (Kind, Expression, Module:Line).
pub fn Conditions(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Condition::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.Kind.clone(),
				Each.Expression.clone(),
				format!("{}:{}", Each.Module, Each.Line.unwrap_or(0)),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Conditions",

		Revision,

		&["Kind", "Expression", "Module:Line"],

		&Table,
	)
}

/// Render one projection from record values and a plan.
pub fn Check(
	Element:&str,

	Title:&str,

	File:&str,

	ElementDir:&Path,

	_Revision:&str,

	Expected:&str,
) -> Requirement::Type {

	let Subject = format!("Element/{Element}/Model/{File}");

	let Digest = Projective::File::Digest_Of(Expected);

	let Status = match Projective::File::Gate(ElementDir, File, Expected) {
		Ok(()) => "Satisfied",

		Err(_) => "Open",
	};

	Requirement::Type {
		Element:Element.to_string(),

		Expected:Digest,

		Gate:String::from("Model::Gate"),

		ID:format!("{Title}.Projection_Current"),

		Predicate:String::from("Projection_Current"),

		Source:format!("plan:{Element}:{Title}"),

		Status:String::from(Status),

		Subject,
	}
}

/// Render the Requirement projection for one owner.
pub fn Requirement(
	Element:&str,

	Revision:&str,

	Rows:&[Requirement::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Subject.clone(),
				Each.Predicate.clone(),
				Each.Status.clone(),
				Each.Gate.clone(),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Requirement",

		Revision,

		&["Id", "Subject", "Predicate", "Status", "Gate"],

		&Table,
	)
}

/// Render the Capability projection.
pub fn Capabilities(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Capability::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Provided_By.clone(),
				Each.Compiled.to_string(),
				Each.Feature.clone(),
				Each.Tokens.join(", "),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Capabilities",

		Revision,

		&["Id", "Provided_By", "Compiled", "Feature", "Tokens"],

		&Table,
	)
}

/// Render the Composition projection.
pub fn Compositions(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Composition::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| vec![Each.ID.clone(), Each.Capabilities.join(", ")])
		.collect();

	Projective::Render::Render(
		Element,

		"Compositions",

		Revision,

		&["Id", "Capabilities"],

		&Table,
	)
}

/// Render the Terminal projection.
pub fn Terminals(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Terminal::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Owner.clone(),
				Each.Kind.clone(),
				Each.Trigger.clone(),
				Each.Code.clone(),
				Each.Cleanup.join(" -> "),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Terminals",

		Revision,

		&["Id", "Owner", "Kind", "Trigger", "Code", "Cleanup"],

		&Table,
	)
}

/// Render the Manifest projection.
pub fn Manifests(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Manifest::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.Composition.clone(),
				Each.Included.join(", "),
				Each.Forbidden.join(", "),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Manifests",

		Revision,

		&["Composition", "Included", "Forbidden"],

		&Table,
	)
}

/// Render the Reducers projection.
pub fn Reducers(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Reducer::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Element.clone(),
				Each.Kind.clone(),
				Each.Reads.join(","),
				Each.Writes.join(","),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Reducers",

		Revision,

		&["Id", "Element", "Kind", "Reads", "Writes"],

		&Table,
	)
}

/// Render the Features projection.
pub fn Features(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Feature::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Element.clone(),
				Each.Capability.clone(),
				Each.Reducer.clone(),
				Each.Macro.clone(),
				if Each.Type.is_empty() {
					String::from("hole")
				} else {
					Each.Type.clone()
				},
				Each.Rails.join(","),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Features",

		Revision,

		&["Id", "Element", "Capability", "Reducer", "Macro", "Type", "Rails"],

		&Table,
	)
}

/// Render the Reduction journal projection.
pub fn Reductions(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Reduction::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.Reducer.clone(),
				Each.Seq.to_string(),
				Each.Output_Digest.clone(),
				Each.Touches.join(", "),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Reductions",

		Revision,

		&["Reducer", "Seq", "Output_Digest", "Touches"],

		&Table,
	)
}

/// Render the Key projection.
pub fn Key(Element:&str, Revision:&str, Rows:&[crate::Key::Type]) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![Each.Family.clone(), Each.ID.clone(), Each.Source.clone()]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Key",

		Revision,

		&["Family", "Id", "Source"],

		&Table,
	)
}

/// Render the Checks projection.
pub fn Checks(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Check::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Subject.clone(),
				Each.Severity.clone(),
				Each.Message.clone(),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Checks",

		Revision,

		&["Id", "Subject", "Severity", "Message"],

		&Table,
	)
}

/// Render the Diagnostics projection.
pub fn Diagnostics(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Check::Diagnostic],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.Check.clone(),
				Each.Subject.clone(),
				Each.Severity.clone(),
				Each.Message.clone(),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Diagnostics",

		Revision,

		&["Check", "Subject", "Severity", "Message"],

		&Table,
	)
}

/// Render the Rail projection.
pub fn Rails(Element:&str, Revision:&str, Rows:&[crate::Rail::Type]) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.State.clone(),
				Each.Seq.to_string(),
				Each.Digest.clone(),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Rails",

		Revision,

		&["Id", "State", "Seq", "Digest"],

		&Table,
	)
}

/// Render the Touch journal projection.
pub fn Touches(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Rail::Touch],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.Rail.clone(),
				Each.By.clone(),
				Each.Event.clone(),
				Each.State.clone(),
				Each.Seq.to_string(),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Touches",

		Revision,

		&["Rail", "By", "Event", "State", "Seq"],

		&Table,
	)
}

/// Render the Subscription projection.
pub fn Subscriptions(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Subscription::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Rail.clone(),
				Each.Consumer.clone(),
				Each.Detail.clone(),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Subscriptions",

		Revision,

		&["Id", "Rail", "Consumer", "Detail"],

		&Table,
	)
}

/// Render the Selection projection.
pub fn Selections(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Selection::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![Each.ID.clone(), Each.Composition.clone(), Each.Host.clone()]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Selections",

		Revision,

		&["Id", "Composition", "Host"],

		&Table,
	)
}

/// Render the Service projection.
pub fn Services(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Service::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Symbol.clone(),
				Each.Side.clone(),
				format!("{}:{}", Each.Module, Each.Line.unwrap_or(0)),
				Each.Dependents.to_string(),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Services",

		Revision,

		&["Id", "Symbol", "Side", "Module:Line", "Dependents"],

		&Table,
	)
}

/// Render the Channel projection.
pub fn Channels(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Channel::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Service.clone(),
				Each.Side.clone(),
				format!("{}:{}", Each.Module, Each.Line.unwrap_or(0)),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Channels",

		Revision,

		&["Id", "Service", "Side", "Module:Line"],

		&Table,
	)
}

/// Render the Proxy projection.
pub fn Proxies(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Proxy::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Interface.clone(),
				Each.Side.clone(),
				format!("{}:{}", Each.Module, Each.Line.unwrap_or(0)),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Proxies",

		Revision,

		&["Id", "Interface", "Side", "Module:Line"],

		&Table,
	)
}

/// Render the Route projection: command id, handler, owner, capability, state.
pub fn Routes(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Route::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.Command.clone(),
				Each.Handler.clone(),
				Each.Owner.clone(),
				Each.Capability.clone(),
				Each.State.clone(),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Routes",

		Revision,

		&["Command", "Handler", "Owner", "Capability", "State"],

		&Table,
	)
}

/// Render the Machine transitions projection.
pub fn Machines(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Machine::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.Machine.clone(),
				Each.From.clone(),
				Each.Event.clone(),
				Each.To.clone(),
				Each.Guard.clone(),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Machines",

		Revision,

		&["Machine", "From", "Event", "To", "Guard"],

		&Table,
	)
}

/// Render the States projection: each machine's states and which are terminal.
pub fn States(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Machine::Type],
) -> String {

	let mut Names:Vec<String> =
		Rows.iter().map(|Each| Each.Machine.clone()).collect();

	Names.sort();

	Names.dedup();

	let mut Table:Vec<Vec<String>> = Vec::new();

	for Machine in Names {
		let States = crate::Machine::States::Fn(Rows, &Machine);

		let Count = Rows.iter().filter(|Each| Each.Machine == Machine).count();

		for State in States {
			let Has_Out = Rows
				.iter()
				.any(|Each| Each.Machine == Machine && Each.From == State);

			let Kind = if Has_Out { "state" } else { "terminal" };

			Table.push(vec![
				Machine.clone(),

				State,

				Kind.to_string(),

				Count.to_string(),
			]);
		}
	}

	Projective::Render::Render(
		Element,

		"States",

		Revision,

		&["Machine", "State", "Kind", "Transition"],

		&Table,
	)
}

/// Render the Change journal projection (one row per landed edit).
pub fn Changes(
	Element:&str,

	Revision:&str,

	Rows:&[crate::Change::Type],
) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.After.chars().take(12).collect::<String>(),
				Each.Path.clone(),
				Each.Predicate.clone(),
				Each.Verdict.clone(),
				Each.Gate.clone(),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Changes",

		Revision,

		&["Id", "Subject", "Predicate", "Status", "Gate"],

		&Table,
	)
}

/// Render the Receipts projection for one owner.
pub fn Receipts(Element:&str, Revision:&str, Rows:&[Receipt::Type]) -> String {

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.ID.clone(),
				Each.Rule.clone(),
				Each.Revision.clone(),
				Each.Output.clone(),
				Each.Gate.clone(),
				Each.Verdict.clone(),
			]
		})
		.collect();

	Projective::Render::Render(
		Element,

		"Receipts",

		Revision,

		&["Id", "Rule", "Revision", "Output", "Gate", "Verdict"],

		&Table,
	)
}

/// Render the Replay projection: the state digest and the inputs it came from.
pub fn Replay(
	Element:&str,

	Revision:&str,

	State:&crate::Replay::State,
) -> String {

	let Rows:Vec<Vec<String>> = State
		.Inputs
		.iter()
		.map(|(Name, Digest)| vec![Name.clone(), Digest.clone()])
		.collect();

	let Table = Projective::Render::Render(
		Element,

		"Replay",

		Revision,

		&["Input", "Digest"],

		&Rows,
	);

	format!("{Table}\nstate digest: `{}`\n", State.Digest)
}

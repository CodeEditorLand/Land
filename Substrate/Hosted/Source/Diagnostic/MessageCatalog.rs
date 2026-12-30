//! # Hosted::Diagnostic::MessageCatalog: one generated message row per diagnostic and error code
//!
//! ## Contract
//!
//! - `Rows()` is the one generated message catalog: every
//!   `Hosted::Diagnostic::Code` row (severity from `Code::Default_Severity`)
//!   followed by every `Hosted::ErrorTaxonomy::ENTRIES` row. Each row carries
//!   `Family`, stable `Code`, `Variant`, `Severity`, `Default_Template`,
//!   `Fields` (name, kind, required), `NLS_Key`, `Telemetry` and `Log`
//!   projections.
//! - Diagnostic default templates and field schemas are authored once in
//!   `Define_Message_Catalog!` below; code text and severity are never repeated
//!   here. Error rows derive template and fields from the authored
//!   `Hosted::ErrorTaxonomy::ENTRIES` table, so there is no second error table.
//! - `NLS_Key` is `diagnostic.<code>` for diagnostic rows and `error.<code>`
//!   for error rows. `Telemetry` maps Warn/Error rows to the authored
//!   `land:{tier}:error` event with `error_tag = code` and `error_message =
//!   rendered message`; Debug/Info rows are not telemetry-emitted and carry an
//!   empty event. `Log` maps every row to the structured log event `code`, its
//!   severity and its legacy tag.
//! - `Render(Code, Values)` and `Render_Diagnostic(Code, Values)` fill
//!   `{Placeholder}` names through `Hosted::ErrorTaxonomy::Render_Template`;
//!   unknown placeholders stay verbatim and an unknown code renders as the code
//!   itself. `Code` gains `Default_Template`, `Field_Schema`, `NLS_Key`,
//!   `Telemetry`, `Log` and `Render_Default` accessors.
//! - `Render_TypeScript_Additions()` renders the catalog and formatter section
//!   appended to the checked-in
//!   `Element/Common/TypeScript/Function/DiagnosticRegistry.ts` by
//!   `Hosted::Diagnostic::CodeRegistry::Render_TypeScript()`; the catalog rows
//!   read their templates from the compact `DiagnosticDefaultTemplate` map
//!   emitted in `DiagnosticRegistry/Constants.ts` by
//!   `Hosted::Diagnostic::CodeRegistry::Render_TypeScript_Constants()`, so no
//!   template is duplicated.
//!
//! ## Limits
//!
//! - Process-local and pure: no I/O, clock or serialization crate.
//! - Field `Required` is derived from placeholder presence in the default
//!   template; fields declared for call-site metadata but absent from the
//!   template stay optional.
//! - Error field kinds are strings; the error taxonomy templates only
//!   interpolate textual placeholders.

/// Family of one message catalog row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
	Diagnostic,

	Error,
}

impl Family {
	/// Canonical lowercase family word shared with the TypeScript projection.
	pub fn As_Str(self) -> &'static str {
		match self {
			Family::Diagnostic => "diagnostic",

			Family::Error => "error",
		}
	}
}

/// Declared value kind of one catalog field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field_Kind {
	String,

	Integer,

	Boolean,
}

impl Field_Kind {
	/// Canonical lowercase kind word shared with the TypeScript projection.
	pub fn As_Str(self) -> &'static str {
		match self {
			Field_Kind::String => "string",

			Field_Kind::Integer => "integer",

			Field_Kind::Boolean => "boolean",
		}
	}
}

/// One declared field of a default message template.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field_Definition {
	pub Name:&'static str,

	pub Kind:Field_Kind,

	pub Required:bool,
}

/// Telemetry projection of one catalog row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Telemetry_Projection {
	pub Event:&'static str,

	pub Tag:&'static str,

	pub Tag_Property:&'static str,

	pub Message_Property:&'static str,
}

/// Structured log projection of one catalog row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Log_Projection {
	pub Event:&'static str,

	pub Level:super::Severity,

	pub Tag:&'static str,
}

/// One generated message catalog row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
	pub Code:&'static str,

	pub Variant:&'static str,

	pub Family:Family,

	pub Severity:super::Severity,

	pub Default_Template:&'static str,

	pub Fields:Vec<Field_Definition>,

	pub NLS_Key:String,

	pub Telemetry:Telemetry_Projection,

	pub Log:Log_Projection,
}

/// One authored diagnostic message row before projection.
pub struct Diagnostic_Row {
	pub Code:super::Code,

	pub Variant:&'static str,

	pub Template:&'static str,

	pub Fields:&'static [Field_Definition],
}

const fn Field(Name:&'static str, Kind:Field_Kind) -> Field_Definition {
	Field_Definition { Name, Kind, Required:false }
}

/// Expand the authored diagnostic message rows into `DIAGNOSTIC_MESSAGE_ROWS`.
macro_rules! Define_Message_Catalog {

	($( $Variant:ident => $Template:literal, [ $( ($Name:literal, $Kind:ident) ),* $(,)? ] ; )+) => {
		/// Authored diagnostic message rows: default template and declared
		/// fields per `Code`, in registry order.
		pub const DIAGNOSTIC_MESSAGE_ROWS:&[Diagnostic_Row] = &[
			$(
				Diagnostic_Row {
					Code: super::Code::$Variant,

					Variant: stringify!($Variant),

					Template: $Template,

					Fields: &[ $( Field($Name, Field_Kind::$Kind), )* ],
				},
			)+
		];
	};
}

Define_Message_Catalog! {
	BridgeDiagnosticDeliveryFailed => "SkyBridge could not deliver a diagnostic line to Mountain: {Error}", [("Error", String), ("Tag", String)];

	BridgeHandlerFailed => "A SkyBridge channel handler threw: {FailureName} ({Source})", [("FailureName", String), ("Source", String)];

	BridgeListenerRegisterFailed => "A SkyBridge channel listener could not be registered", [];

	BridgeReplayEventsFailed => "SkyBridge replay-events invocation failed: {Error}", [("Error", String)];

	BridgeServiceCallFailed => "A Sky bridge installer could not complete a workbench service call: {FailureName} ({Source})", [("FailureName", String), ("Source", String)];

	ProgressResolveServiceFailed => "Sky progress could not read the workbench Progress service: {FailureName} ({Source})", [("FailureName", String), ("Policy", String), ("Source", String)];

	ProgressWithProgressFailed => "Sky progress withProgress threw or rejected: {FailureName} ({Source})", [("FailureName", String), ("Policy", String), ("Source", String)];

	ProgressReportPendingFailed => "Sky progress could not replay a pending progress update: {FailureName} ({Source})", [("FailureName", String), ("Policy", String), ("Source", String)];

	ProgressReportUpdateFailed => "Sky progress could not report a progress update: {FailureName} ({Source})", [("FailureName", String), ("Policy", String), ("Source", String)];

	ProgressNotifyCancelFailed => "Sky progress could not deliver the cancellation notification: {FailureName} ({Source})", [("FailureName", String), ("Policy", String), ("Source", String)];

	MistMalformedReply => "[MistWS] malformed reply dropped", [("ID", String), ("Method", String), ("Preview", String)];

	MistMalformedReplySuppressed => "[MistWS] suppressed {Suppressed} malformed reply warning(s)", [("Suppressed", Integer)];

	MistInvokeDisconnected => "[MistWS] invoke dropped: not connected", [("method", String)];

	MistRequestTimeout => "[MistWS] RPC timed out", [("id", Integer), ("method", String), ("timeoutMs", Integer)];

	WindCancelFailed => "Wind could not deliver a Cancel envelope for a rejected request: {FailureName} ({Source})", [("Channel", String), ("FailureName", String), ("Source", String)];

	CocoonBridgeRequestFailed => "Cocoon could not complete a bridged request: {Error} ({Source})", [("ChannelID", Integer), ("Error", String), ("Source", String)];

	MountainIPCDispatchFailed => "Mountain IPC dispatch failed", [];

	MountainLifecycleStartupFailed => "Mountain runtime startup failed", [];

	MountainLifecycleShutdownFailed => "Mountain runtime shutdown failed", [];

	MountainSkyEmitDelivered => "Mountain delivered a renderer event on a sky:// channel: {channel} bytes={bytes}", [("bytes", Integer), ("channel", String)];

	MountainSkyEmitDeliveryFailed => "Mountain failed to emit a renderer event on a sky:// channel: {channel} bytes={bytes} error={error}", [("bytes", Integer), ("channel", String), ("error", String), ("target", String)];

	MountainStatusBarUnknownSuffix => "Mountain received a statusBar notification with an unknown suffix: {method} {suffix}", [("method", String), ("suffix", String)];

	MountainWebviewUnknownSuffix => "Mountain received a webview lifecycle notification with an unknown suffix: {method} {suffix}", [("method", String), ("suffix", String)];

	MountainCommandProgress => "Mountain native command progress trace: {command} {stage}", [("command", String), ("itemHandle", String), ("stage", String), ("viewID", String)];

	MountainCommandSaveDocumentWillSaveFailed => "document.willSave notification timed out or failed before Save Document continued: {command} {stage}", [("command", String), ("error", String), ("outcome", String), ("stage", String), ("timeoutMs", Integer)];

	MountainCommandSaveDocumentSaveRequestFailed => "Sky did not answer sky://workspace/save so Save Document fell back to the input URI: {command} {request}", [("command", String), ("error", String), ("request", String)];

	MountainCommandSaveDocumentAcceptModelSavedNotifyFailed => "$acceptModelSaved notification failed after Save Document: {command} {notification}", [("command", String), ("error", String), ("notification", String)];

	MountainCommandTreeViewRevealFailed => "The native RevealTreeViewItem command failed: {command} {viewID}", [("command", String), ("error", String), ("viewID", String)];

	MountainCommandTreeViewRefreshFailed => "The native RefreshTreeView command failed: {command} {viewID}", [("command", String), ("error", String), ("viewID", String)];

	MountainLifecycleStartupTrace => "Mountain startup progress trace: {step}", [("step", String)];

	MountainLifecycleStatusReporterRegisterFailed => "Mountain could not register the lifecycle status reporter: {component} ({error})", [("component", String), ("error", String)];

	MountainLifecycleAdvancedFeaturesRegisterFailed => "Mountain could not register lifecycle advanced features: {component} ({error})", [("component", String), ("error", String)];

	MountainLifecycleWindSyncRegisterFailed => "Mountain could not register Wind advanced sync: {component} ({error})", [("component", String), ("error", String)];

	MountainLifecycleWindShimsSkipped => "Mountain skipped Wind shims for a route that does not use them: {route} {workbench}", [("route", String), ("workbench", String)];

	MountainLifecycleTrayEnableFailed => "Mountain could not enable the system tray: {component} ({error})", [("component", String), ("error", String)];

	MountainLifecycleCommandRegisterFailed => "Mountain could not register native commands: {component} ({error})", [("component", String), ("error", String)];

	MountainLifecycleIPCServerRegisterFailed => "Mountain could not register the Mountain IPC server: {component} ({error})", [("component", String), ("error", String)];

	MountainChannelFrameEmitFailed => "Mountain failed to emit a server-pushed channel frame: {event} ({error})", [("error", String), ("event", String)];

	MountainDiagnosticLogMessage => "A plain webview diagnostic line was forwarded to Mountain: {tag} {extras}", [("extras", String), ("tag", String)];

	MountainDiagnosticLogWarning => "A webview warning line was forwarded to Mountain: {tag} {extras}", [("extras", String), ("tag", String)];

	MountainDiagnosticLogError => "A webview error line was forwarded to Mountain: {tag} {extras}", [("extras", String), ("tag", String)];

	MountainNotebookCloseEffectFailed => "Mountain failed to run the notebook close effect for sky:notebook:closed: {method} ({error})", [("error", String), ("method", String)];

	MountainIPCRequestFallback => "Mountain IPC request fell back after a renderer failure", [];

	MountainFileWatcherWarning => "Mountain file watcher dropped or failed to forward a filesystem event", [];

	AuthorizationAllowed => "Authorization policy allowed an action: {decision} ({reason})", [("decision", String), ("detail", String), ("reason", String), ("requirements", String)];

	AuthorizationRefused => "Authorization policy prompted or denied an action: {decision} ({reason}) {detail}", [("decision", String), ("detail", String), ("reason", String), ("requirements", String)];
}

/// Stable NLS key for one diagnostic code.
pub fn Diagnostic_NLS_Key(Code:&str) -> String { format!("diagnostic.{Code}") }

fn Template_Contains(Template:&str, Name:&str) -> bool {
	Template.contains(&format!("{{{Name}}}"))
}

fn Convert_Severity(
	Severity:crate::ErrorTaxonomy::Severity,
) -> super::Severity {
	match Severity {
		crate::ErrorTaxonomy::Severity::Debug => super::Severity::Debug,

		crate::ErrorTaxonomy::Severity::Info => super::Severity::Info,

		crate::ErrorTaxonomy::Severity::Warn => super::Severity::Warn,

		crate::ErrorTaxonomy::Severity::Error => super::Severity::Error,
	}
}

fn Telemetry_For(
	Code:&'static str,

	Severity:super::Severity,
) -> Telemetry_Projection {
	Telemetry_Projection {
		Event:match Severity {
			super::Severity::Warn | super::Severity::Error => {
				crate::ErrorTaxonomy::TELEMETRY_ERROR_EVENT
			},

			_ => "",
		},

		Tag:Code,

		Tag_Property:"error_tag",

		Message_Property:"error_message",
	}
}

fn Log_For(Code:&'static str, Severity:super::Severity) -> Log_Projection {
	Log_Projection {
		Event:Code,

		Level:Severity,

		Tag:crate::ErrorTaxonomy::Log_Tag(Code),
	}
}

/// Generated message catalog rows for every diagnostic code.
pub fn Diagnostic_Rows() -> Vec<Row> {
	DIAGNOSTIC_MESSAGE_ROWS
		.iter()
		.map(|Each| {
			let Text = Each.Code.As_Str();

			let Severity = Each.Code.Default_Severity();

			let Fields = Each
				.Fields
				.iter()
				.map(|Field| {
					Field_Definition {
						Required:Template_Contains(Each.Template, Field.Name),

						..*Field
					}
				})
				.collect();

			Row {
				Code:Text,

				Variant:Each.Variant,

				Family:Family::Diagnostic,

				Severity,

				Default_Template:Each.Template,

				Fields,

				NLS_Key:Diagnostic_NLS_Key(Text),

				Telemetry:Telemetry_For(Text, Severity),

				Log:Log_For(Text, Severity),
			}
		})
		.collect()
}

/// Generated message catalog rows for every error code.
pub fn Error_Rows() -> Vec<Row> {
	crate::ErrorTaxonomy::ENTRIES
		.iter()
		.map(|Entry| {
			let Severity = Convert_Severity(Entry.Severity);

			let Fields = crate::ErrorTaxonomy::Field_Names(Entry)
				.into_iter()
				.map(|Name| {
					Field_Definition {
						Name,

						Kind:Field_Kind::String,

						Required:crate::ErrorTaxonomy::Field_Required(
							Entry.Message,
							Name,
						),
					}
				})
				.collect();

			Row {
				Code:Entry.Code,

				Variant:Entry.Variant,

				Family:Family::Error,

				Severity,

				Default_Template:Entry.Message,

				Fields,

				NLS_Key:crate::ErrorTaxonomy::NLS_Key(Entry.Code),

				Telemetry:Telemetry_For(Entry.Code, Severity),

				Log:Log_For(Entry.Code, Severity),
			}
		})
		.collect()
}

/// Every generated message catalog row: diagnostic rows then error rows.
pub fn Rows() -> Vec<Row> {
	let mut All = Diagnostic_Rows();

	All.extend(Error_Rows());

	All
}

/// Find one catalog row by stable code.
pub fn Find(Code:&str) -> Option<Row> {
	Rows().into_iter().find(|Row| Row.Code == Code)
}

/// Render one code's default template with `{Placeholder}` values; an unknown
/// code renders as the code itself.
pub fn Render(Code:&str, Values:&[(&str, &str)]) -> String {
	match Find(Code) {
		Some(Row) => {
			crate::ErrorTaxonomy::Render_Template(Row.Default_Template, Values)
		},

		None => Code.to_string(),
	}
}

/// Render one diagnostic code's default template.
pub fn Render_Diagnostic(Code:super::Code, Values:&[(&str, &str)]) -> String {
	Code.Render_Default(Values)
}

impl super::Code {
	/// Generated catalog row for this diagnostic code.
	pub fn Message_Row(self) -> Row {
		let Text = self.As_Str();

		Rows()
			.into_iter()
			.find(|Row| Row.Code == Text)
			.expect("every diagnostic code has a message catalog row")
	}

	/// Default message template for this diagnostic code.
	pub fn Default_Template(self) -> &'static str {
		DIAGNOSTIC_MESSAGE_ROWS
			.iter()
			.find(|Row| Row.Code == self)
			.map(|Row| Row.Template)
			.expect("every diagnostic code has a message catalog row")
	}

	/// Field schema for this diagnostic code.
	pub fn Field_Schema(self) -> Vec<Field_Definition> {
		self.Message_Row().Fields
	}

	/// Stable NLS key for this diagnostic code.
	pub fn NLS_Key(self) -> String { Diagnostic_NLS_Key(self.As_Str()) }

	/// Telemetry projection for this diagnostic code.
	pub fn Telemetry(self) -> Telemetry_Projection {
		Telemetry_For(self.As_Str(), self.Default_Severity())
	}

	/// Structured log projection for this diagnostic code.
	pub fn Log(self) -> Log_Projection {
		Log_For(self.As_Str(), self.Default_Severity())
	}

	/// Render this diagnostic code's default template.
	pub fn Render_Default(self, Values:&[(&str, &str)]) -> String {
		crate::ErrorTaxonomy::Render_Template(self.Default_Template(), Values)
	}
}

/// Render the message-catalog and formatter section appended to
/// `DiagnosticRegistry.ts`.
pub fn Render_TypeScript_Additions() -> String {
	let mut Out = String::new();

	Out.push_str(TYPESCRIPT_CATALOG_TYPES);

	Out.push_str("const DiagnosticMessageFieldKinds: readonly MessageFieldKind[] = [\"string\", \"integer\", \"boolean\"];\n\n");

	Out.push_str("const DecodeDiagnosticMessageField = ([Name, Kind, Required]: readonly [string, 0 | 1 | 2, boolean]): MessageFieldDescriptor => ({ Name, Kind: DiagnosticMessageFieldKinds[Kind]!, Required });\n\n");

	Out.push_str("const DiagnosticMessageDefinitionRows: readonly (readonly [string, readonly (readonly [string, 0 | 1 | 2, boolean])[]])[] = [\n");

	for Row in Diagnostic_Rows() {
		Out.push_str(&format!(
			"\t[{}, [",
			crate::ErrorTaxonomy::TS_String(Row.Code)
		));

		for (Index, Field) in Row.Fields.iter().enumerate() {
			if Index > 0 {
				Out.push_str(", ");
			}

			let Kind = match Field.Kind.As_Str() {
				"string" => 0,

				"integer" => 1,

				_ => 2,
			};

			Out.push_str(&format!(
				"[{}, {Kind}, {}]",
				crate::ErrorTaxonomy::TS_String(Field.Name),
				Field.Required
			));
		}

		Out.push_str("]],\n");
	}

	Out.push_str("];\n\n");

	Out.push_str("/** Generated diagnostic message definitions, keyed by stable code. */\n");

	Out.push_str("export const DiagnosticMessageDefinitions: Readonly<Record<string, DiagnosticMessageDefinition>> = Object.fromEntries(\n");

	Out.push_str("\tDiagnosticMessageDefinitionRows.map(([Code, Fields]): [string, DiagnosticMessageDefinition] => [\n");

	Out.push_str("\t\tCode,\n");

	Out.push_str("\t\t{ DefaultTemplate: DiagnosticDefaultTemplate[Code as keyof typeof DiagnosticDefaultTemplate], Fields: Fields.map(DecodeDiagnosticMessageField) },\n");

	Out.push_str("\t]),\n");

	Out.push_str(");\n\n");

	Out.push_str(TYPESCRIPT_CATALOG_FUNCTIONS);

	Out
}

const TYPESCRIPT_CATALOG_TYPES:&str = r#"/**
 * One declared field of a diagnostic or error message template.
 */
export type MessageFieldKind = "string" | "integer" | "boolean";

export interface MessageFieldDescriptor {
	readonly Name: string;
	readonly Kind: MessageFieldKind;
	readonly Required: boolean;
}

export interface MessageTelemetryProjection {
	readonly Event: string;
	readonly Tag: string;
	readonly TagProperty: "error_tag";
	readonly MessageProperty: "error_message";
}

export interface MessageLogProjection {
	readonly Event: string;
	readonly Level: DiagnosticSeverity;
	readonly Tag: string;
}

export interface MessageCatalogRow {
	readonly Code: string;
	readonly Variant: string;
	readonly Family: "diagnostic" | "error";
	readonly Severity: DiagnosticSeverity;
	readonly DefaultTemplate: string;
	readonly Fields: readonly MessageFieldDescriptor[];
	readonly NLSKey: string;
	readonly Telemetry: MessageTelemetryProjection;
	readonly Log: MessageLogProjection;
}

export interface DiagnosticMessageDefinition {
	readonly DefaultTemplate: string;
	readonly Fields: readonly MessageFieldDescriptor[];
}

"#;

const TYPESCRIPT_CATALOG_FUNCTIONS:&str = r#"const VariantByCode: Record<string, string> = {};
for (const [Variant, Code] of Object.entries(DiagnosticEvent)) {
	VariantByCode[Code] = Variant;
}

function BuildDiagnosticMessageCatalog(): Record<string, MessageCatalogRow> {
	const Rows: Record<string, MessageCatalogRow> = {};
	for (const [Code, Definition] of Object.entries(DiagnosticMessageDefinitions)) {
		const Severity: DiagnosticSeverity = DiagnosticEventRegistry[Code as DiagnosticEventCode]?.Severity ?? "info";
		const Event = Severity === "warn" || Severity === "error" ? "land:{tier}:error" : "";
		Rows[Code] = {
			Code,
			Variant: VariantByCode[Code] ?? Code,
			Family: "diagnostic",
			Severity,
			DefaultTemplate: Definition.DefaultTemplate,
			Fields: Definition.Fields,
			NLSKey: `diagnostic.${Code}`,
			Telemetry: { Event, Tag: Code, TagProperty: "error_tag", MessageProperty: "error_message" },
			Log: { Event: Code, Level: Severity, Tag: MessageLogTag(Code) },
		};
	}
	return Rows;
}

/** Generated message catalog rows for every diagnostic code. */
export const DiagnosticMessageCatalog: Readonly<Record<string, MessageCatalogRow>> = Object.freeze(BuildDiagnosticMessageCatalog());

const ErrorMessageCatalog: Record<string, MessageCatalogRow> = {};
for (const Row of BuildErrorMessageCatalog()) {
	ErrorMessageCatalog[Row.Code] = Row;
}

/** Generated message catalog rows for every diagnostic and error code. */
export const MessageCatalog: Readonly<Record<string, MessageCatalogRow>> = Object.freeze({ ...DiagnosticMessageCatalog, ...ErrorMessageCatalog });

/** Every generated message catalog code, in catalog order. */
export const MessageCatalogCodes: readonly string[] = Object.freeze(Object.keys(MessageCatalog));

export function FindMessageCatalog(Code: string): MessageCatalogRow | undefined {
	return Object.hasOwn(MessageCatalog, Code) ? MessageCatalog[Code] : undefined;
}

export function RenderMessageCatalog(Code: string, Values: Readonly<Record<string, string | number | boolean>> = {}): string {
	const Row = FindMessageCatalog(Code);
	return Row === undefined ? Code : RenderMessageTemplate(Row.DefaultTemplate, Values);
}

export function DiagnosticNLSKey(Code: string): string {
	return DiagnosticMessageCatalog[Code]?.NLSKey ?? `diagnostic.${Code}`;
}

export function ProjectDiagnosticTelemetry(Code: string, Message: string): { readonly event: string; readonly error_tag: string; readonly error_message: string } | undefined {
	const Row = MessageCatalog[Code];
	if (Row === undefined || Row.Telemetry.Event.length === 0) return undefined;
	return { event: Row.Telemetry.Event, error_tag: Row.Telemetry.Tag, error_message: Message };
}

export function ProjectDiagnosticLog(Code: string): MessageLogProjection | undefined {
	return MessageCatalog[Code]?.Log;
}
"#;

#[cfg(test)]
mod Test {
	use super::{super::Code, *};

	#[test]
	fn Catalog_Covers_Every_Diagnostic_And_Error_Code_Exactly_Once() {
		let All = Rows();

		assert_eq!(
			All.len(),
			Code::All.len() + crate::ErrorTaxonomy::ENTRIES.len()
		);

		let mut Seen:Vec<&str> = Vec::new();

		for &Entry in Code::All {
			let Text = Entry.As_Str();

			assert!(!Seen.contains(&Text), "duplicate {}", Text);

			Seen.push(Text);

			let Row = Find(Text).expect("diagnostic row");

			assert_eq!(Row.Family, Family::Diagnostic);

			assert_eq!(Row.Severity, Entry.Default_Severity());

			let Variant = format!("{:?}", Entry);

			assert_eq!(Row.Variant, Variant.as_str());
		}

		for Entry in crate::ErrorTaxonomy::ENTRIES {
			assert!(!Seen.contains(&Entry.Code), "duplicate {}", Entry.Code);

			Seen.push(Entry.Code);

			let Row = Find(Entry.Code).expect("error row");

			assert_eq!(Row.Family, Family::Error);

			assert_eq!(Row.Default_Template, Entry.Message);
		}
	}

	#[test]
	fn NLS_Keys_Are_Unique_And_Family_Prefixed() {
		let mut Keys:Vec<String> = Vec::new();

		for Row in Rows() {
			assert!(!Row.NLS_Key.is_empty());

			assert!(!Keys.contains(&Row.NLS_Key), "duplicate {}", Row.NLS_Key);

			match Row.Family {
				Family::Diagnostic => {
					assert_eq!(Row.NLS_Key, format!("diagnostic.{}", Row.Code))
				},

				Family::Error => {
					assert_eq!(Row.NLS_Key, format!("error.{}", Row.Code))
				},
			}

			Keys.push(Row.NLS_Key);
		}
	}

	#[test]
	fn Templates_Only_Reference_Declared_Fields() {
		for Row in Rows() {
			assert!(!Row.Default_Template.is_empty(), "{}", Row.Code);

			let Names:Vec<&str> =
				Row.Fields.iter().map(|Field| Field.Name).collect();

			for Placeholder in crate::ErrorTaxonomy::Template_Placeholders(
				Row.Default_Template,
			) {
				assert!(
					Names.contains(&Placeholder),
					"{} uses undeclared {{{}}}",
					Row.Code,
					Placeholder
				);
			}

			for Field in &Row.Fields {
				assert!(
					Field.Required
						== Row
							.Default_Template
							.contains(&format!("{{{}}}", Field.Name)),
					"{} required mismatch for {}",
					Row.Code,
					Field.Name
				);
			}
		}
	}

	#[test]
	fn Render_Fills_Declared_Placeholders_And_Leaves_Unknown_Verbatim() {
		assert_eq!(
			Render(
				"sky.bridge.handler-failed",
				&[("FailureName", "TypeError"), ("Source", "Notification.ts")]
			),
			"A SkyBridge channel handler threw: TypeError (Notification.ts)"
		);

		assert_eq!(
			Render("common.filesystem.not-found", &[("Path", "/tmp/a")]),
			"Resource not found: /tmp/a"
		);

		assert_eq!(
			Render("common.filesystem.not-found", &[]),
			"Resource not found: {Path}"
		);

		assert_eq!(Render("unknown.code", &[]), "unknown.code");

		assert_eq!(
			Code::MistRequestTimeout.Render_Default(&[]),
			"[MistWS] RPC timed out"
		);

		assert_eq!(
			Code::MistMalformedReplySuppressed
				.Render_Default(&[("Suppressed", "3")]),
			"[MistWS] suppressed 3 malformed reply warning(s)"
		);
	}

	#[test]
	fn Telemetry_And_Log_Projections_Are_Derived_From_Code_And_Severity() {
		let Row = Find("wind.mist.request-timeout").unwrap();

		assert_eq!(Row.Telemetry.Event, "land:{tier}:error");

		assert_eq!(Row.Telemetry.Tag, "wind.mist.request-timeout");

		assert_eq!(Row.Telemetry.Tag_Property, "error_tag");

		assert_eq!(Row.Telemetry.Message_Property, "error_message");

		assert_eq!(Row.Log.Event, "wind.mist.request-timeout");

		assert_eq!(Row.Log.Level, super::super::Severity::Warn);

		assert_eq!(Row.Log.Tag, "wind");

		let Mountain = Find("mountain.sky-emit.delivery-failed").unwrap();

		assert_eq!(Mountain.Log.Tag, "sky-emit");

		let Debug = Find("mountain.sky-emit.delivered").unwrap();

		assert_eq!(Debug.Telemetry.Event, "");

		let Error = Find("common.filesystem.io").unwrap();

		assert_eq!(Error.Telemetry.Event, "land:{tier}:error");

		assert_eq!(Error.Log.Tag, "common");

		assert_eq!(Code::MountainSkyEmitDeliveryFailed.Log().Tag, "sky-emit");
	}

	#[test]
	fn TypeScript_Additions_List_Every_Diagnostic_Row() {
		let Additions = Render_TypeScript_Additions();

		let Constants =
			super::super::CodeRegistry::Render_TypeScript_Constants();

		assert!(Additions.contains("export const MessageCatalog"));

		assert!(!Additions.contains("export function RenderDiagnosticMessage"));

		assert!(Constants.contains("export function RenderDiagnosticMessage"));

		assert!(Constants.contains(
			"export const DiagnosticDefaultTemplate: Readonly<Record<DiagnosticEventCode, string>> = Object.fromEntries("
		));

		assert!(Additions.contains(
			"const DiagnosticMessageFieldKinds: readonly MessageFieldKind[] = [\"string\", \"integer\", \"boolean\"];"
		));

		assert!(Additions.contains("const DiagnosticMessageDefinitionRows:"));

		assert!(Additions.contains(
			"export const DiagnosticMessageDefinitions: Readonly<Record<string, DiagnosticMessageDefinition>> = Object.fromEntries("
		));

		assert!(Additions.contains(
			"DiagnosticDefaultTemplate[Code as keyof typeof DiagnosticDefaultTemplate]"
		));

		assert!(!Additions.contains("DefaultTemplate: DiagnosticDefaultTemplate[\""));

		for Row in Diagnostic_Rows() {
			assert!(
				Additions.contains(&format!(
					"\t[{}, [",
					crate::ErrorTaxonomy::TS_String(Row.Code)
				)),
				"{}",
				Row.Code
			);

			assert!(
				Constants.contains(&format!(
					"\t{},\n",
					crate::ErrorTaxonomy::TS_String(Row.Default_Template)
				)),
				"{}",
				Row.Code
			);

			assert!(
				Constants.contains(&format!(
					"{},",
					crate::ErrorTaxonomy::TS_String(Row.Code)
				)),
				"{}",
				Row.Code
			);
		}
	}
}

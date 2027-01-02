//! # Hosted::ErrorTaxonomy::Render::TypeScriptMessageCatalog: generated TypeScript message-catalog helpers appended to the checked-in `ErrorTaxonomy.ts` projection

/// Generated TypeScript message-catalog helpers appended to the checked-in
/// `ErrorTaxonomy.ts` projection.
pub(super) const Const: &str = r#"
/** Closed field-value kind of one message template placeholder. */
export type MessageFieldKind = "string" | "integer" | "boolean";

/** Compatibility alias: error field kinds are the one canonical MessageFieldKind union. */
export type ErrorFieldKind = MessageFieldKind;

/** Typed body of one message field descriptor Container row. */
export interface MessageFieldDescriptorBody {
	readonly Name: string;
	readonly Kind: MessageFieldKind;
	readonly Required: boolean;
}

/** Kind schema of one message field descriptor Container row. */
export interface MessageFieldDescriptorKind extends Kind {
	readonly Body: MessageFieldDescriptorBody;
	readonly Name: "MessageFieldDescriptor";
	readonly Facets: NoFacets;
}

/** One declared message template field as a canonical Container row. */
export type MessageFieldDescriptor = Container<MessageFieldDescriptorKind>;

/** Compatibility alias: error field descriptors are the one canonical MessageFieldDescriptor row. */
export type ErrorCatalogFieldDescriptor = MessageFieldDescriptor;

/** Typed body of one message telemetry projection Container row. */
export interface MessageTelemetryProjectionBody {
	readonly Event: string;
	readonly Tag: string;
	readonly TagProperty: "error_tag";
	readonly MessageProperty: "error_message";
}

/** Kind schema of one message telemetry projection Container row. */
export interface MessageTelemetryProjectionKind extends Kind {
	readonly Body: MessageTelemetryProjectionBody;
	readonly Name: "MessageTelemetryProjection";
	readonly Facets: NoFacets;
}

/** One message telemetry projection as a canonical Container row. */
export type MessageTelemetryProjection = Container<MessageTelemetryProjectionKind>;

/** Typed body of one message log projection Container row. */
export interface MessageLogProjectionBody {
	readonly Event: string;
	readonly Level: ErrorSeverity;
	readonly Tag: string;
}

/** Kind schema of one message log projection Container row. */
export interface MessageLogProjectionKind extends Kind {
	readonly Body: MessageLogProjectionBody;
	readonly Name: "MessageLogProjection";
	readonly Facets: NoFacets;
}

/** One message log projection as a canonical Container row. */
export type MessageLogProjection = Container<MessageLogProjectionKind>;

/** Typed body of one message catalog row Container row. */
export interface MessageCatalogRowBody {
	readonly Code: string;
	readonly Variant: string;
	readonly Family: "diagnostic" | "error";
	readonly Severity: ErrorSeverity;
	readonly DefaultTemplate: string;
	readonly Fields: readonly MessageFieldDescriptor[];
	readonly NLSKey: string;
	readonly Telemetry: MessageTelemetryProjection;
	readonly Log: MessageLogProjection;
}

/** Kind schema of one message catalog row Container row. */
export interface MessageCatalogRowKind extends Kind {
	readonly Body: MessageCatalogRowBody;
	readonly Name: "MessageCatalogRow";
	readonly Facets: NoFacets;
}

/** One generated message catalog row as a canonical Container row. */
export type MessageCatalogRow = Container<MessageCatalogRowKind>;

/** Compatibility alias: an error catalog row is the same canonical MessageCatalogRow with Family "error". */
export type ErrorCatalogRow = MessageCatalogRow;

/** Builds one canonical message field descriptor row. */
export const CreateMessageFieldDescriptor = (Body: MessageFieldDescriptorBody): MessageFieldDescriptor =>
	CreateContainer<MessageFieldDescriptorKind>(`MessageFieldDescriptor:${Body.Name}`, Body);

/** Builds one canonical message telemetry projection row. */
export const CreateMessageTelemetryProjection = (Body: MessageTelemetryProjectionBody): MessageTelemetryProjection =>
	CreateContainer<MessageTelemetryProjectionKind>(`MessageTelemetryProjection:${Body.Tag}:${Body.Event}`, Body);

/** Builds one canonical message log projection row. */
export const CreateMessageLogProjection = (Body: MessageLogProjectionBody): MessageLogProjection =>
	CreateContainer<MessageLogProjectionKind>(`MessageLogProjection:${Body.Event}`, Body);

/** Builds one canonical message catalog row. */
export const CreateMessageCatalogRow = (Body: MessageCatalogRowBody): MessageCatalogRow =>
	CreateContainer<MessageCatalogRowKind>(`MessageCatalogRow:${Body.Family}:${Body.Code}`, Body);

export function MessageLogTag(Code: string): string {
	const Parts = Code.split(".");
	if (Code.startsWith("mountain.")) return Parts[1] ?? "mountain";
	return Parts[0] ?? "error";
}

export function TemplateFieldDescriptors(Template: string): readonly ErrorCatalogFieldDescriptor[] {
	const Names: string[] = [];
	for (const Match of Template.matchAll(/\{([A-Za-z0-9_]+)\}/g)) {
		const Name = Match[1];
		if (Name !== undefined && !Names.includes(Name)) Names.push(Name);
	}
	return Names.map((Name): ErrorCatalogFieldDescriptor => CreateMessageFieldDescriptor({ Name, Kind: "string", Required: true }));
}

export function BuildErrorMessageCatalog(): readonly ErrorCatalogRow[] {
	return ErrorCodes.map((Code: ErrorCode): ErrorCatalogRow => {
		const Descriptor = ErrorTaxonomy[Code].Body;
		const Event = Descriptor.severity === "warn" || Descriptor.severity === "error" ? "land:{tier}:error" : "";
		return CreateMessageCatalogRow({
			Code: Descriptor.code,
			Variant: Descriptor.variant,
			Family: "error",
			Severity: Descriptor.severity,
			DefaultTemplate: Descriptor.messageTemplate,
			Fields: TemplateFieldDescriptors(Descriptor.messageTemplate),
			NLSKey: `error.${Descriptor.code}`,
			Telemetry: CreateMessageTelemetryProjection({ Event, Tag: Descriptor.code, TagProperty: "error_tag", MessageProperty: "error_message" }),
			Log: CreateMessageLogProjection({ Event: Descriptor.code, Level: Descriptor.severity, Tag: MessageLogTag(Descriptor.code) }),
		});
	});
}

export function RenderDefaultErrorMessage(CodeOrDescriptor: ErrorCode | ErrorDescriptor, Values: Readonly<Record<string, string | number | boolean>> = {}): string {
	return RenderErrorMessage(CodeOrDescriptor, Values);
}

export function ErrorNLSKey(Code: ErrorCode): string {
	return `error.${Code}`;
}

export function ProjectErrorTelemetry(Code: ErrorCode, Message: string): { readonly event: string; readonly error_tag: string; readonly error_message: string } | undefined {
	const Descriptor = ErrorTaxonomy[Code].Body;
	if (Descriptor.severity !== "warn" && Descriptor.severity !== "error") return undefined;
	return { event: "land:{tier}:error", error_tag: Descriptor.code, error_message: Message };
}

export function ProjectErrorLog(Code: ErrorCode): MessageLogProjection {
	const Descriptor = ErrorTaxonomy[Code].Body;
	return CreateMessageLogProjection({ Event: Descriptor.code, Level: Descriptor.severity, Tag: MessageLogTag(Descriptor.code) });
}
"#;

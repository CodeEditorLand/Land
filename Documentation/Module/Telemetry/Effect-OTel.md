# Effect-TS + OpenTelemetry - Integration Pattern

> [!IMPORTANT]
> **Current state:** `Wind` and `Cocoon` no longer use `Effect-TS` or
> `@effect/opentelemetry`; this document describes a historical integration
> pattern. `PostHog` is decommissioned and there is no `PostHog` span processor
> or `posthog-js` sink. Current telemetry is `OTLP`-only and dev opt-in, with
> Unix-epoch nanosecond span timestamps.

`Wind` and `Cocoon` use `Effect-TS`. `Effect` ships first-class `OpenTelemetry`
support through `@effect/opentelemetry`.

The pattern: let `Effect` own span creation and attribute propagation, then
export to two sinks.

- A `BatchSpanProcessor` sends spans to the `OTLP` collector.
- A custom `SpanProcessor` re-emits each span as a `PostHog` event.

---

## Table of Contents 📖

1. [Pattern Overview](#pattern-overview)
2. [Package Surface](#package-surface)
3. [Wiring](#wiring)
4. [Mountain Bridge](#mountain-bridge)
5. [Cross-Tier Propagation](#cross-tier-propagation)
6. [Scope Limits](#scope-limits)
7. [Related Documentation](#related-documentation)

---

## Pattern Overview 🗺️

| Concern                | Owner                                      | Sink               |
| ---------------------- | ------------------------------------------ | ------------------ |
| Span creation          | `Effect.withSpan`                          | `OTLP` collector   |
| Attribute propagation  | `Effect` span context                      | `Jaeger`           |
| Event dual-emit        | Custom `SpanProcessor`                     | `PostHog`          |
| Build-time elimination | Bundler `define` and `import.meta.env.DEV` | none in production |

Source status of the pattern:

- `Element/Cocoon/Archive/Cocoon.ts` and `Element/Cocoon/Archive/Skeleton.ts`
  use `NodeSdk.layer` from `@effect/opentelemetry`.
- `Element/Cocoon/CHANGELOG.md` records `@effect/opentelemetry` moving from
  `0.58.0` to `0.60.0` in preparation for tracing.
- `Element/Cocoon/Source/Service/Effect/Telemetry.ts` is the active service. Its
  header states that it is a lean telemetry service with no `Effect-TS`
  machinery.
- The examples below describe the integration pattern. Path names prefixed with
  `Element/` are the intended homes of each layer.

```mermaid
graph TB
    Effect[Effect.withSpan] --> Context[Span context]
    Context --> Batch[BatchSpanProcessor]
    Context --> Custom[Custom SpanProcessor]
    Batch --> Collector[OTLP collector :4318]
    Custom --> PH[PostHog capture]
    Collector --> Jaeger[Jaeger UI]
```

---

## Package Surface 📦

```sh
pnpm add @effect/opentelemetry \
         @opentelemetry/api \
         @opentelemetry/sdk-trace-base \
         @opentelemetry/sdk-trace-node \
         @opentelemetry/sdk-trace-web \
         @opentelemetry/exporter-trace-otlp-http \
         @opentelemetry/resources \
         @opentelemetry/semantic-conventions
```

SDK selection by Element.

| Element  | SDK              | Reason                        |
| -------- | ---------------- | ----------------------------- |
| `Cocoon` | `sdk-trace-node` | `Node` process                |
| `Sky`    | `sdk-trace-web`  | Browser process               |
| `Wind`   | `sdk-trace-base` | Composes either `Node` or web |

---

## Wiring 🧩

### Cocoon (Node, Effect-TS) 🔌

Intended file: `Element/Cocoon/Source/Telemetry/OTel.ts`.

```typescript
import { NodeSdk } from "@effect/opentelemetry";
import { OTLPTraceExporter } from "@opentelemetry/exporter-trace-otlp-http";
import { Resource } from "@opentelemetry/resources";
import { BatchSpanProcessor } from "@opentelemetry/sdk-trace-base";
import { SemanticResourceAttributes } from "@opentelemetry/semantic-conventions";
import { Layer } from "effect";

export default Layer.unwrapEffect(
	NodeSdk.layer(() => ({
		resource: {
			serviceName: "land-editor-cocoon",
			attributes: {
				[SemanticResourceAttributes.SERVICE_VERSION]: "0.0.1",
				"land.tier": "cocoon",
			},
		},
		spanProcessor: new BatchSpanProcessor(
			new OTLPTraceExporter({
				url: `${process.env["Pipe"] ?? "http://127.0.0.1:4318"}/v1/traces`,
				headers: {},
			}),
			{ maxExportBatchSize: 64, scheduledDelayMillis: 1500 },
		),
	})),
);
```

The endpoint key is `Pipe` in the current `.env.Land.Telemetry`; the older
`OTLPEndpoint` name and `.env.Land.PostHog*` files are historical.

Compose into the application layer. Intended file:
`Element/Cocoon/Source/Effect/AppLayer.ts`.

```typescript
import { Layer } from "effect";

import OTelLayer from "../Telemetry/OTel.js";
import PostHogLayer from "../Telemetry/PostHogLayer.js";

const Telemetry =
	process.env["Capture"] === "false"
		? Layer.empty
		: Layer.mergeAll(OTelLayer, PostHogLayer);

export const AppLayer = Layer.mergeAll(
	Telemetry,
	/* ...other services... */
);
```

`Capture=false` collapses `Telemetry` to `Layer.empty`. `Effect` drops the
service references at build time when paired with bundler `define` substitution,
so nothing in the `OTel` SDK is loaded.

### Spans 🔬

Use `Effect.withSpan`.

```typescript
import { Effect } from "effect";

const HandleRequest = (Method: string, Parameters: unknown) =>
	Effect.gen(function* () {
		const Result = yield* doWork(Method, Parameters);
		return Result;
	}).pipe(
		Effect.withSpan("land:cocoon:handler", {
			attributes: { "land.method": Method },
		}),
	);
```

- The span's `trace_id` and `span_id` flow into `PostHog` through the custom
  processor below.
- The span name follows the `land:<element>:<action>` convention.
- `Jaeger` search works the same way as `PostHog` event names.

### Custom processor - PostHog dual-emit 📊

Intended file: `Element/Cocoon/Source/Telemetry/PostHogProcessor.ts`.

```typescript
import type {
	ReadableSpan,
	SpanProcessor,
} from "@opentelemetry/sdk-trace-base";

import { CaptureEvent } from "./PostHogBridge.js";

export default class PostHogSpanProcessor implements SpanProcessor {
	onStart(): void {}

	onEnd(Span: ReadableSpan): void {
		const Properties: Record<string, unknown> = {
			$trace_id: Span.spanContext().traceId,
			$span_id: Span.spanContext().spanId,
			$parent_span_id: Span.parentSpanContext?.spanId,
			duration_ms: Span.duration[0] * 1e3 + Span.duration[1] / 1e6,
			status_code: Span.status.code,
		};
		for (const [Key, Value] of Object.entries(Span.attributes)) {
			Properties[Key] = Value;
		}
		CaptureEvent(Span.name, Properties);
	}

	shutdown(): Promise<void> {
		return Promise.resolve();
	}
	forceFlush(): Promise<void> {
		return Promise.resolve();
	}
}
```

Register it alongside the `OTLP` `BatchSpanProcessor` so every span fans out
into both sinks.

### Sky (browser) 🌐

Intended file: `Element/Sky/Source/Function/Telemetry/Bridge.ts`. The current
`Sky` loader is `Element/Sky/Source/Workbench/TelemetryBridge.astro`.

```typescript
import { OTLPTraceExporter } from "@opentelemetry/exporter-trace-otlp-http";
import {
	BatchSpanProcessor,
	WebTracerProvider,
} from "@opentelemetry/sdk-trace-web";

if (import.meta.env.DEV && import.meta.env["Capture"] !== "false") {
	const Provider = new WebTracerProvider({
		resource: {
			serviceName: "land-editor-sky",
			attributes: { "land.tier": "sky" },
		},
	});
	Provider.addSpanProcessor(
		new BatchSpanProcessor(
			new OTLPTraceExporter({
				url: `${import.meta.env["Pipe"] ?? "http://127.0.0.1:4318"}/v1/traces`,
			}),
		),
	);
	Provider.register();
}
```

Tree-shakeable: `import.meta.env.DEV` is replaced at compile time by `Vite` or
`Astro` with the literal `false` for production builds, dropping the entire
branch.

---

## Mountain Bridge 🔬

`Mountain` emits spans through the `tracing` crate. The bridge layer is
`tracing-opentelemetry`, which converts every `tracing::span!` into an `OTLP`
span.

Intended extension of
`Element/Mountain/Source/Telemetry/Tracing/InitializeTracing.rs`:

```rust
pub fn Fn() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var("Capture").as_deref() == Ok("false") { return Ok(()); }
    if std::env::var("Emit").as_deref() == Ok("false") { return Ok(()); }

    let Endpoint = std::env::var("Pipe")
        .unwrap_or_else(|_| "http://127.0.0.1:4318".to_string());

    let Tracer = opentelemetry_otlp::new_pipeline()
        .tracing()
        .with_exporter(
            opentelemetry_otlp::new_exporter()
                .http()
                .with_endpoint(format!("{Endpoint}/v1/traces")),
        )
        .install_batch(opentelemetry_sdk::runtime::Tokio)?;

    let OTelLayer = tracing_opentelemetry::layer().with_tracer(Tracer);

    let Filter = std::env::var("Trace").unwrap_or_else(|_| "all".to_string());
    let EnvFilter = if Filter == "all" {
        tracing_subscriber::EnvFilter::new("trace")
    } else {
        tracing_subscriber::EnvFilter::new(Filter)
    };

    tracing_subscriber::registry()
        .with(EnvFilter)
        .with(tracing_subscriber::fmt::layer())
        .with(OTelLayer)
        .init();
    Ok(())
}
```

The active `Element/Mountain/Source/Telemetry/Tracing/InitializeTracing.rs` is
smaller.

- It is gated by `#[cfg(feature = "Telemetry")]`.
- It installs `tracing_subscriber::EnvFilter::try_from_default_env()` with a
  debug and info fallback.
- It adds `tracing_subscriber::fmt::layer()`.
- It falls back to `mountain=debug,air=debug,cocoon=debug` under
  `cfg!(debug_assertions)` and `mountain=info,air=info,cocoon=info` otherwise.

The `PostHog` bridge at
`Element/Mountain/Source/Binary/Build/PostHogPlugin/CaptureHandler.rs` receives
the same `(name, duration, attributes)` triplet, expressed in code as
`(Feature, DurationMs, Successful)`.

- It emits `land:mountain:handler:complete` through `CaptureEvent::Fn`.
- `CaptureEvent::Fn` stamps `$app`, `$app_version`, `$build_mode`, and
  `$component`, then hands the event to the `posthog-rs` client.
- The ingestion route named `/capture/` belongs to the `posthog-rs` SDK; it is
  not a literal in this tree.
- Spans created through the `otel_span!` macro flow into `Jaeger`; the macro is
  used in `Element/Mountain/Source/Binary/Main/AppLifecycle.rs` and
  `Element/Mountain/Source/IPC/DevLog/mod.rs`.

---

## Cross-Tier Propagation 🌐

Tauri events between `Mountain` and `Sky` carry the `traceparent` header in W3C
format on every IPC envelope.

- `Wind` extracts it from `event.payload._traceparent`.
- `Wind` opens a child span with `Effect.linkSpans`.
- `Wind` forwards downstream.

`Jaeger` can then render a single trace that begins in `Sky`, hops `Mountain`
(`Rust`), fans into `Cocoon` (`Node`), and rejoins on the response.

Attach and extract sites:

| Role    | Current file                                         |
| ------- | ---------------------------------------------------- |
| Attach  | `Element/Mountain/Source/IPC/EmitWithTraceparent.rs` |
| Extract | `Element/Cocoon/Source/Service/Effect/RPCServer.ts`  |

`EmitWithTraceparent::Fn` inserts the W3C `_traceparent` header into outbound
Tauri events.

- Object payloads receive `_traceparent` as a new string field.
- A `null` payload becomes an object that holds only `_traceparent`.
- Non-object payloads pass through unchanged.
- Release builds short-circuit to a plain `app_handle.emit(...)` under
  `cfg!(debug_assertions)`, so no traceparent bytes ship to production.
- The payload bridge on the `Sky` side is
  `Element/Sky/Source/Workbench/Electron/Traceparent/Bridge.ts`.

```mermaid
sequenceDiagram
    participant M as Mountain (Rust)
    participant E as EmitWithTraceparent
    participant S as Sky (browser)
    participant B as Traceparent Bridge
    M->>E: emit(name, payload)
    E->>E: insert _traceparent in debug builds
    E->>S: Tauri event
    S->>B: consume payload
    B->>B: register trace context for handler
```

---

## Scope Limits ⚡

Reserve spans for operations with causal children.

| Use a span                                            | Use the `PostHog` bridge alone |
| ----------------------------------------------------- | ------------------------------ |
| Handler to downstream `gRPC`                          | `land:cocoon:stub:active`      |
| Extension activation to `workspaceContains` glob walk | `land:wind:command:invoke`     |
| Build phase to sub-build                              | single-callsite numeric events |

For single-callsite numeric events the PostHog bridge alone is enough. No
`Tracer.startSpan` round-trip is needed.

---

## Related Documentation 📖

- [Overview](Overview.md) - the two-pipe telemetry design.
- [Sidecars](Sidecars.md) - per-tier wiring for the `Rust` sidecars.
- [Tree-Shaking](Tree-Shaking.md) - the production-zero contract.
- [Architecture](../../GitHub/Architecture.md) - system-wide Element map.
- [InterComponentProtocol](../../GitHub/InterComponentProtocol.md) - IPC
  envelope format.
- [Editor Core](../../GitHub/EditorCore.md) - workbench internals.
- [Workflow](../../GitHub/Workflow.md) - runtime workflows.

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)

# OpenTelemetry - Integration Pattern

[`Land`][Land] 🏞️ integrates OpenTelemetry by emitting `OTLP` JSON directly from
each layer. There is no OpenTelemetry SDK dependency: [`Mountain`][Mountain] ⛰️
(`Rust`), [`Cocoon`][Cocoon] 🦋 (`Node`), the renderer
([`Sky`][Sky] 🌌/[`Wind`][Wind] 🍃) and [`Worker`][Worker] 🍩 each post a
`resourceSpans` document to the `Pipe` collector. Span timestamps are Unix-epoch
nanoseconds.

> [!IMPORTANT]
>
> A Jaeger trace is per tier: each process, page or worker mints one trace ID,
> and no current call site threads a W3C `traceparent` header across IPC.

---

## Table of Contents 📑

1. [Pattern Overview](#pattern-overview)
2. [Layer Wiring](#layer-wiring)
3. [Cross-Tier Correlation](#cross-tier-correlation)
4. [Scope Limits](#scope-limits)
5. [Related Documentation](#related-documentation)

---

## Pattern Overview 🗺️

| Concern                  | Owner                                                                                                                    | Sink               |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------------ | ------------------ |
| Span creation (Rust)     | `otel_span!` / `otel_event!` (`Element/Mountain/Configuration/Source/Diagnostics/Macro/OTelSpan.rs`, `OTelEvent.rs`)     | `OTLP` collector   |
| Span creation (Node)     | `CaptureSpan` / `WithSpan` (`Element/Cocoon/Source/Telemetry/OTLPBridge/Function/`)                                      | `OTLP` collector   |
| Span creation (Renderer) | `land:*` performance entries observed by `OTELBridge`                                                                    | `OTLP` collector   |
| Sidecar events           | `Common::Telemetry::Capture::Event::Fn` (`Element/Common/Configuration/Source/Communication/Telemetry/Capture/Event.rs`) | `OTLP` collector   |
| Transport                | one JSON `resourceSpans` POST to `<Pipe>/v1/traces`                                                                      | collector          |
| Build-time elimination   | `cfg!(debug_assertions)`, `feature = "Telemetry"`, `NODE_ENV`, `import.meta.env.DEV`, `__DEV__`                          | none in production |

```mermaid
graph TB
    Mountain[Mountain Rust spans] --> Console[Console::Telemetry /v1/traces]
    Common[Common sidecar events] --> Console
    Cocoon[Cocoon OTLPBridge] --> Collector[OTLP collector :4318]
    Sky[Sky OTELBridge] --> Collector
    Worker[Worker Bridge] --> Collector
    Console --> Collector
    Collector --> Jaeger[Jaeger UI :16686]
```

---

## Layer Wiring 🧩

### [Mountain][Mountain] ⛰️ (Rust) 🔬

[`Mountain`][Mountain] ⛰️ exposes two instrumentation macros:

- `otel_span!(Name, StartNano[, Attributes])` in
  `Element/Mountain/Configuration/Source/Diagnostics/Macro/OTelSpan.rs` emits a
  completed span from `StartNano` to now.
- `otel_event!(Name[, Attributes])` in
  `Element/Mountain/Configuration/Source/Diagnostics/Macro/OTelEvent.rs` emits a
  point event as a zero-duration span.

Both macros compile to nothing unless the `Telemetry` Cargo feature is enabled.
With the feature on, they call
`Element/Mountain/Configuration/Source/Diagnostics/Emit/EmitSpan.rs` or
`EmitEvent.rs`, which check two gates before delegating to the shared
`Console::Telemetry` pipe:

- `Gate::TelemetryEnabled::Fn(Name)`
  (`Element/Mountain/Configuration/Source/Diagnostics/Gate/TelemetryEnabled.rs`)
  requires the `Telemetry` feature, `debug_assertions`, and a `Trace` value that
  selects the span's tag (`all`, `otel` or `telemetry` select every tag; an
  unset or empty `Trace` allows emission).
- `Emit::EmissionAllowed::Fn()`
  (`Element/Mountain/Configuration/Source/Diagnostics/Emit/EmissionAllowed.rs`)
  requires `debug_assertions` and compile-time `Capture`/`Emit` constants that
  are not `false`, `0` or `off`.

The IPC path in
`Element/Mountain/Configuration/Source/IPC/DevLog/EmitOTLPSpan.rs` checks the
same debug and compile-time constants and posts a span with tier `mountain`
directly through `Console::Telemetry::Emit::Traces::Span_Gated::Fn`:

```rust
pub fn Fn(Name:&str, StartNano:u64, EndNano:u64, Attributes:&[(&str, &str)]) {
	if !cfg!(debug_assertions) {
		return;
	}

	if matches!(Constants::Capture::Const, "false" | "0" | "off") {
		return;
	}

	if matches!(Constants::OTLP::Const, "false" | "0" | "off") {
		return;
	}

	Console::Telemetry::Emit::Traces::Span_Gated::Fn(
		Name, "mountain", StartNano, EndNano, Attributes, None, true,
	);
}
```

A representative call site in
`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs`:

```rust
let SpanName = match Result.is_err() {
	true => format!("land:mountain:ipc:{}:error", command),
	false => format!("land:mountain:ipc:{}", command),
};

otel_span!(&SpanName, OTLPStart, &[("ipc.command", command.as_str())]);
```

High-frequency IPC commands skip the span.

### [Cocoon][Cocoon] 🦋 (Node) 🔌

`Element/Cocoon/Source/Telemetry/OTLPBridge.ts` is the Node bridge. It
re-exports:

- `CaptureSpan(Name, StartNano, EndNano, Attributes?)` in
  `Element/Cocoon/Source/Telemetry/OTLPBridge/Function/CaptureSpan.ts`: builds
  one `resourceSpans` document with `service.name` `land-editor-cocoon`,
  `service.version` `0.0.1`, `land.tier` `cocoon` and scope `land.cocoon`, then
  POSTs it to `<Pipe>/v1/traces` through `node:http` or `node:https`. The
  request timeout is 200 ms and delivery is fire-and-forget. A non-2xx status, a
  request error or a synchronous throw sets `State.OTLPAvailable = false` for
  the rest of the process; the bridge does not retry.
- `WithSpan(Name, Body, Attributes?)` in
  `Element/Cocoon/Source/Telemetry/OTLPBridge/Function/WithSpan.ts`: times
  `Body`, emits `Name` on success or `Name:error` with an `error` attribute on
  throw, then rethrows.
- `TraceIdentifier()` in
  `Element/Cocoon/Source/Telemetry/OTLPBridge/Function/TraceIdentifier.ts`:
  lazily generates and caches one 32-hex-character trace ID per process.

Configuration comes from
`Element/Cocoon/Source/Telemetry/Configuration/Function/ReadConfiguration.ts`:

```ts
export default (): Configuration => ({
	// `Capture=false` is the master telemetry kill switch shared with
	// Mountain / Sky / Build.sh; read per call so env changes are observed.
	Emit:
		ReadBoolean("Emit", true) &&
		ReadBoolean("Capture", true) &&
		process.env["NODE_ENV"] !== "production",
	Pipe: ReadString("Pipe", "http://127.0.0.1:4318"),
});
```

`CaptureSpan` also starts with a build-time guard, so the bundler folds the
payload construction in production:

```ts
if (process.env["NODE_ENV"] === "production") return;

if (!State.OTLPAvailable) return;
```

`Element/Cocoon/Source/Hooks/Telemetry.ts` wraps the bridge for optional hook
capture:

- `Active()` requires `HooksEnabled("Telemetry")` (the `LAND_COCOON_HOOKS` list
  is empty or includes `Telemetry`) and the configuration's `Emit` gate.
- `Span(Name, Start, End, Attributes?)` forwards to `CaptureSpan` only when
  `Active()` is true.
- `LogEvent(Surface, Method, Arguments)` maps `$publicLog`/`$publicLog2` calls
  to a `maincontext.<Method>` span with `event`, `surface`, `method` and `args`
  attributes.
- `TraceIdentifier()` forwards to the bridge's process trace ID.

### [Sky][Sky] 🌌 (Renderer) 🌐

`Element/Sky/Source/Workbench/TelemetryBridge.astro` is the shared loader for
the workbench layouts:

```astro
<script type="module">
	if (import.meta.env.DEV) {
		// OTLP Bridge - PerformanceObserver for land:* marks → OTLP/HTTP
		await import("../Workbench/Electron/OTELBridge.js");
	}
</script>
```

`Element/Sky/Source/Workbench/Electron/OTELBridge.ts` installs a
`PerformanceObserver` for buffered `mark` and `measure` entries whose names
start with `land:`:

- Each entry becomes a pending span with a random 16-hex-character `spanId` and
  one per-page 32-hex-character `traceId`.
- `Flush()` drains the batch into one `resourceSpans` POST to
  `${Pipe}/v1/traces` under Tauri (`__TAURI_INTERNALS__` defined) or
  `/v1/traces` in a plain browser. `service.name` is the generated product
  application name, `scope.name` is `land.otel.bridge`, and the status code is
  `2` when the span name contains `error`, else `1`.
- `BatchIntervalMs` is 2000 ms; `visibilitychange` to `hidden` flushes the
  batch.
- The observer and flush arm only when `import.meta.env.DEV` is true and both
  `Capture` and `Emit` equal `"true"`. The bridge falls back to `"false"` when a
  key is absent; the build define table
  (`Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs`) supplies
  `"true"` defaults when the keys are unset, and `.env.Land.Telemetry` sets them
  to `false` for opt-in.
- One failed POST sets `CollectorAvailable = false`, which stops further flushes
  for the page.

```ts
if (import.meta.env.DEV && OTLPPipeEnabled) {
	Observer.observe({ buffered: true, type: "mark" });

	Observer.observe({ buffered: true, type: "measure" });

	addEventListener("visibilitychange", () => {
		if (document.visibilityState === "hidden") Flush();
	});
}
```

[`Wind`][Wind] 🍃 emits `land:*` performance marks that this bridge observes in
the same renderer context.

### Worker (Service Worker) ⚙️

`Element/Worker/Source/Worker.ts` lazy-imports the bridge only in development:

```ts
let WorkerTelemetry: typeof import("./Telemetry/Bridge.js") | undefined;

if (__DEV__) {
	void import("./Telemetry/Bridge.js")
		.then((Module) => {
			WorkerTelemetry = Module;

			Module.Initialize();
		})
		.catch(() => {});
}
```

`Element/Worker/Source/Telemetry/Bridge.ts` re-exports `CaptureEvent`,
`CaptureSpan`, `Initialize` and `TraceIdentifier`:

- `CaptureSpan(Name, StartMs, EndMs, Attributes?)` in
  `Element/Worker/Source/Telemetry/Bridge/CaptureSpan.ts` POSTs one
  `resourceSpans` document to `<Pipe>/v1/traces` with
  `fetch(..., { keepalive: true })`, `service.name` `land-editor-worker`,
  `land.tier` `worker` and scope `land.worker`.
- `CaptureEvent(Name, Properties?)` emits a zero-duration span.
- `Initialize()` emits `land:worker:session:start` with `scope` set to
  `self.location.pathname` or `unknown`.
- `Element/Worker/Source/Telemetry/Bridge/Configuration.ts` reads
  `import.meta.env` once at module load: `Emit` is `Capture !== "false"` and
  `Emit !== "false"`; `Pipe` defaults to `http://127.0.0.1:4318`.

`CaptureSpan` and `CaptureEvent` return early when `!__DEV__`, when `Emit` is
false, or when `Pipe` is empty.

---

## Cross-Tier Correlation 🌐

Each tier mints one trace ID for its process, page or worker and reuses it for
every span it emits.

| Tier                                                                                                        | Trace ID                                                                                        | Span ID                     | Parent span                              |
| ----------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- | --------------------------- | ---------------------------------------- |
| [`Mountain`][Mountain] ⛰️, [`Air`][Air] 🪁, [`Rest`][Rest] ⛱️, [`Grove`][Grove] 🌳, [`SideCar`][SideCar] 🚃 | `Runtime::Identity::Trace::Fn` (`Substrate/Console/Source/Telemetry/Runtime/Identity/Trace.rs`) | `Identity::Clock::Next::Fn` | `Identity::Session::Fn` (`parentSpanId`) |
| [`Cocoon`][Cocoon] 🦋                                                                                       | `TraceIdentifier` (`Element/Cocoon/Source/Telemetry/OTLPBridge/Function/TraceIdentifier.ts`)    | `RandomHex(8)`              | none                                     |
| [`Sky`][Sky] 🌌                                                                                             | `TraceID` in `Element/Sky/Source/Workbench/Electron/OTELBridge.ts`                              | `MakeSpanID()`              | none                                     |
| [`Worker`][Worker] 🍩                                                                                       | `TraceIdentifier` (`Element/Worker/Source/Telemetry/Bridge/TraceIdentifier.ts`)                 | `RandomHex(8)`              | none                                     |

`Common::Telemetry::EmitOTLPSpan::Span::Fn` delegates to `Console::Telemetry`,
so all spans emitted by a `Rust` sidecar share the Console process trace ID and
session parent span.

W3C `traceparent` helpers exist in
`Element/Common/Configuration/Source/Communication/Telemetry/Traceparent/`
(`Build::Fn`, `Parse::Fn`) and in
`Element/Sky/Source/Workbench/Electron/Traceparent/Bridge.ts`. No current call
site threads a `traceparent` header across IPC, so a Jaeger trace is per tier.

```mermaid
graph LR
    Boot[Tier boot] --> Trace[Process trace ID]
    Trace --> Spans[Every span in the tier]
    Spans --> Jaeger[Jaeger trace]
```

---

## Scope Limits ⚡

Reserve spans for operations with causal children.

| Use a span                                            | Use a point event           |
| ----------------------------------------------------- | --------------------------- |
| Handler to downstream `gRPC`                          | `land:mist:server:start`    |
| Extension activation to `workspaceContains` glob walk | `land:echo:scheduler:start` |
| Build phase to sub-build                              | `land:worker:install`       |

Point events are zero-duration spans: `otel_event!`,
`CaptureSpan(Name, Now, Now, Attributes)`, `CaptureEvent` and
`Common::Telemetry::Capture::Event::Fn`.

- No batching, queueing, retry or flush on exit. [`Cocoon`][Cocoon] 🦋's HTTP
  timeout is 200 ms; [`Sky`][Sky] 🌌 flushes on a 2000 ms timer and on
  `visibilitychange`; a failed collector disables export for that process or
  page.
- [`Mountain`][Mountain] ⛰️'s `Trace` filter applies to
  `otel_span!`/`otel_event!`; `EmitOTLPSpan` checks only debug assertions,
  `Capture` and `Emit`.
- The `Telemetry` Cargo feature is opt-in in `Element/Mountain/Cargo.toml`;
  without it, `otel_span!`/`otel_event!` compile to nothing.
- [`Mountain`][Mountain] ⛰️'s `EmitOTLPSpan` does not consult `Trace`.

---

## Related Documentation 📖

- [Overview](Overview.md) - the `OTLP` telemetry design.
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

---

## Reference Links 🔗

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker

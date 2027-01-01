# Sidecar Telemetry - [`Air`][Air] 🪁 / [`Echo`][Echo] 📣 / [`Rest`][Rest] ⛱️ / [`Grove`][Grove] 🌳 / [`Mist`][Mist] 🌫️ / [`SideCar`][SideCar] 🚃 / [`Worker`][Worker] 🍩

Every `Rust` sidecar and the [`Worker`][Worker] 🍩 service worker emit through
the same `land:<tier>:*` namespace. Each span carries `land.tier` so a collector
can pivot without per-Element changes. Telemetry is `OTLP`-only and dev opt-in.

> [!IMPORTANT]
>
> `Common::Telemetry::Initialize::Fn` is not idempotent for emission: call it
> once per process. A second call logs a warning and emits nothing.

---

## Table of Contents 📑

1. [Architecture](#architecture)
2. [Cargo Configuration](#cargo-configuration)
3. [Tier Identification](#tier-identification)
4. [Mountain Boot](#mountain-boot)
5. [Worker](#worker) 🍩
6. [Library Crates](#library-crates)
7. [Cross-Tier Joining](#cross-tier-joining)
8. [Profile Coverage](#profile-coverage)
9. [Adding a Sidecar](#adding-a-sidecar)
10. [Related Documentation](#related-documentation)

---

## Architecture 🏗️

| Type                  | Path                                                                       | Wiring                                                                                                                                            |
| --------------------- | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| Library               | `Element/Common/Configuration/Source/Communication/Telemetry/`             | shared `Capture::Event`/`Error`/`Session`, `EmitOTLPSpan::Span`, `Initialize::Fn(Tier::TelemetryTier)`, `Tier::TelemetryTier` and `Allowed::OTLP` |
| Binary                | `Element/Air/Configuration/Source/Binary/Support/Daemon/RunDaemon.rs`      | calls `Common::Telemetry::Initialize::Fn(Tier::TelemetryTier::Air).await`                                                                         |
| Binary                | `Element/Rest/Configuration/Source/Main.rs`                                | calls `Common::Telemetry::Initialize::Fn(Tier::TelemetryTier::Rest).await`                                                                        |
| Binary                | `Element/Grove/Configuration/Source/Main.rs`                               | calls `Common::Telemetry::Initialize::Fn(Tier::TelemetryTier::Grove).await`                                                                       |
| Binary                | `Element/SideCar/Configuration/Source/Download.rs`                         | calls `Common::Telemetry::Initialize::Fn(Tier::TelemetryTier::SideCar).await`; the single init point for both [`SideCar`][SideCar] 🚃 binaries    |
| Binary                | `Element/SideCar/Configuration/Source/Main.rs`                             | delegates to `Hosted::CLI_Main!`; holds no telemetry call                                                                                         |
| Binary                | `Element/Mountain/Configuration/Source/Binary/Main/Entry/State/Prepare.rs` | hydrates the runtime environment, then calls `Common::Telemetry::Initialize::Fn(Tier::TelemetryTier::Mountain).await`                             |
| Library               | `Element/Echo/Configuration/Source/Scheduler/Builder/Build.rs`             | emits `land:echo:scheduler:start` through `Common::Telemetry::Capture::Event::Fn`; inherits the parent process tier                               |
| Library               | `Element/Mist/Configuration/Source/WebSocket/Serve.rs`                     | emits `land:mist:server:start` through `Common::Telemetry::Capture::Event::Fn`; inherits the parent process tier                                  |
| [`Worker`][Worker] 🍩 | `Element/Worker/Source/Telemetry/Bridge.ts`                                | lazy-loaded by `Element/Worker/Source/Worker.ts` inside `__DEV__`; `Initialize()` emits `land:worker:session:start`                               |
| Pipe                  | `Substrate/Console/Source/Telemetry.rs`                                    | shared OTLP JSON pipe for `/v1/traces` and `/v1/logs`; resolves `Pipe`, then `OTEL_EXPORTER_OTLP_ENDPOINT`, then `http://127.0.0.1:4318`          |

All four sidecar entry points were verified by their
`Initialize::Fn(Tier::TelemetryTier::...)` calls.
`Element/Worker/Source/Worker.ts` imports the bridge
(`Element/Worker/Source/Telemetry/Bridge.ts`) lazily inside the `__DEV__`
branch.

```mermaid
graph TB
    Common[Common Telemetry library] --> Air[Air binary]
    Common --> Rest[Rest binary]
    Common --> Grove[Grove binary]
    Common --> SideCar[SideCar binary]
    Common --> Echo[Echo library]
    Common --> Mist[Mist library]
    Common --> Mountain[Mountain binary]
    Worker[Worker service worker] --> OTLP[OTLP collector]
    Mountain --> OTLP
    Air --> OTLP
    Rest --> OTLP
    Grove --> OTLP
    SideCar --> OTLP
```

---

## Cargo Configuration ⚙️

```toml
# Each Rust sidecar
Common = { workspace = true }
```

[`Common`][Common] 🧑🏻‍🏭 is declared as a workspace dependency in
`Element/Air/Cargo.toml`, `Element/Rest/Cargo.toml`, `Element/Grove/Cargo.toml`,
`Element/SideCar/Cargo.toml`, `Element/Echo/Cargo.toml`,
`Element/Mist/Cargo.toml` and `Element/Mountain/Cargo.toml`. The `OTLP` POST is
raw HTTP in `Substrate/Console/Source/Telemetry/Runtime/Transport/Post.rs`; no
third-party analytics SDK is declared.

---

## Tier Identification 🧩

`Element/Common/Configuration/Source/Communication/Telemetry/Tier.rs` defines
the identifier.

```rust
pub enum Enum {
    Mountain, Air, Echo, Rest, Grove, Mist, SideCar, Common,
}
```

| Variant                   | Wire string |
| ------------------------- | ----------- |
| [`Mountain`][Mountain] ⛰️ | `mountain`  |
| [`Air`][Air] 🪁           | `air`       |
| [`Echo`][Echo] 📣         | `echo`      |
| [`Rest`][Rest] ⛱️         | `rest`      |
| [`Grove`][Grove] 🌳       | `grove`     |
| [`Mist`][Mist] 🌫️         | `mist`      |
| [`SideCar`][SideCar] 🚃   | `sidecar`   |
| [`Common`][Common] 🧑🏻‍🏭     | `common`    |

- The tier is registered once via `Initialize::Fn(Tier::TelemetryTier::X)` into
  `Client::TierStatic`
  (`Element/Common/Configuration/Source/Communication/Telemetry/Client.rs`).
- A second `Initialize::Fn` call logs a warning and emits nothing
  (`Element/Common/Configuration/Source/Communication/Telemetry/Initialize.rs`).
- Every `Capture*`/`EmitOTLPSpan` call reads the tier and stamps `land.tier` on
  the span and resource; an unset tier falls back to `common`.
- `Initialize::Fn` emits `land:<tier>:session:start` with `pid`, `os` and `arch`
  attributes
  (`Element/Common/Configuration/Source/Communication/Telemetry/Capture/Session.rs`).

---

## [`Mountain`][Mountain] ⛰️ Boot 🔌

`Element/Mountain/Configuration/Source/Binary/Main/Entry/State/Prepare.rs` runs
the boot sequence.

| Step | Call                                                                                                | Purpose                                                                                                                                                   |
| ---- | --------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1    | `Element/Mountain/Configuration/Source/Binary/Build/Support/Telemetry/HydrateRuntimeEnvironment.rs` | Debug builds copy non-empty baked `Pipe`, `Emit` and `Capture` constants into the process environment when the variable is unset; `Trace` is not hydrated |
| 2    | `Common::Telemetry::Initialize::Fn(Tier::TelemetryTier::Mountain)`                                  | Stores the [`Mountain`][Mountain] ⛰️ tier and emits `land:mountain:session:start`                                                                         |

[`Mountain`][Mountain] ⛰️ keeps its own compile-time telemetry constants in
`Element/Mountain/Configuration/Source/Binary/Build/Support/Telemetry/Constants/`:

- `Endpoint.rs`: `env!("Pipe")`, default `http://127.0.0.1:4318`.
- `OTLP.rs`: `env!("Emit")`, default `true`.
- `Capture.rs`: `env!("Capture")`, default `true`.
- `Trace.rs`: `env!("Trace")`, default `all`.

`Element/Mountain/Composition/Configuration/Source/Pipeline/Run.rs` emits those
constants from the resolved environment through
`Substrate/Compositional/Source/Environment/Emit/Emit_Telemetry.rs`. The
`EmitOTLPSpan` module is compiled under
`any(feature = "DevLog", feature = "Telemetry")`, and the `DevLog` feature is
emitted for the `debug` Cargo profile. `otel_span!`/`otel_event!` require the
opt-in `Telemetry` feature declared in `Element/Mountain/Cargo.toml`.

- `Element/Mountain/Configuration/Source/IPC/DevLog/EmitOTLPSpan.rs` emits a
  span with tier `mountain` when `debug_assertions` is on and the compile-time
  `Capture`/`Emit` constants are not `false`, `0` or `off`.
- `Element/Mountain/Configuration/Source/Diagnostics/Emit/EmissionAllowed.rs`
  applies the same build-constant rule to `otel_span!`/`otel_event!`.
- `Element/Mountain/Configuration/Source/Diagnostics/Gate/TelemetryEnabled.rs`
  adds the `Telemetry` feature and `Trace` tag gates.

Library code linked into [`Mountain`][Mountain] ⛰️, namely [`Echo`][Echo] 📣 and
[`Mist`][Mist] 🌫️, emits through the same `Console::Telemetry` pipe and inherits
tier `mountain`.

---

## Worker 📋

`Element/Worker/Source/Worker.ts` lazy-imports the bridge inside `if (__DEV__)`
and calls `Module.Initialize()`.

- `Element/Worker/Source/Telemetry/Bridge/Initialize.ts` emits
  `land:worker:session:start` with `scope` set to `self.location.pathname` or
  `unknown`.
- The `install` and `activate` handlers emit `land:worker:install` and
  `land:worker:activate` with an `increment` attribute.
- `Element/Worker/Source/Telemetry/Bridge/CaptureSpan.ts` uses the
  service-worker `fetch` API with `keepalive: true`; it does not use `node:http`
  or `node:https`.
- `Element/Worker/Source/Telemetry/Bridge/Configuration.ts` reads
  `import.meta.env` once at module load: `Pipe` defaults to
  `http://127.0.0.1:4318`, and `Capture`/`Emit` are enabled unless the value is
  literally `"false"`.
- `__DEV__` is defined from `NODE_ENV` with a `production` default in
  `Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs`; a
  production build drops the bridge import entirely.

---

## Library Crates 🧩

[`Echo`][Echo] 📣, [`Mist`][Mist] 🌫️ and [`Common`][Common] 🧑🏻‍🏭 are linked into
[`Mountain`][Mountain] ⛰️. [`Mist`][Mist] 🌫️ is linked into [`Air`][Air] 🪁 as
well.

- They never run as standalone processes.
- They never call `Initialize::Fn`.
- They emit through `Common::Telemetry::Capture::Event::Fn(Name, Properties)` or
  `Common::Telemetry::EmitOTLPSpan::Span::Fn`.
- The resulting spans carry the parent process's tier in `land.tier`.
- The span name identifies the source.

```rust
// Inside Echo, running in Mountain:
Common::Telemetry::Capture::Event::Fn(
    "land:echo:scheduler:start",
    Some(vec![("worker_count", WorkerCount.as_str())]),
);
// Span lands with land.tier=mountain and name land:echo:scheduler:start.
```

`EmitOTLPSpan::Span::Fn` checks `Allowed::OTLP::Fn()`
(`Element/Common/Configuration/Source/Communication/Telemetry/Allowed/OTLP.rs`),
which requires `debug_assertions` and cached `Capture` and `Emit` values that
are both true, then delegates to
`Console::Telemetry::Emit::Traces::Span_Gated::Fn`.

---

## Cross-Tier Joining 🌐

Every span from one `Rust` sidecar shares that process's Console trace ID.

- `Substrate/Console/Source/Telemetry/Runtime/Identity/Trace.rs` mints one
  32-hex-character trace ID per process; `Runtime/Identity/Session.rs` mints the
  root span ID.
- `Common::Telemetry::EmitOTLPSpan::Span::Fn` and `Capture::Event::Fn` delegate
  to `Console::Telemetry`, so all spans from one [`Air`][Air] 🪁,
  [`Rest`][Rest] ⛱️, [`Grove`][Grove] 🌳, [`SideCar`][SideCar] 🚃 or
  [`Mountain`][Mountain] ⛰️ boot share the same `traceId` and `parentSpanId`.
- [`Cocoon`][Cocoon] 🦋, [`Sky`][Sky] 🌌 and [`Worker`][Worker] 🍩 each mint
  their own trace ID
  (`Element/Cocoon/Source/Telemetry/OTLPBridge/Function/TraceIdentifier.ts`,
  `Element/Sky/Source/Workbench/Electron/OTelBridge.ts`,
  `Element/Worker/Source/Telemetry/Bridge/TraceIdentifier.ts`).
- The W3C `traceparent` helpers in
  `Element/Common/Configuration/Source/Communication/Telemetry/Traceparent/` and
  `Element/Sky/Source/Workbench/Electron/Traceparent/Bridge.ts` have no current
  call site across IPC, so a Jaeger trace is per tier.

```mermaid
graph LR
    T[Tier boot] --> S[Console Trace ID]
    S --> I[Process traceId]
    I --> J[Jaeger trace]
    S --> P[parentSpanId = session]
```

---

## Profile Coverage 📊

Telemetry follows the processes a profile runs.
`Element/Common/Configuration/Source/Domain/Route/Presets.rs` defines the route
dimensions; `Element/Common/Configuration/Source/Domain/Route/Profiles.rs` maps
every profile to a preset.

| Profile(s)                                                                                                                               | Preset                      | Extension host              | Renderer                                          | Tiers that emit                                                                                                 |
| ---------------------------------------------------------------------------------------------------------------------------------------- | --------------------------- | --------------------------- | ------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| `debug`, `debug-mountain`, `debug-sidecar`                                                                                               | `Sidecar`                   | `CocoonNode`                | Tauri static workbench                            | [`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋, [`Air`][Air] 🪁, renderer                                     |
| `debug-electron`, `debug-electron-bundled`                                                                                               | `Electron`                  | `ServerNode`                | Legacy Electron-compat desktop workbench on Tauri | [`Mountain`][Mountain] ⛰️, [`Air`][Air] 🪁, renderer                                                            |
| `debug-headless`, `production-headless`                                                                                                  | `Headless`                  | `CocoonNode`                | None                                              | [`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋, [`Air`][Air] 🪁; no renderer window                           |
| `debug-minimal`, `production-minimal`                                                                                                    | `Minimal`                   | `None`                      | Tauri embedded workbench                          | [`Mountain`][Mountain] ⛰️, [`Air`][Air] 🪁, renderer; no [`Cocoon`][Cocoon] 🦋                                  |
| `debug-sky`, `production-sky`                                                                                                            | [`Sky`][Sky] 🌌             | `CocoonNode`                | Tauri [`Sky`][Sky] workbench                      | [`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋, [`Air`][Air] 🪁, renderer                                     |
| `debug-worker`, `production-worker`                                                                                                      | [`Worker`][Worker] 🍩       | `WebWorker`                 | Tauri static workbench                            | [`Mountain`][Mountain] ⛰️, [`Air`][Air] 🪁, renderer, [`Worker`][Worker]                                        |
| `debug-bundled`, `debug-bundled-all`, `debug-browser-bundled`, `debug-sessions-bundled`, `debug-workbench-bundled`, `production-bundled` | `Bundled` / `WorkerBrowser` | `CocoonNode` or `WebWorker` | bundled workbench                                 | [`Mountain`][Mountain] ⛰️, [`Air`][Air] 🪁, renderer; [`Cocoon`][Cocoon] 🦋 or [`Worker`][Worker] 🍩 per preset |
| `production*`, `release*`                                                                                                                | `Sidecar` and others        | per preset                  | per preset                                        | Compile-time gates and `.env.Land.Production.Telemetry` (`Capture=false`, `Emit=false`) remove telemetry        |

- [`Cocoon`][Cocoon] 🦋 is spawned only when the preset's `ExtensionHost` is
  `CocoonNode` or `CocoonInProcess`
  (`Element/Mountain/Configuration/Source/Route/Branch/Predicate/Spawns_Cocoon.rs`).
- `Spawn=false` skips the [`Cocoon`][Cocoon] 🦋 spawn
  (`Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement/Lifecycle/InitializeCocoon.rs`)
  and the [`Air`][Air] 🪁 start
  (`Element/Mountain/Configuration/Source/Binary/Service/AirStart/Start.rs`).
- `Render=false` skips the [`Wind`][Wind] 🍃 preload
  (`Element/Sky/Source/Workbench/Electron/Bootstrap.ts`).
- `Skip` in `.env.Land.Extensions` excludes built-in extensions; it does not
  affect telemetry.
- `Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement/Launch/BuildCocoonEnvironment.rs`
  forwards `Capture`, `Pipe`, `Emit`, `Trace` and `Record` to the
  [`Cocoon`][Cocoon] 🦋 child process.

`Maintain Build --help` lists the profiles; `Maintain Build --Variant <name>`
builds one shell variant by name.

---

## Adding a Sidecar 🚀

1. Add `Common = { workspace = true }` to `Element/<New>/Cargo.toml`.
2. Add a variant to `Enum` in
   `Element/Common/Configuration/Source/Communication/Telemetry/Tier.rs` and its
   wire string in the `Compositional::Names!` rows.
3. Call
   `Common::Telemetry::Initialize::Fn(Common::Telemetry::Tier::TelemetryTier::<New>).await`
   once from the binary's entry point.
4. Emit with
   `Common::Telemetry::Capture::Event::Fn("land:<new>:<action>", Some(vec![...]))`.

Everything else comes from the shared layer.

- Environment propagation from [`Mountain`][Mountain] ⛰️.
- `OTLP` fan-in through `Console::Telemetry`.
- `land.tier` tagging.
- Production tree-shake.

Query Jaeger by `land.tier=<new>` and name prefix `land:<new>:`.

---

## Related Documentation 📖

- [Overview](Overview.md) - the `OTLP` telemetry design.
- [OpenTelemetry Integration Pattern](Effect-OTel.md) - the current `OTLP` span
  and export integration pattern.
- [Tree-Shaking](Tree-Shaking.md) - the production-zero contract.
- [Building](../../GitHub/Building.md) - build profiles and artifact layout.
- [Rust Infrastructure](../../GitHub/RustInfrastructure.md) - workspace crate
  layout.
- [Build Matrix](../../GitHub/BuildMatrix.md) - profile matrix.
- [Environment Variables](../../GitHub/EnvironmentVariables.md) - environment
  reference.

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)

---

## Reference Links 🔗

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker

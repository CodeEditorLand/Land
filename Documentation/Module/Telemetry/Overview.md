# Land Telemetry - Overview

Telemetry in [`Land`][Land] 🏞️ flows through one `OTLP` pipe. It is `OTLP`-only
and dev opt-in: [`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋 and the
renderer emit spans, and every layer compiles the telemetry stack out of release
builds. Span timestamps are Unix-epoch nanoseconds
(`startTimeUnixNano`/`endTimeUnixNano`).

---

## Table of Contents 📑

1. [Pipe Design](#pipe-design)
2. [Module Layout](#module-layout)
3. [Event Names](#event-names)
4. [Configuration](#configuration)
5. [Production Build](#production-build)
6. [Bring-Up Sequence](#bring-up-sequence)
7. [Related Documentation](#related-documentation)

---

## Pipe Design 🗺️

[`Land`][Land] 🏞️ emits telemetry through one `OTLP` pipe.

- The `OTLP` pipe targets `127.0.0.1:4318` (or the configured `Pipe`), with
  `Emit`/`Capture` gates and a production early return.
- Spans carry Unix-epoch nanosecond timestamps
  (`startTimeUnixNano`/`endTimeUnixNano`).
- Each layer posts one JSON `resourceSpans` document to `<Pipe>/v1/traces`; the
  shared `Console::Telemetry` pipe also posts `/v1/logs` records.
- The bridges are plain HTTP/fetch clients; no OpenTelemetry SDK or third-party
  analytics SDK sits in the path.

```mermaid
graph TB
    Source[Telemetry source] --> OL[OTLP pipe]
    OL --> Collector[127.0.0.1:4318]
    Collector --> Jaeger[Jaeger UI :16686]
```

---

## Module Layout 🧩

The implementation is spread across the `Rust`, `TypeScript`, `Astro` and
service-worker Elements.

| Layer                     | File or Module                                                                           | Pipe                              |
| ------------------------- | ---------------------------------------------------------------------------------------- | --------------------------------- |
| [`Mountain`][Mountain] ⛰️ | `Element/Mountain/Configuration/Source/IPC/DevLog/EmitOTLPSpan.rs`                       | `OTLP`                            |
| [`Mountain`][Mountain] ⛰️ | `Element/Mountain/Configuration/Source/Diagnostics/Macro/OTelSpan.rs`                    | `OTLP` (`Telemetry` feature)      |
| [`Mountain`][Mountain] ⛰️ | `Element/Mountain/Configuration/Source/Diagnostics/Macro/OTelEvent.rs`                   | `OTLP` (`Telemetry` feature)      |
| [`Mountain`][Mountain] ⛰️ | `Element/Mountain/Configuration/Source/Binary/Build/Support/Telemetry/Constants/OTLP.rs` | compile-time `Emit`               |
| [`Cocoon`][Cocoon] 🦋     | `Element/Cocoon/Source/Telemetry/OTLPBridge.ts`                                          | `OTLP`                            |
| [`Cocoon`][Cocoon] 🦋     | `Element/Cocoon/Source/Hooks/Telemetry.ts`                                               | `OTLP` (hook)                     |
| [`Sky`][Sky] 🌌           | `Element/Sky/Source/Workbench/TelemetryBridge.astro`                                     | `OTLP`                            |
| [`Sky`][Sky] 🌌           | `Element/Sky/Source/Workbench/Electron/OTelBridge.ts`                                    | `OTLP`                            |
| [`Worker`][Worker] 🍩     | `Element/Worker/Source/Telemetry/Bridge.ts`                                              | `OTLP`                            |
| `Sidecars`                | `Element/Common/Configuration/Source/Communication/Telemetry/`                           | `OTLP`                            |
| `Console`                 | `Substrate/Console/Source/Telemetry.rs`                                                  | `OTLP` (`/v1/traces`, `/v1/logs`) |

[`Sky`][Sky] 🌌 loads `Element/Sky/Source/Workbench/Electron/OTelBridge.ts` from
`Element/Sky/Source/Workbench/TelemetryBridge.astro` behind
`import.meta.env.DEV`. [`Rest`][Rest] ⛱️ owns the compiled VS Code tree.

---

## Event Names 📋

Cross-tier event names follow `land:<element>:<action>`. Some
[`Mountain`][Mountain] ⛰️ spans use their subsystem prefix (`lifecycle:*`,
`webview.*`, `ipc.sidecar.*`, `extensions:*`).

Wire event names are a frozen observability contract: they are emitted
verbatim over `OTLP`/1DS and matched by name in the Maintain performance
catalog and external dashboards. Historical lowercase slugs such as
`lifecycle:config:initialize` and `mountain:exthost:request` are preserved
verbatim; the generated Rust/TS variant identifiers use canonical full-word
names (`LifecycleConfigurationInitialize`, `MountainExtensionHostRequest`).
Renaming a wire name requires an explicit compatibility/migration decision.

### Rust and Worker events 🔖

| Emitter                                       | Verified names                                                                                                                                                                                                                                                                                                                          |
| --------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Shared Rust (`Common::Telemetry`)             | `land:<tier>:session:start`; `land:<tier>:error`                                                                                                                                                                                                                                                                                        |
| [`Mountain`][Mountain] ⛰️ IPC                 | `land:mountain:ipc:<command>`; `land:mountain:ipc:<command>:error`                                                                                                                                                                                                                                                                      |
| [`Mountain`][Mountain] ⛰️ lifecycle           | `lifecycle:config:initialize`; `lifecycle:extensions:scan`; `lifecycle:vine:start`; `lifecycle:cocoon:start`; `lifecycle:air:start`; `lifecycle:postsetup:complete`; `lifecycle:state:build`; `lifecycle:state:initialized`; `lifecycle:state:build:error`; `mountain:lifecycle:phase` |
| [`Mountain`][Mountain] ⛰️ IPC and webview     | `ipc.sidecar.notify`; `ipc.sidecar.notify.batch`; `ipc.sidecar.request`; `webview.create`; `webview.dispose`; `webview.reveal`; `webview.setHtml`; `webview.setOptions`; `webview.postMessage`                                                                                                                                          |
| [`Mountain`][Mountain] ⛰️ extensions          | `extensions:install:ok`; `extensions:install:noop-missing-arg`; `extensions:install:noop-not-vsix`; `extensions:uninstall:ok`; `extensions:uninstall:noop-missing-id`                                                                                                                                                                   |
| [`Mountain`][Mountain] ⛰️ RPC, track and tile | `mountain:exthost:request`; `mountain:rpc:handler`; `mountain:track:effect`; `mountain:tile:dispatch`; `telemetry:publicLog`                                                                                                                                                                                                            |
| [`Cocoon`][Cocoon] 🦋                         | `maincontext.<Method>`; `WithSpan` emits `<Name>` / `<Name>:error`                                                                                                                                                                                                                                                                      |
| [`Mist`][Mist] 🌫️                             | `land:mist:server:start`                                                                                                                                                                                                                                                                                                                |
| [`Echo`][Echo] 📣                             | `land:echo:scheduler:start`                                                                                                                                                                                                                                                                                                             |
| [`Worker`][Worker] 🍩                         | `land:worker:session:start`; `land:worker:install`; `land:worker:activate`                                                                                                                                                                                                                                                              |

### Renderer mark and measure families 📈

[`Sky`][Sky] 🌌's bridge observes every `land:*` performance `mark` and
`measure`; the table lists the current literals and templates.

| Emitter                                        | Verified names                                                                                                                                                                                                                                                                                                                                                                                           |
| ---------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`Sky`][Sky] 🌌 workbench boot                 | `land:workbench:start`; `land:workbench:imported`; `land:workbench:import`; `land:workbench:check:<Delay>ms`; `land:workbench:error`                                                                                                                                                                                                                                                                     |
| [`Sky`][Sky] 🌌 bootstrap                      | `land:bootstrap:start`; `land:bootstrap:done`; `land:bootstrap`; `land:bootstrap:error`; `land:bootstrap:skipped-wind-disabled`                                                                                                                                                                                                                                                                          |
| [`Sky`][Sky] 🌌 preload                        | `land:preload:start`; `land:preload:done`; `land:preload`; `land:preload:error`                                                                                                                                                                                                                                                                                                                          |
| [`Sky`][Sky] 🌌 bundled entries                | `land:bundled:electron:start`; `land:bundled:electron:imported`; `land:bundled:electron:import`; `land:bundled:browser:start`; `land:bundled:browser:imported`; `land:bundled:browser:import`; `land:bundled:sessions:start`; `land:bundled:sessions:imported`; `land:bundled:sessions:import`; `land:bundled:workbench:start`; `land:bundled:workbench:imported`; `land:bundled:workbench:import`       |
| [`Sky`][Sky] 🌌 [Mountain][Mountain] ⛰️ phases | `land:mountain:phase:script:start`; `land:mountain:phase:invoke-unavailable`; `land:mountain:phase:<N>:error`; `land:mountain:phase:restored`; `land:mountain:phase:eventually`; `land:mountain:preload:start`; `land:mountain:preload:done`; `land:mountain:preload`; `land:mountain:preload:error`; `land:mountain:workbench:start`; `land:mountain:workbench:loaded`; `land:mountain:workbench:error` |
| [`Sky`][Sky] 🌌 browser proxy                  | `land:browserproxy:workbench:start`; `land:browserproxy:workbench:loaded`; `land:browserproxy:workbench:error`; `land:browserproxy:proxy:probe`; `land:browserproxy:proxy:installed`; `land:browserproxy:preload:start`; `land:browserproxy:preload:done`; `land:browserproxy:preload:error`                                                                                                             |
| [`Sky`][Sky] 🌌 browser and test               | `land:browser:workbench:start`; `land:browser:workbench:loaded`; `land:browser:workbench:error`; `land:browsertest:preload:start`; `land:browsertest:preload:done`; `land:browsertest:preload:error`; `land:browsertest:workbench:start`; `land:browsertest:workbench:loaded`; `land:browsertest:workbench:error`                                                                                        |
| [`Sky`][Sky] 🌌 Electron                       | `land:electron:skybridge:installed`; `land:electron:skybridge:error`; `land:bundled:electron:tauri-missing`; `land:bundled:electron:tauri-resolved`; `land:bundled:electron:skybridge:installed`; `land:bundled:electron:skybridge:error`; `land:bundled:electron:disabled-mode-loaded`                                                                                                                  |
| [`Wind`][Wind] 🍃 renderer marks               | `land:config:<Tag>`; `land:install:<Message>`; `land:install:error`; `land:exthost:handshake:init-data-received`; `land:exthost:handshake:initialized-sent`; `land:exthost:handshake:ready-sent`; `land:exthost:rpc:<MessageCount>`; `land:grpc-client:<Message>`; `land:devlog-sink-failure:<Where>`; `land:<Tag>:<Message>`                                                                            |

Source notes for the event tables:

- `land:<tier>:session:start` is emitted once per process by
  `Common::Telemetry::Initialize::Fn`
  (`Element/Common/Configuration/Source/Communication/Telemetry/Initialize.rs`)
  with `pid`, `os` and `arch` attributes.
- `land:<tier>:error` is emitted by `Common::Telemetry::Capture::Error::Fn` with
  `error_tag` and `error_message` attributes.
- `land:mountain:ipc:<command>` and its `:error` form are emitted for
  non-high-frequency IPC calls in
  `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs`.
- [`Cocoon`][Cocoon] 🦋's `WithSpan` emits `<Name>` on success and
  `<Name>:error` on throw; `LogEvent` maps `$publicLog`/`$publicLog2` calls to
  `maincontext.<Method>`.
- [`Mountain`][Mountain] ⛰️'s `otel_span!`/`otel_event!` names are emitted only
  when the `Telemetry` Cargo feature is compiled in.

---

## Configuration ⚙️

`.env.Land.Telemetry` is the single source of truth for the `OTLP` pipe.
[`Mountain`][Mountain] ⛰️'s `Rust` constants are baked from it at build time;
the `TypeScript` bridges read the build-baked defines and the runtime
environment.

| Var       | Overlay value           | Fallback when unset     | Effect                                                                                                                                                           |
| --------- | ----------------------- | ----------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Pipe`    | `http://127.0.0.1:4318` | `http://127.0.0.1:4318` | `OTLP` collector base; bridges post to `<Pipe>/v1/traces`                                                                                                        |
| `Emit`    | `false`                 | `true`                  | Toggle for the `OTLP` exporter; `Emit=false` stops the `OTLP` pipe                                                                                               |
| `Capture` | `false`                 | `true`                  | Master telemetry kill switch; `Capture=false` stops `OTLP` everywhere                                                                                            |
| `Trace`   | _(empty)_               | `all`                   | Span/event filter (`all`, `otel`, `telemetry`, or comma-separated tags)                                                                                          |
| `Record`  | `0`                     | `0`                     | [`Mountain`][Mountain] ⛰️ session log file sink gate (`Mountain.dev.log`); `1`/`true`/`yes`/`on` enables it; when unset, debug builds with any `Trace` enable it |

> [!NOTE]
>
> `.env.Land.Telemetry` is merged as a domain overlay after `.env.Land` and
> before `.env.Land.Diagnostics`, `.env.Land.Bundled` and `.env.Land.Shim`. In
> release builds `.env.Land.Production.Telemetry` is merged after it. Process
> environment variables for `Pipe`, `Emit`, `Capture`, `Trace` and `Record` win
> over both.

> [!NOTE]
>
> [`Cocoon`][Cocoon] 🦋, [`Sky`][Sky] 🌌 and [`Worker`][Worker] 🍩 read `Pipe`,
> `Emit` and `Capture`. `Trace` gates [`Mountain`][Mountain] ⛰️'s
> `otel_span!`/`otel_event!` and dev-log tags; `Record` gates
> [`Mountain`][Mountain] ⛰️'s session log file sink. The shared
> `Console::Telemetry` pipe resolves `Pipe`, then `OTEL_EXPORTER_OTLP_ENDPOINT`,
> then `http://127.0.0.1:4318`, and has a process-local `ConsoleTelemetry=on`
> default switch; Element callers pass their own gate.

---

## Production Build ⚡

Every layer compiles the telemetry stack out of release builds.

| Layer                 | Mechanism                                                                                                                                                                                                                                                                                   | Result                                                                                    |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `Rust`                | `cfg!(debug_assertions)` in `Element/Common/Configuration/Source/Communication/Telemetry/Allowed/OTLP.rs` and `Element/Mountain/Configuration/Source/Diagnostics/Emit/EmissionAllowed.rs`; `feature = "Telemetry"` in `Element/Mountain/Configuration/Source/Diagnostics/Macro/OTelSpan.rs` | Release builds return before any POST; span macros compile to nothing without the feature |
| `TypeScript`          | `process.env["NODE_ENV"] === "production"` early return in `Element/Cocoon/Source/Telemetry/OTLPBridge/Function/CaptureSpan.ts`; `Emit` includes `process.env["NODE_ENV"] !== "production"` in `Element/Cocoon/Source/Telemetry/Configuration/Function/ReadConfiguration.ts`                | The bundler `define` folds the guard and drops the payload code                           |
| [`Sky`][Sky] 🌌       | `import.meta.env.DEV` in `Element/Sky/Source/Workbench/TelemetryBridge.astro` and `Element/Sky/Source/Workbench/Electron/OTelBridge.ts`                                                                                                                                                     | `astro build` drops the bridge import                                                     |
| [`Worker`][Worker] 🍩 | `__DEV__` lazy import in `Element/Worker/Source/Worker.ts` and `!__DEV__` early return in `Element/Worker/Source/Telemetry/Bridge/CaptureSpan.ts`                                                                                                                                           | The production bundle never imports the bridge                                            |
| `Release`             | `.env.Land.Production.Telemetry` sets `Capture=false` and `Emit=false`                                                                                                                                                                                                                      | Runtime belt-and-braces switch on top of the compile-time gates                           |

```mermaid
graph LR
    B[Build-mode guard] --> R[Release build]
    R --> D[Dead-code elimination]
    D --> Z[Zero telemetry bytes]
    K[Runtime kill switch] --> C[Capture Emit]
    C --> Q[Per-pipe short circuit]
```

Runtime kill switches apply as well.

- `Capture=false` short-circuits the pipe regardless of build mode.
- `Emit=false` flips the `OTLP` pipe only.
- `Disable` in `.env.Land.Diagnostics` is unrelated. It controls polyfill and
  shim loading.

---

## Bring-Up Sequence 🚀

```sh
# Once - bring up the local Jaeger collector (Container/Compose.yaml).
cargo run -p Maintain -- Container Up

# Every dev session - env vars feed every layer.
export Trace=all Record=1 Capture=true Emit=true
cargo run -p Maintain -- Build --Profile debug-mountain

# Run the app.
cargo run -p Maintain -- Run --Profile debug-mountain

# Inspect:
#   Jaeger UI: http://127.0.0.1:16686
#   OTLP HTTP: http://127.0.0.1:4318
```

`Maintain Build --help` lists the profiles, and
`Maintain Build --Variant <name>` builds one shell variant by name.
`cargo run -p Maintain -- Script Capture --Event <name> --Property key=value`
records one build-phase OTLP span over HTTP
(`Element/Maintain/Configuration/Source/Script/Build/Capture.rs`) and skips when
`Capture` is `false`, `0` or `off`.

---

## Related Documentation 📖

- [OpenTelemetry Integration Pattern](Effect-OTel.md) - the current `OTLP` span
  and export integration pattern.
- [Sidecars](Sidecars.md) - per-tier `Rust` sidecar wiring.
- [Tree-Shaking](Tree-Shaking.md) - the production-zero contract.
- [Building](../../GitHub/Building.md) - build profiles and artifact layout.
- [Architecture](../../GitHub/Architecture.md) - system-wide Element map.
- [Environment Variables](../../GitHub/EnvironmentVariables.md) - environment
  reference.
- [InterComponentProtocol](../../GitHub/InterComponentProtocol.md) - protocol
  and envelope details.
- [Build Pipeline](../../GitHub/BuildPipeline.md) - build-phase ordering.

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

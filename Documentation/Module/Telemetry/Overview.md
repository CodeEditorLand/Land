# Land Telemetry - Overview

> [!IMPORTANT]
> **Current state:** telemetry is `OTLP`-only and dev opt-in. `PostHog` is
> decommissioned; every `PostHog` reference below is historical and inert. Span
> timestamps are Unix-epoch nanoseconds. `Mountain`, `Cocoon` and the renderer
> emit spans; there is no `Output` Element (the `Output` rows below are
> historical - `Rest` owns the compiled tree).

Telemetry in `Land` flows through one `OTLP` pipe.

---

## Table of Contents 📖

1. [Pipe Design](#pipe-design)
2. [Module Layout](#module-layout)
3. [Event Names](#event-names)
4. [Configuration](#configuration)
5. [Production Build](#production-build)
6. [Bring-Up Sequence](#bring-up-sequence)
7. [Related Documentation](#related-documentation)

---

## Pipe Design 🗺️

`Land` emits telemetry through one `OTLP` pipe.

- The `OTLP` pipe targets `127.0.0.1:4318` (or the configured `Pipe`), with
  `Emit`/`Capture` gates and production early return.
- Spans carry Unix-epoch nanosecond timestamps
  (`startTimeUnixNano`/`endTimeUnixNano`).
- `PostHog` is decommissioned: there is no PostHog pipe, endpoint or
  `posthog-rs` call in the current tree.

```mermaid
graph TB
    Source[Telemetry source] --> OL[OTLP pipe]
    OL --> Collector[127.0.0.1:4318]
    Collector --> Jaeger[Jaeger UI :16686]
```

---

## Module Layout 🧩

The implementation is spread across the `Maintain` scripts and the `Rust` and
`TypeScript` Elements.

| Layer      | File or Module                                                                  | Pipe(s)            |
| ---------- | ------------------------------------------------------------------------------- | ------------------ |
| `Mountain` | `Element/Mountain/Configuration/Source/IPC/DevLog/EmitOTLPSpan.rs`              | `OTLP`             |
| `Mountain` | `Element/Mountain/Configuration/Source/Telemetry/`                              | `OTLP` (`tracing`) |
| `Cocoon`   | `Element/Cocoon/Source/Telemetry/OTLPBridge.ts`                                 | `OTLP`             |
| `Sky`      | `Element/Sky/Source/Workbench/TelemetryBridge.astro`                            | `OTLP`             |
| `Sidecars` | `Element/Common/Configuration/Source/Telemetry/` re-exports `Capture*::Fn`      | `OTLP`             |

`Sky` loads the bridge from `Element/Sky/Source/Workbench/TelemetryBridge.astro`
behind `import.meta.env.DEV`. The `PostHog` bridge paths and the historical
`Output` exclusion path no longer exist; `Rest` owns the compiled tree.

---

## Event Names 📋

Every `Land`-emitted event uses the prefix `land:<element>:<action>`.

| Group                    | Event names                                                                                                                                                       |
| ------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Build                    | `land:build:start`; `land:build:phase:complete`; `land:build:complete`; `land:build:error`                                                                        |
| `Mountain`               | `land:mountain:session:start`; `land:mountain:ipc:invoke`; `land:mountain:handler:complete`; `land:mountain:error`                                                |
| `Cocoon`                 | `land:cocoon:session:start`; `land:cocoon:entry:load`; `land:cocoon:entry:loaded`; `land:cocoon:handler:complete`; `land:cocoon:stub:active`; `land:cocoon:error` |
| `Wind`                   | `land:wind:layer:ready`; `land:wind:command:invoke`                                                                                                               |
| `Sky`                    | `land:sky:build:complete`; `land:sky:resource:error`; `land:sky:throttle-dropped`                                                                                 |
| `Output` (historical)    | `land:output:build:complete`                                                                                                                                      |
| Session aggregates       | `land:session:start`; `land:session:end` (`Sky`-emitted aggregates)                                                                                               |
| Boot timing              | `land:boot:timing` (workbench boot percentile telemetry)                                                                                                          |
| Performance mark batches | `land:ipc:marks`; `land:vscode:marks`; `land:extension-host:marks`; `land:all:marks`                                                                              |

Source notes for the event-name table:

- The build names are historical `PostHog`-era names; `PostHog` is
  decommissioned and the `PostHogCapture.sh` script is gone.
- `land:sky:build:complete` is declared in `Element/Sky/astro.config.ts`.
- The mark batches are produced by the `land:${Component}:marks` template; the
  old `PostHog` bridge path is historical.
- `land:wind:layer:ready`, `land:wind:command:invoke`, and
  `land:sky:resource:error` are declared names with no literal in the current
  `Source/` tree. The verified literal `land:resource:error` is emitted without
  the `sky:` prefix.

`PostHog`'s `$exception` autocapture is historical; there is no `posthog-js`
client in the current tree.

---

## Configuration ⚙️

`.env.Land.Telemetry` is the single source of truth for the `OTLP` pipe. Every
layer reads it at boot.

| Var       | Default                 | Effect                                         |
| --------- | ----------------------- | ---------------------------------------------- |
| `Pipe`    | `http://127.0.0.1:4318` | `OTLP` collector endpoint                      |
| `Emit`    | `true`                  | Toggle for the `OTLP` pipe                     |
| `Capture` | `true`                  | Master telemetry kill - short-circuits the pipe |
| `Trace`   | `all`                   | `RUST_LOG`-like span filter                    |
| `Record`  | `0`                     | Mirror payloads to a per-session `NDJSON`      |

`PostHog`-era keys (`Authorize`, `Beam`, `Report`, `Brand`, `Throttle`, `Buffer`,
`Batch`, `Cap`, `Replay`, `Ask`) and the `.env.Land.PostHog*` files are
historical and no longer read. The old `OTLPEndpoint`/`OTLPEnabled` names also
survive only in historical sample files.

---

## Production Build ⚡

Every layer compiles the telemetry stack out of release builds.

| Layer        | Mechanism                                                                     | Result                                                      |
| ------------ | ----------------------------------------------------------------------------- | ----------------------------------------------------------- |
| `Rust`       | `cfg!(debug_assertions)` in `Element/Common/Source/Telemetry/IsAllowed.rs`    | LLVM dead-codes the capture paths in `--release`            |
| `TypeScript` | `process.env.NODE_ENV !== "production"` lazy import                           | The bundler `define` collapses the branch and drops the SDK |
| `Astro`      | `import.meta.env.DEV` in `Element/Sky/Source/Workbench/TelemetryBridge.astro` | `astro build` drops the `posthog-js` and `OTLP` paths       |

```mermaid
graph LR
    B[Build-mode guard] --> R[Release build]
    R --> D[Dead-code elimination]
    D --> Z[Zero telemetry bytes]
    K[Runtime kill switch] --> C[Capture Report Emit]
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
# Once - bring up the local Jaeger collector.
cargo run -p Maintain -- Container Up

# Every dev session - env vars feed every layer.
export Trace=all Record=1 Capture=true
sh Land/Maintain/Debug/Build.sh --profile debug-electron-bundled

# Run the binary; Mountain initialises both pipes from .env.Land.PostHog.
export Trace=all
./Element/Mountain/Target/debug/<binary>

# Inspect:
#   PostHog dashboards: https://eu.posthog.com/project/151871
#   Jaeger UI:          http://127.0.0.1:16686
```

`Maintain/Debug/Build.sh --help` lists `debug-electron-bundled` among its
profiles. `Maintain/Script/PostHogCapture.sh` reuses one `Trace_Id` across a
shell invocation so build phases roll up into one Jaeger trace.

---

## Related Documentation 📖

- [Effect-OTel](Effect-OTel.md) - integration pattern used by the `Effect`
  layers.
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

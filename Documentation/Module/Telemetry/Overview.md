# Land Telemetry - Overview

Telemetry in `Land` flows through two parallel pipes that share one `trace_id`.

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

`Land` emits telemetry through two parallel pipes.

- Both pipes share one `trace_id`.
- The `PostHog` pipe targets `https://eu.i.posthog.com`.
- The `OTLP` pipe targets `127.0.0.1:4318` (`Jaeger`).

| Pipe      | Sink                        | Strength                                  | Cost                           |
| --------- | --------------------------- | ----------------------------------------- | ------------------------------ |
| `PostHog` | `https://eu.i.posthog.com`  | Aggregations; dashboards; retention       | One event per millisecond cap  |
| `OTLP`    | `127.0.0.1:4318` (`Jaeger`) | Per-request waterfall; parent/child spans | Local-only; requires collector |

Joining the pipes reconstructs the full causal chain.

- Every `PostHog` event carries `$trace_id` and `$span_id` properties.
- Every `Jaeger` span carries `posthog.event` and `posthog.distinct_id`
  attributes.
- Reconstruction options:
    - A `HogQL` `JOIN` against Jaeger's trace export.
    - A manual click-through from a `PostHog` event into the `Jaeger` UI.

```mermaid
graph TB
    Source[Telemetry source] --> Shared[Shared trace_id]
    Shared --> PH[PostHog pipe]
    Shared --> OL[OTLP pipe]
    PH --> Cloud[https://eu.i.posthog.com]
    OL --> Collector[127.0.0.1:4318]
    Collector --> Jaeger[Jaeger UI :16686]
```

---

## Module Layout 🧩

The implementation is spread across the `Maintain` scripts and the `Rust` and
`TypeScript` Elements.

| Layer      | File or Module                                                                                         | Pipe(s)            |
| ---------- | ------------------------------------------------------------------------------------------------------ | ------------------ |
| `Build.sh` | `Maintain/Script/PostHogCapture.sh`                                                                    | `PostHog` + `OTLP` |
| `Mountain` | `Element/Mountain/Source/Binary/Build/PostHogPlugin.rs` and `PostHogPlugin/`                           | `PostHog`          |
| `Mountain` | `Element/Mountain/Source/IPC/DevLog/EmitOTLPSpan.rs`                                                   | `OTLP`             |
| `Mountain` | `Element/Mountain/Source/Telemetry/` (`FeatureFlags`, `Gates`, `Metrics`, `Tracing`)                   | `OTLP` (`tracing`) |
| `Cocoon`   | `Element/Cocoon/Source/Telemetry/Post/Hog/Bridge.ts`                                                   | `PostHog`          |
| `Cocoon`   | `Element/Cocoon/Source/Telemetry/OTLPBridge.ts`                                                        | `OTLP`             |
| `Wind`     | `Element/Wind/Source/Telemetry/PostHogBridge.ts`                                                       | `PostHog`          |
| `Sky`      | `Element/Sky/Source/Workbench/TelemetryBridge.astro`                                                   | `PostHog` + `OTLP` |
| `Output`   | `Element/Output/Source/Polyfill/Telemetry.ts` and `Element/Output/Source/ESBuild/Exclude/Telemetry.ts` | both               |
| `Sidecars` | `Element/Common/Source/Telemetry/` re-exports `Capture*::Fn`                                           | `OTLP`             |

`Sky` loads both bridges from
`Element/Sky/Source/Workbench/TelemetryBridge.astro` behind
`import.meta.env.DEV`. `Output` excludes telemetry from the `ESBuild`
configuration via `Element/Output/Source/ESBuild/Exclude/Telemetry.ts`.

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
| `Output`                 | `land:output:build:complete`                                                                                                                                      |
| Session aggregates       | `land:session:start`; `land:session:end` (`Sky`-emitted aggregates)                                                                                               |
| Boot timing              | `land:boot:timing` (workbench boot percentile telemetry)                                                                                                          |
| Performance mark batches | `land:ipc:marks`; `land:vscode:marks`; `land:extension-host:marks`; `land:all:marks`                                                                              |

Source notes for the event-name table:

- `Maintain/Script/PostHogCapture.sh` emits the build names. It also emits
  `land:build:phase:start`.
- `land:sky:build:complete` is declared in `Element/Sky/astro.config.ts`.
- The mark batches are produced by the `land:${Component}:marks` template in
  `Element/Sky/Source/Workbench/Electron/Post/Hog/Bridge.ts`.
- `land:wind:layer:ready`, `land:wind:command:invoke`, and
  `land:sky:resource:error` are declared names with no literal in the current
  `Source/` tree. The verified literal `land:resource:error` is emitted without
  the `sky:` prefix.

`PostHog`'s `$exception` autocapture stays as-is; treat it like a
`PostHog`-special name.

---

## Configuration ⚙️

`.env.Land.PostHog` is the single source of truth for both pipes. Every layer
reads it at boot.

| Var         | Default                    | Effect                                         |
| ----------- | -------------------------- | ---------------------------------------------- |
| `Authorize` | `phc_...`                  | `PostHog` project key                          |
| `Beam`      | `https://eu.i.posthog.com` | `PostHog` endpoint                             |
| `Report`    | `true`                     | Master toggle for the `PostHog` pipe           |
| `Pipe`      | `http://127.0.0.1:4318`    | `OTLP` collector                               |
| `Emit`      | `true`                     | Master toggle for the `OTLP` pipe              |
| `Capture`   | `true`                     | Master telemetry kill - short-circuits both    |
| `Trace`     | `all`                      | `RUST_LOG`-like span filter                    |
| `Record`    | `0`                        | Mirror every payload to a per-session `NDJSON` |
| `Brand`     | _(empty - per-process)_    | `distinct_id` seed                             |
| `Throttle`  | `5`                        | `posthog-js` client-side rate-limit            |
| `Buffer`    | `3000`                     | `Cocoon` batch window (ms)                     |
| `Batch`     | `20`                       | `Cocoon` batch size                            |
| `Cap`       | `7`                        | `Sky` `$exception` per 10 s                    |
| `Replay`    | `false`                    | `posthog-js` session recording                 |
| `Ask`       | `false`                    | `posthog-js` surveys                           |

Verification of the configuration table:

- `Element/Common/Source/Telemetry/Configuration.rs` reads `Authorize`, `Beam`,
  `Brand`, `Report`, `Capture`, `Pipe`, and `Emit` with `std::env::var`.
- `Element/Mountain/Source/Binary/Build/PostHogPlugin/Constants.rs` bakes the
  same names with `env!`.
- `.env.Land.PostHog` contains `Pipe` and `Emit`. The older names `OTLPEndpoint`
  and `OTLPEnabled` survive only in `.env.Land.PostHog.Sample` and are not read
  by the current source.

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

- `Capture=false` short-circuits all pipes regardless of build mode.
- `Report=false` flips the `PostHog` pipe only.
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

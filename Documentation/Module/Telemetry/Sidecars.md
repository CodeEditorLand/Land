# Sidecar Telemetry - Air / Echo / Rest / Grove / Mist / SideCar / Worker

> [!IMPORTANT]
> **Current state:** telemetry is `OTLP`-only and dev opt-in. `PostHog` is
> decommissioned; every `PostHog` / `posthog-rs` reference below is historical
> and inert. Paths prefixed `Element/<Name>/Source/` are historical; the
> tracked source lives under `Element/<Name>/Configuration/Source/`.

Every `Rust` sidecar and the `Worker` service worker emit through the same
`land:<tier>:*` namespace. Each event stamps `$tier` so dashboards can pivot
without per-Element changes.

---

## Table of Contents 📖

1. [Architecture](#architecture)
2. [Cargo Configuration](#cargo-configuration)
3. [Tier Identification](#tier-identification)
4. [Mountain Dual-Init](#mountain-dual-init)
5. [Worker](#worker)
6. [Library Crates](#library-crates)
7. [Cross-Tier Joining](#cross-tier-joining)
8. [Profile Coverage](#profile-coverage)
9. [Adding a Sidecar](#adding-a-sidecar)
10. [Related Documentation](#related-documentation)

---

## Architecture 🏗️

| Type    | Path                                        | Wiring                                                                                                   |
| ------- | ------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| Library | `Element/Common/Source/Telemetry/`          | shared. Provides `Capture*::Fn`, `EmitOTLPSpan::Fn`, `Initialize::Fn(Tier)`                              |
| Binary  | `Element/Air/Source/Binary.rs`              | calls `CommonLibrary::Telemetry::Initialize::Fn(Tier::Air)` in `Main`                                    |
| Binary  | `Element/Rest/Source/Main.rs`               | calls `Initialize::Fn(Tier::Rest)`                                                                       |
| Binary  | `Element/Grove/Source/main.rs`              | calls `Initialize::Fn(Tier::Grove)` after `CLI::parse`                                                   |
| Binary  | `Element/SideCar/Source/main.rs`            | sync `main` spawns a short-lived `tokio::Runtime` to call `Initialize::Fn(Tier::SideCar)`                |
| Binary  | `Element/SideCar/Source/Download.rs`        | `Tier::SideCar` (vendoring binary)                                                                       |
| Library | `Element/Echo/Source/Library.rs`            | linked into `Mountain`. Emits via `CommonLibrary::Telemetry::CaptureEvent::Fn`, inherits `Mountain` tier |
| Library | `Element/Mist/Source/Library.rs`            | linked into `Mountain` and `Air`. Same emission path                                                     |
| Worker  | `Element/Worker/Source/Telemetry/Bridge.ts` | `TypeScript` service worker. Loaded by `Element/Worker/Source/Worker.ts` install and activate hooks      |

All four binary entry points were verified by their `Initialize::Fn(Tier::...)`
calls. `Element/Worker/Source/Worker.ts` imports `./Telemetry/Bridge.js` lazily
inside the `__DEV__` branch.

```mermaid
graph TB
    Common[Common Telemetry library] --> Air[Air binary]
    Common --> Rest[Rest binary]
    Common --> Grove[Grove binary]
    Common --> SideCar[SideCar binary]
    Common --> Echo[Echo library]
    Common --> Mist[Mist library]
    Common --> Mountain[Mountain binary]
    Worker[Worker service worker] --> OTLP
    Mountain --> OTLP
    Air --> OTLP[OTLP collector]
    Rest --> OTLP
    Grove --> OTLP
```

---

## Cargo Configuration ⚙️

```toml
# Each Rust sidecar
Common = { workspace = true }
```

`Common` is declared as a workspace dependency in `Element/Air/Cargo.toml` and
`Element/Mountain/Cargo.toml`. `posthog-rs` is no longer declared or called.

---

## Tier Identification 🧩

`Element/Common/Source/Telemetry/Tier.rs` defines the identifier.

```rust
pub enum Tier {
    Mountain, Air, Echo, Rest, Grove, Mist, SideCar, Common,
}
```

| Variant    | Wire string |
| ---------- | ----------- |
| `Mountain` | `mountain`  |
| `Air`      | `air`       |
| `Echo`     | `echo`      |
| `Rest`     | `rest`      |
| `Grove`    | `grove`     |
| `Mist`     | `mist`      |
| `SideCar`  | `sidecar`   |
| `Common`   | `common`    |

- The `Tier` is registered once via `Initialize::Fn(Tier::X)`.
- Every `Capture*::Fn` reads it.
- The tier stamps `$tier` and `$component` automatically.

---

## Mountain Dual-Init 🔌

`Mountain` runs both init paths.

| Path                                                       | Purpose                                           |
| ---------------------------------------------------------- | ------------------------------------------------- |
| `Binary/Build/PostHogPlugin/Initialize::Fn`                | compile-baked plugin for the tree-shake guarantee |
| `CommonLibrary::Telemetry::Initialize::Fn(Tier::Mountain)` | shared client for linked library code             |

`Element/Mountain/Source/Binary/Main/Entry.rs` calls both.

- `HydrateRuntimeEnvironment::Fn` runs before `PostHogPlugin::Initialize::Fn`.
- `CommonLibrary::Telemetry::Initialize::Fn(Tier::Mountain)` runs after it.
- Library code linked into `Mountain`, namely `Echo` and `Mist`, emits through
  the same client.
- Those events are tagged `$tier=mountain`.

---

## Worker 📋

The `Worker` bridge uses build-baked values and the service-worker native
`fetch` API.

- It does not load `posthog-js`.
- It does not use Node `https`.
- It is loaded lazily inside the `__DEV__` branch.
- `astro build` with `NODE_ENV=production` drops it entirely.

The current `.env.Land.Telemetry` keys for the collector are `Pipe` and `Emit`.
The older `OTLPEndpoint`/`OTLPEnabled` names and `.env.Land.PostHog*` files are
historical.

`Element/Worker/Source/Worker.ts` emits `land:worker:install` and
`land:worker:activate` through the bridge.

---

## Library Crates 🧩

`Echo`, `Mist`, and `Common` are linked into `Mountain`. `Mist` is linked into
`Air` as well.

- They never run as standalone processes.
- They never call `Initialize::Fn`.
- They emit through `CommonLibrary::Telemetry::CaptureEvent::Fn(name, props)`.
- The resulting events are tagged with the parent process's tier.
- The event `name` disambiguates the source.

```rust
// Inside Echo, running in Mountain:
CommonLibrary::Telemetry::CaptureEvent::Fn(
    "land:echo:queue:saturated",
    Some(vec![("queue_depth", "1024")]),
);
// Event arrives in PostHog with $tier=mountain, name=land:echo:*.
```

---

## Cross-Tier Joining 🌐

Every `PostHog` event carries `$trace_id` where the `Tier` ran an `OTLP` span.

- `Cocoon`'s bridge sets it via `Event::SetTraceIdentifier` from
  `OTLPBridge.TraceIdentifier()`.
- `Common`'s `EmitOTLPSpan::Fn` uses one `OTLP_TRACE_ID` per process.
- All spans from one `Air`, `Rest`, or `Grove` boot roll into one `Jaeger`
  trace.

```mermaid
graph LR
    T[Tier boot] --> S[EmitOTLPSpan]
    S --> I[OTLP_TRACE_ID]
    I --> P[PostHog event trace_id]
    S --> J[Jaeger trace]
    P --> J
```

---

## Profile Coverage 📊

Some build profiles intentionally skip whole tiers. The `Tier Coverage`
dashboard shows zero counts for those. That is correct behaviour, not a bug.

| Profile                                       | Mountain | Cocoon | Sky | Air | Notes                                                            |
| --------------------------------------------- | -------- | ------ | --- | --- | ---------------------------------------------------------------- |
| `debug` / `debug-mountain` / `debug-electron` | Yes      | Yes    | Yes | Yes | Full stack                                                       |
| `debug-cocoon-headless`                       | Yes      | Yes    | No  | Yes | `Render=false` skips `Wind` preload and `Sky` telemetry          |
| `debug-mountain-only`                         | Yes      | No     | Yes | Yes | `Spawn=false` skips `Cocoon`                                     |
| `debug-kernel`                                | Yes      | No     | No  | Yes | `Spawn=false` and `Render=false`                                 |
| `debug-electron-minimal`                      | Yes      | Yes    | Yes | Yes | `Skip=true` skips built-in extensions only. Telemetry unaffected |

`Maintain/Debug/Build.sh --help` lists these profiles and sets the `Skip`,
`Spawn`, and `Render` switches.

`Mountain`'s `Element/Mountain/Source/Binary/Main/Entry.rs` always initialises
both `PostHogPlugin::Initialize` and
`CommonLibrary::Telemetry::Initialize::Fn(Tier::Mountain)` regardless of
profile, so the kernel-only debug binary still produces a full `$tier=mountain`
event stream.

---

## Adding a Sidecar 🚀

1. Add `Common = { workspace = true }` to `Element/<New>/Cargo.toml`.
2. Add a variant to the `Tier` enum in
   `Element/Common/Source/Telemetry/Tier.rs`.
3. Call `CommonLibrary::Telemetry::Initialize::Fn(Tier::<New>).await` from the
   binary's `Main` or async entry.
4. Optional: add a tile to the `Tier Coverage` dashboard pointing at
   `event LIKE 'land:<new>:%'`.

Everything else comes from the shared layer.

- Environment propagation from `Mountain`.
- `OTLP` fan-in.
- `$tier` tagging.
- Dashboard rollups.
- Production tree-shake.

---

## Related Documentation 📖

- [Overview](Overview.md) - the two-pipe telemetry design.
- [Effect-OTel](Effect-OTel.md) - the `Effect` span integration pattern.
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

# Shim: Deep-Shim Interception System

[`Land`][Land] 🏞️ intercepts `VS Code` events at both the `JavaScript` engine
level and the application service level, enabling complete bidirectional
visibility, event swallowing, and service redirection to [`Land`][Land] 🏞️
native ecosystem.

The tracked shim lives in `Element/Wind/Source/Shim/` and is gated by `TierShim`
(default `None`). `SwallowMap.loadDefaults()` reads the generated `Swallow/*`
policy rows of `Element/Wind/Source/Transport/Generated/DispatchGraph.ts` (owned
by `Maintain Codegen Transport`). [`Mountain`][Mountain] ⛰️'s Rust-side shim
lives in `Element/Mountain/Configuration/Source/Shim/` (`Gate`, `NativeBus`,
`SwallowMap`) and evaluates the swallow decision at the IPC boundary.

---

## Table of Contents 📋

1. [Architecture Overview](#architecture-overview)
2. [Shim Boot Sequence](#shim-boot-sequence)
3. [Shim Modules](#shim-modules)
4. [Coverage Shim (Service Interception)](#coverage-shim-service-interception)
5. [SwallowMap: Decision Engine](#swallowmap-decision-engine)
6. [Performance Impact](#performance-impact)
7. [Feature Gate System](#feature-gate-system)
8. [Per-Element Architecture](#per-element-architecture)
9. [Related Documentation](#related-documentation)

---

## Architecture Overview 🏗️

The `shim` layer sits between the `VS Code` workbench and the [`Land`][Land] 🏞️
service tree, intercepting events at two levels:

```mermaid
graph TB
    subgraph WORKBENCH["VS Code workbench (Sky renderer)"]
        W["MountainIPCInvoke calls, DOM listeners, timers"]
    end
    subgraph WIND["WIND SHIM (TypeScript)"]
        IPC["IPCInterceptor"]
        SM["SwallowMap"]
        RB["RedirectBus"]
        SR["ServiceRedirects / QuickInputRedirect"]
        EV["EventInterceptor / AsyncProxy"]
        G["Gate (TierShim)"]
    end
    subgraph MOUNTAIN["MOUNTAIN SHIM (Rust)"]
        MG["Gate (compile-time TierShim)"]
        MSM["SwallowMap rules"]
        NB["NativeBus"]
    end
    W --> IPC
    IPC --> SM
    SM -->|SWALLOW / MIXED| RB
    RB --> SR
    IPC -->|PASSTHROUGH| MOUNTAIN
    W --> EV
    EV --> RB
    MOUNTAIN --> MG
    MG --> MSM
    MSM --> NB
```

The two layers build on each other:

- The [`Wind`][Wind] 🍃 shim (`Element/Wind/Source/Shim/`) is the TypeScript
  interception layer: `SwallowMap` decides, `RedirectBus` routes,
  `IPCInterceptor` gates `MountainIPCInvoke`, `EventInterceptor` redirects
  swallowed DOM listeners, `AsyncProxy` batches zero-delay timers, and
  `ServiceRedirects` / `QuickInputRedirect` answer swallowed IPC families.
- The [`Mountain`][Mountain] ⛰️ shim
  (`Element/Mountain/Configuration/Source/Shim/`) is the Rust-side gate and
  dispatch: `Gate` answers from the compile-time `TierShim` value, `SwallowMap`
  matches the built-in rule table, and `NativeBus` handles swallowed file,
  terminal, status bar, search and dialog calls directly (dialogs delegate to
  the native dialog implementation).

---

## Shim Boot Sequence 🚀

`Element/Wind/Source/Service/TauriMainProcessService/Service/TauriMainProcessService.ts`
activates the shim when `Gate.IsEnabled` is true:

1. `SwallowMap.loadDefaults()` loads the generated rules synchronously before
   any `IPCInterceptor` decision.
2. `EventInterceptor` registers the Mountain-forwarding `ServiceRedirects`
   handlers and, at `Own`/`Preempt`, replaces
   `EventTarget.prototype.addEventListener` for swallowed event types.
3. `AsyncProxy` wraps the global async primitives.
4. `QuickInputRedirect` registers the `quickInput:*` / `quickpick:*` handlers.
5. `TauriMountainDispatch` wraps its invoke through `createInterceptedInvoke`,
   so every `MountainIPCInvoke` passes through `IPCInterceptor` and
   `SwallowMap`.

```mermaid
sequenceDiagram
    participant BUNDLE as Workbench Bundle
    participant TMP as TauriMainProcessService
    participant SM as SwallowMap
    participant EV as EventInterceptor
    participant RB as RedirectBus
    participant IPC as IPCInterceptor
    participant MOUNTAIN as Mountain
    participant VSCode as VS Code Workbench

    BUNDLE->>TMP: construct MainProcessService
    alt TierShim != None
        TMP->>SM: loadDefaults() (Transport/Generated/DispatchGraph.ts)
        TMP->>EV: import EventInterceptor
        TMP->>RB: RegisterServiceRedirects / QuickInputRedirect
    end
    BUNDLE->>IPC: MountainIPCInvoke(method, params)
    IPC->>SM: decide(method, params)
    alt SWALLOW / MIXED
        IPC->>RB: route(method, params)
        RB-->>BUNDLE: Land result
    else PASSTHROUGH
        IPC->>MOUNTAIN: original invoke
        MOUNTAIN-->>BUNDLE: result
    else DISCARD
        IPC-->>BUNDLE: null
    end
```

---

## Shim Modules 🧩

| Module               | Path                                             | Role                                                                                                                                                   |
| -------------------- | ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `SwallowMap`         | `Element/Wind/Source/Shim/SwallowMap.ts`         | Pattern-matching decision engine over the generated rules; `decide(method, params?)` returns the first matching rule or `PASSTHROUGH`                  |
| `RedirectBus`        | `Element/Wind/Source/Shim/RedirectBus.ts`        | Registration and routing of handlers for swallowed IPC events                                                                                          |
| `IPCInterceptor`     | `Element/Wind/Source/Shim/IPCInterceptor.ts`     | Gates `MountainIPCInvoke` through `SwallowMap` and `RedirectBus` (`Intercept`, `createInterceptedInvoke`)                                              |
| `EventInterceptor`   | `Element/Wind/Source/Shim/EventInterceptor.ts`   | Registers service redirects; at `Own`/`Preempt` replaces `EventTarget.prototype.addEventListener` for swallowed event types                            |
| `AsyncProxy`         | `Element/Wind/Source/Shim/AsyncProxy.ts`         | Batches zero-delay timeouts; wraps the global async primitives when enabled                                                                            |
| `ServiceRedirects`   | `Element/Wind/Source/Shim/ServiceRedirects.ts`   | Forwards `configuration:*`, `keybinding:*`, `notification:*`, `product:*`, gallery, dialog, status-bar and theme families to [`Mountain`][Mountain] ⛰️ |
| `QuickInputRedirect` | `Element/Wind/Source/Shim/QuickInputRedirect.ts` | Answers `quickInput:showQuickPick` and `quickInput:showInputBox` through the workbench QuickInput service                                              |
| `NetworkProxy`       | `Element/Wind/Source/Shim/NetworkProxy.ts`       | No-op; [`Rest`][Rest] ⛱️ owns telemetry endpoint blocking and `vscode-file://`                                                                         |
| `Gate`               | `Element/Wind/Source/Shim/Gate.ts`               | `TierShim` predicates (`IsEnabled`, `IsProxy`, `IsReplace`, `IsOwn`, `IsPreempt`)                                                                      |
| `Type`               | `Element/Wind/Source/Shim/Type.ts`               | Shared `ShimLevel`, action, rule and decision types                                                                                                    |

`Element/Wind/Source/Transport/Generated/DispatchGraph.ts` is generated by
`Maintain Codegen Transport`; its `Swallow/*` policy rows list every built-in
rule family.

---

## Coverage Shim (Service Interception) 🔌

The `Coverage Shim` intercepts at the IPC and DOM boundary, swallows the event,
and routes it to the [`Land`][Land] 🏞️ service tree. `VS Code` never sees the
swallowed event:

- No waterfall
- No double-processing
- No internal cascade

### Architecture 🏗️

```mermaid
graph TB
    subgraph USER["User Interaction"]
        CLICK["Click / Typing / Gesture"]
        IPC["Tauri IPC invoke()"]
        SCHEME["Protocol request"]
    end
    subgraph SHIM["LAND SHIM LAYER"]
        IPC_SHIM["IPC Interceptor"]
        EVENT_SHIM["Event Interceptor"]
        SWALLOW_MAP["SwallowMap"]
        PASS_THROUGH["PassThrough Gate"]
        REDIRECT["Redirect Bus"]
        TO_WIND["to Wind services"]
        TO_COCOON["to Cocoon handlers"]
        TO_MOUNTAIN["to Mountain dispatch"]
    end
    USER --> IPC_SHIM
    USER --> EVENT_SHIM
    USER --> SCHEME
    IPC_SHIM --> SWALLOW_MAP
    EVENT_SHIM --> SWALLOW_MAP
    SWALLOW_MAP -->|"swallow and redirect"| REDIRECT
    SWALLOW_MAP -->|"pass through"| PASS_THROUGH
    REDIRECT --> TO_WIND
    REDIRECT --> TO_COCOON
    REDIRECT --> TO_MOUNTAIN
    PASS_THROUGH --> RENDERER["VS Code Renderer (DOM surface only)"]
```

### Interceptor Types 🔌

| Interceptor           | Location                                                                                 | Purpose                                                                                                                                                                                                                     |
| --------------------- | ---------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `IPC Interceptor`     | `Element/Wind/Source/Shim/IPCInterceptor.ts`                                             | Intercepts every `invoke("MountainIPCInvoke")`                                                                                                                                                                              |
| `Event Interceptor`   | `Element/Wind/Source/Shim/EventInterceptor.ts`                                           | Redirects swallowed DOM `addEventListener` listeners to `RedirectBus`                                                                                                                                                       |
| `Service Interceptor` | `Element/Wind/Source/Shim/ServiceRedirects.ts`                                           | Answers swallowed IPC families by forwarding to [`Mountain`][Mountain] ⛰️                                                                                                                                                   |
| `Scheme Interceptor`  | `Element/Mountain/Configuration/Source/Binary/Build/Builder/Scheme/LandSchemeHandler.rs` | Intercepts `land://` protocol requests; [`Rest`][Rest] ⛱️'s `Element/Rest/Configuration/Source/Rewrite/Polyfill/FileProtocol.ts` serves `vscode-file://`, `vscode-userdata://`, `vscode-resource://` and `vscode-remote://` |
| `Native Bus`          | `Element/Mountain/Configuration/Source/Shim/NativeBus.rs`                                | Directly handles swallowed file, terminal, status bar, search and dialog calls                                                                                                                                              |

---

## SwallowMap: Decision Engine 🗺️

Every intercepted `IPC` call passes through the `SwallowMap`, which decides
between four outcomes:

- Swallow: route to [`Land`][Land] 🏞️
- Pass through: let `VS Code` handle
- Mix: both, with [`Land`][Land] 🏞️ gatekeeping the response
- Discard: drop the call and return `null`

### Decision Matrix 🗺️

| IPC family / method                                 | Action      | Redirect To               | VS Code sees?            |
| --------------------------------------------------- | ----------- | ------------------------- | ------------------------ |
| `MountainIPCInvoke`                                 | SWALLOW     | [`Mountain`][Mountain] ⛰️ | No (forwarded unchanged) |
| `$setStatusBarMessage` / `$disposeStatusBarMessage` | SWALLOW     | [`Wind`][Wind] 🍃         | No                       |
| `statusbar:*`                                       | SWALLOW     | [`Wind`][Wind] 🍃         | No                       |
| `$scm:` / `scm:`                                    | SWALLOW     | [`Cocoon`][Cocoon] 🦋     | No                       |
| `configuration:*`                                   | SWALLOW     | [`Wind`][Wind] 🍃         | No                       |
| `dialog:*`, `showOpenDialog`, `showSaveDialog`      | SWALLOW     | [`Mountain`][Mountain] ⛰️ | No                       |
| `file:*`                                            | SWALLOW     | [`Mountain`][Mountain] ⛰️ | No                       |
| `keybinding:*`                                      | SWALLOW     | [`Wind`][Wind] 🍃         | No                       |
| `notification:*`                                    | SWALLOW     | [`Wind`][Wind] 🍃         | No                       |
| `output:*`, `sky:output`                            | SWALLOW     | [`Mountain`][Mountain] ⛰️ | No                       |
| `product:*`                                         | SWALLOW     | [`Mountain`][Mountain] ⛰️ | No                       |
| `quickInput:*`, `quickpick:*`                       | SWALLOW     | [`Wind`][Wind] 🍃         | No                       |
| `search:*`                                          | SWALLOW     | [`Mountain`][Mountain] ⛰️ | No                       |
| `telemetry:*`                                       | DISCARD     | `None`                    | No                       |
| `terminal:*`                                        | SWALLOW     | [`Mountain`][Mountain] ⛰️ | No                       |
| `theme:*`, `workbenchTheme:*`                       | SWALLOW     | [`Wind`][Wind] 🍃         | No                       |
| `extensionGallery:*`, `extensionsGallery:*`         | SWALLOW     | [`Wind`][Wind] 🍃         | No                       |
| `workspace:find`                                    | SWALLOW     | [`Mountain`][Mountain] ⛰️ | No                       |
| any unmatched method                                | PASSTHROUGH | `None`                    | Yes                      |

[`Mountain`][Mountain] ⛰️'s `SwallowMap`
(`Element/Mountain/Configuration/Source/Shim/SwallowMap/Decide.rs`) evaluates
the same families at the IPC boundary; `search:*` is not swallowed there so the
request reaches `SearchRouter` (`FindInFiles` / `FindFiles`) instead of the
`NativeBus` ack.

### Decision Flow 🌐

```mermaid
sequenceDiagram
    participant U as User
    participant T as Tauri IPC
    participant IS as IPC Shim
    participant SM as SwallowMap
    participant RB as Redirect Bus
    participant W as Wind Services
    participant M as Mountain
    participant VS as VS Code Engine

    U->>T: invoke("MountainIPCInvoke", {method, params})
    T->>IS: intercept(method, params)
    IS->>SM: decide(method, params)

    alt Swallow to Wind
        SM-->>IS: SWALLOW to Wind
        IS->>RB: route(method, params)
        RB->>W: process via Wind services
        W-->>U: result
        Note over VS: VS Code NEVER sees this event
    else Swallow to Mountain
        SM-->>IS: SWALLOW to Mountain
        IS->>M: original invoke()
        M-->>U: result
    else Swallow to Cocoon
        SM-->>IS: SWALLOW to Cocoon
        IS->>M: invoke("cocoon:request", [method, params])
        M-->>U: result
    else Pass Through
        SM-->>IS: PASSTHROUGH
        IS->>VS: original invoke()
        VS-->>U: result
    else Discard
        SM-->>IS: DISCARD
        IS-->>U: null
    end
```

---

## Performance Impact ⚡

### Build-Time Gating 📊

`TierShim=None` (the default) folds `Gate.IsEnabled` to `false` at build time:
the shim modules are eliminated at build time and `createInterceptedInvoke`
passes the invoke straight through. A build with the shim enabled pays one
first-match rule evaluation in `SwallowMap.decide` per intercepted
`MountainIPCInvoke` call, plus a `RedirectBus` dispatch for swallowed methods.

### Active Shim Cost ⚡

| Layer                | Per-Call Work                                                                                                   | When Active                                                            |
| -------------------- | --------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `IPCInterceptor`     | `SwallowMap.decide` (prefix or regex match over generated rules) plus `RedirectBus.route` for swallowed methods | `TierShim` other than `None`                                           |
| `EventInterceptor`   | Registers service redirects; patches `addEventListener` only for swallowed event types                          | `Proxy` and deeper for redirects; `Own`/`Preempt` for DOM interception |
| `AsyncProxy`         | Queues zero-delay timeouts into one batch; other timers delegate to the captured originals                      | `TierShim` other than `None`                                           |
| `QuickInputRedirect` | Registers `quickInput:showQuickPick` / `quickInput:showInputBox` handlers                                       | `TierShim` other than `None`                                           |

`AsyncProxy` batches zero-delay timeouts to reduce scheduling churn;
`requestAnimationFrame` and `requestIdleCallback` wrappers are passthroughs.

---

## Feature Gate System ⚙️

All `shim` functionality is gated behind build-time flags:

### Compile-Time Flags ⚙️

```typescript
const Level = __LandTier_Shim__; // 'None' | 'Proxy' | 'Replace' | 'Own' | 'Preempt'
```

`Element/Wind/Source/Shim/Gate.ts` reads the build-time `__LandTier_Shim__`
define when the compiler substituted it, else the resolved route tiers
(`ShimLevelOf(WindRoute)`), else `"None"`. [`Mountain`][Mountain] ⛰️'s
`Element/Mountain/Configuration/Source/Shim/Gate.rs` answers every gate from the
compile-time `env!("TierShim")` value.

### TierShim Setting ⚙️

| Variable   | Default | Description                            |
| ---------- | ------- | -------------------------------------- |
| `TierShim` | `None`  | Master switch (`None` = zero overhead) |

`TierShim` is a build-time environment value baked into the `__LandTier_Shim__`
define and [`Mountain`][Mountain] ⛰️'s `env!("TierShim")`; there is no runtime
override.

### Tier Values ⚙️

The `TierShim` values are `None`, `Proxy`, `Replace`, `Own`, and `Preempt`.
`Element/Wind/Source/Shim/Gate.ts` exposes one predicate per level: `IsEnabled`
(`Level !== "None"`), `IsProxy`, `IsReplace` (`Replace`, `Own`, `Preempt`),
`IsOwn` (`Own`, `Preempt`) and `IsPreempt`.

- `None`: `Gate.IsEnabled` is false; `IPCInterceptor` passes every invoke
  through and the shim modules are eliminated at build time.
- `Proxy`: `Gate.IsEnabled` is true; `SwallowMap`, `IPCInterceptor`,
  `ServiceRedirects`, `AsyncProxy` and `QuickInputRedirect` run;
  `EventInterceptor` does not patch `addEventListener`.
- `Replace`: `Gate.IsReplace` is true; the same modules run as at `Proxy`.
- `Own`: `Gate.IsOwn` is true; `EventInterceptor` replaces
  `EventTarget.prototype.addEventListener` for swallowed event types.
- `Preempt`: `Gate.IsPreempt` is true and `Gate.IsOwn` is also true;
  [`Land`][Land] 🏞️ owns the `BrowserMain.open()` gate.

[`Mountain`][Mountain] ⛰️'s `Element/Mountain/Configuration/Source/Shim/Gate.rs`
checks the baked `Enabled` predicate for the IPC pre-check
(`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs`)
and for the Track shim priority
(`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Shim/Matches.rs`).

`Element/Wind/Source/Transport/Generated/DispatchGraph.ts` and
`.env.Land.Shim.Sample` document the rule families and tier overrides.

## Per-Element Architecture 🧩

Each `Element` implements a different part of the `shim` system:

| Element                   | Role                     | Key Files                                                                                                                                                                              |
| ------------------------- | ------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`Wind`][Wind] 🍃         | Coverage hub             | `Element/Wind/Source/Shim/`: `SwallowMap`, `RedirectBus`, `IPCInterceptor`, `EventInterceptor`, `NetworkProxy`, `AsyncProxy`, `QuickInputRedirect`, `ServiceRedirects`, `Gate`, `Type` |
| [`Cocoon`][Cocoon] 🦋     | No shim-specific modules | Hosts the vanilla extension host in-process; the `vscode` API is stock                                                                                                                 |
| [`Mountain`][Mountain] ⛰️ | Rust-side `SwallowMap`   | `Element/Mountain/Configuration/Source/Shim/` (`Gate`, `NativeBus`, `SwallowMap`), `IPC`-level routing and native dispatch                                                             |
| [`Sky`][Sky] 🌌           | `UI` integration         | No shim-specific modules; receives events from [`Mountain`][Mountain] ⛰️ through `SkyBridge`                                                                                           |
| [`Worker`][Worker] 🍩     | Service worker           | No shim-specific modules, not affected by engine hooks                                                                                                                                 |

Elements not listed above ([`Air`][Air] 🪁, [`Cache`][Cache] 📦,
[`Common`][Common] 🧑🏻‍🏭, [`Echo`][Echo] 📣, [`Exchange`][Exchange] 🔁,
[`Grove`][Grove] 🌳, [`Maintain`][Maintain] 💪🏻, [`Mist`][Mist] 🌫️,
[`Rest`][Rest] ⛱️, [`SideCar`][SideCar] 🚃, [`Vine`][Vine] 🌿,
[`Water`][Water] 💧) support the `shim` system but have no shim-specific
modules. Events are routed through [`Wind`][Wind] 🍃 / [`Mountain`][Mountain] ⛰️
/ [`Cocoon`][Cocoon] 🦋.

---

## Related Documentation 📖

- [Polyfills][Polyfills]: `Preload` shim, `SkyBridge`, [`Cocoon`][Cocoon] 🦋
  prelude
- [EditorCore][EditorCore]: workbench adaptation and service layer
- [BuildPipeline][BuildPipeline]: build-time transforms and injections
- [Architecture][Architecture]: system architecture
- [InterComponentProtocol][InterComponentProtocol]: `gRPC` protocol
  specification

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
[Water]: https://github.com/CodeEditorLand/Water
[Polyfills]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Polyfills.md
[EditorCore]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EditorCore.md
[BuildPipeline]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[Architecture]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Architecture.md
[InterComponentProtocol]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md

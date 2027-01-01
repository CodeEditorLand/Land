# Workflow Example #11: Tier-Gated Implementation Selection

**Goal:**

- Every capability with more than one viable implementation lives in the
  codebase simultaneously.
    - File-system access through gRPC versus native `tokio`.
    - Glob compilation in JavaScript versus `globset` in Rust.
    - Extension-host IPC routed to [`Mountain`][Mountain] ⛰️ Rust versus
      [`Cocoon`][Cocoon] 🦋 Node.js.
- The active path is selected through `.env.Land`, with `.env.Land.Sample` as
  the committed default and `.env.Land.<Flavor>` overlays for whole-set flips.
- Builds resolve the tier set at build time through `Maintain Build`, with
  `--Variant` selecting one shell variant, `--Profile` selecting a build profile
  and `--Flavor` selecting overlays.
- Call sites are never duplicated.
- The default tier is never regressed.
- The workflow documents how `.env.Land` propagates into
  [`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋, [`Wind`][Wind] 🍃 and
  [`Sky`][Sky] 🌌, and how each Element reads the resolved tier at run time.

The system is the foundation for:

- Testing upgrades.
- Keeping fallback paths warm.
- Bisecting regressions to a specific implementation tier.

The workflow is a build-plus-runtime contract: `Maintain Build` resolves the
tier set from `.env.Land*` at build time, each Element receives the resolved
values in its build (Rust `cargo:rustc-env` constants, generated TypeScript
`Tier.ts`, Astro `import.meta.env` mapping) and dispatch arms read the baked
constant at run time, with runtime overrides where the capability defines one.

---

## Table of Contents 📑

1. [Flow Map](#flow-map)
2. [Phase 1: Authoring the Tier Set](#phase-1-authoring-the-tier-set)
3. [Phase 2: Build-Time Propagation](#phase-2-build-time-propagation)
4. [Phase 3: Mountain - Rust Compile-Time and Runtime Propagation](#phase-3-mountain---rust-compile-time-and-runtime-propagation)
5. [Phase 4: Cocoon - Bundle Defines and Runtime Dispatch](#phase-4-cocoon---bundle-defines-and-runtime-dispatch)
6. [Phase 5: Wind and Sky - Webview Dispatch](#phase-5-wind-and-sky---webview-dispatch)
7. [Phase 6: Adding a New Tier](#phase-6-adding-a-new-tier)
8. [Failure Modes](#failure-modes)
9. [Related Source Files](#related-source-files)
10. [Related Documentation](#related-documentation)

---

## Flow Map 🗺️

```mermaid
sequenceDiagram
    participant DevFile as .env.Land / .env.Land.Sample
    participant Overlay as .env.Land.<Flavor>
    participant Build as Maintain Build<br/>(--Variant / --Profile / --Flavor)
    participant Script as Maintain Script Environment
    participant Codegen as Maintain Codegen Tier
    participant MountainBuild as Maintain Mountain transaction
    participant Cargo as Cargo / Mountain build
    participant Cocoon as Cocoon BundlePlan
    participant Wind as Wind Utility/Tier.ts
    participant Sky as Sky astro.config.ts

    DevFile->>Build: Base tier set
    Overlay->>Build: --Flavor overlays joined by +
    Build->>Codegen: Maintain Codegen Sync -> Maintain Codegen Tier
    Codegen->>Wind: write generated Utility/Tier.ts
    Build->>Script: resolve Tier / Product / Network sections
    Script->>Script: emit CocoonTierDefine JSON
    Script->>Cocoon: CocoonTierDefine
    Script->>MountainBuild: resolved environment and CargoFeatures
    MountainBuild->>Cargo: write Generated/Rest/Environment.rs<br/>cargo:rustc-env Tier* values
    Build->>Sky: Variant / Profile / Flavor environment
    Sky->>Sky: map every Tier* env var to import.meta.env.Tier*
    Cocoon->>Cocoon: BundlePlan.ts merges tier defines
    Note over Mountain,Wind: Build complete - each Element<br/>carries the resolved tier set.

    Mountain->>Mountain: LandFixTier::LogResolvedTiers()<br/>[LandFix:Tier] Key=Value
    Wind->>Wind: Utility/Tier.ts default export<br/>logs resolved set
```

---

## Phase 1: Authoring the Tier Set 📝

1. **Canonical source of truth
   ([`.env.Land.Sample`](https://github.com/CodeEditorLand/Land/blob/Current/.env.Land.Sample)).**
    - Every capability participating in tier gating has exactly one row in
      `.env.Land.Sample`.
    - The row has the form `Tier<Capability>=<Value>`.
    - `.env.Land.Sample` is committed and represents the compiled-in defaults.
    - A per-machine `.env.Land` may override any line. It is gitignored; the
      tracked `.env.Land.*` overlays carry the team and flavor baselines.
    - The generated `Tier` object in `Element/Wind/Source/Utility/Tier.ts` is
      derived from the one capability table in
      `Element/Maintain/CodegenTier/Source/Output/Tier/Table/Capabilities.rs`.

    **Infrastructure tiers** select compile-time implementation variants.

| Domain      | Variable                  | Default             | Other values                            |
| ----------- | ------------------------- | ------------------- | --------------------------------------- |
| Transport   | `TierRemoteProcedureCall` | `gRPC`              | `SharedMemory`                          |
| Transport   | `TierHTTPProxy`           | `HandRolled`        | `Hyper`                                 |
| Transport   | `TierLogger`              | `Standard`          | `Ring`                                  |
| File system | `TierFileSystem`          | `Layer2`            | `Layer3`, `Layer4`                      |
| File system | `TierFindFiles`           | `Layer3`            | `Layer4`                                |
| File system | `TierGlob`                | `JavaScript`        | `Native`                                |
| File system | `TierFileWatcher`         | `Layer4`            | `Stub`                                  |
| Assets      | `TierSchemeAssets`        | `Embedded`          | `FileSystem`, `Hybrid`                  |
| VS Code API | `TierConfiguration`       | [`Cache`][Cache] 📦 | `Eager`                                 |
| VS Code API | `TierDiagnostics`         | `Full`              | `Delta`                                 |
| VS Code API | `TierClipboard`           | `Layer3`            | `Layer4`, `Layer5`                      |
| VS Code API | `TierOpenExternal`        | `Layer3`            | `Layer4`                                |
| VS Code API | `TierDocumentMirror`      | `Full`              | `Lazy`                                  |
| Lifecycle   | `TierExtensionActivation` | `Parallel8`         | `Sequential`, `Parallel4`, `Parallel16` |
| Lifecycle   | `TierExtensionScan`       | `Sequential`        | `Parallel`                              |
| Lifecycle   | `TierModuleCache`         | `Simple`            | `Off`, `Shared`                         |
| Telemetry   | `TierTelemetry`           | `Synchronous`       | `Batched`, `Off`                        |

    **Per-subsystem routing tiers** are runtime-readable. [`Mountain`][Mountain] ⛰️ bakes them
    as `Tier*` constants through `cargo:rustc-env`; dispatch arms read the baked
    constant and prefer a runtime environment override through
    `TierRoutesToNode`.

| Variable               | Default                   | Routes                                                   |
| ---------------------- | ------------------------- | -------------------------------------------------------- |
| `TierIPC`              | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `NodeDeferred`, `Node`           |
| `TierTerminal`         | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierSCM`              | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierDebug`            | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierLanguageFeatures` | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierSearch`           | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierOutputChannel`    | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierNativeHost`       | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierTreeView`         | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierStorage`          | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierModel`            | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierTasks`            | `Node`                    | [`Mountain`][Mountain] ⛰️, `Node`, `WebSocket`           |
| `TierAuth`             | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain] ⛰️, `Node`, `WebSocket`           |
| `TierEncryption`       | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierExtensionHost`    | `Process`                 | `Process`, `Disabled`                                    |
| `TierWebSocket`        | `Disabled`                | `Disabled`, [`Mountain`][Mountain] ⛰️, [`Mist`][Mist] 🌫️ |

    `TierShim` is a separate build-time switch baked as `env!("TierShim")` in
    `Element/Mountain/Configuration/Source/Shim/Gate/Tier.rs` and as the
    `__LandTier_Shim__` define in [`Wind`][Wind] 🍃; it is not part of the generated
    `Tier` capability object. Its values are `None`, `Proxy`, `Replace`, `Own`
    and `Preempt`.

    **Notable entries:**

    - `TierIPC` is the global IPC routing switch.
        - [`Wind`][Wind] 🍃's `TauriMainProcessService` reads `TierIPC` at module
          initialisation time.
        - It selects one of three dispatch paths.
            - [`Mountain`][Mountain] ⛰️, the default: all calls go directly to [`Mountain`][Mountain] ⛰️
              through `@tauri-apps/api` `invoke`.
            - `NodeDeferred`: [`Mountain`][Mountain] ⛰️ is tried first; on a miss or an
              `undefined` result the call falls through to [`Cocoon`][Cocoon] 🦋 through the
              `cocoon:request` bridge.
            - `Node`: all calls go directly to [`Cocoon`][Cocoon] 🦋; [`Mountain`][Mountain] ⛰️ is used only
              for window management and PTY.
    - `TierTasks` defaults to `Node`.
        - Task execution relies on [`Cocoon`][Cocoon] 🦋's extension-host task provider
          enumeration and execution.
    - `TierAuth` defaults to [`Mountain`][Mountain] ⛰️.
        - `auth:*` is served natively by Mountain's `Authentication::ContractAuthentication`
          (`Authentication::Wire`); Cocoon has no auth route, so an explicit
          `Node` override reaches Cocoon unmapped.
    - `TierSCM` defaults to [`Mountain`][Mountain] ⛰️.
        - [`Mountain`][Mountain] ⛰️ answers native SCM and git commands; with `TierSCM=Node`,
          `MountainIPCInvoke` forwards `scm:*` commands to [`Cocoon`][Cocoon] 🦋.

2. **Naming convention.** - Variables use `PascalCase` with the `Tier` prefix. -
Infrastructure values use `Layer2..Layer5`: - L2 is a round-trip RPC. - L3 is a
native in-language fallback. - L4 is a pure-Rust implementation. - L5 is an
OS-level integration. - For non-layered infrastructure, values use descriptive
labels such as `gRPC`, `SharedMemory`, `HandRolled` and `Hyper`. - Per-subsystem
routing values are one of [`Mountain`][Mountain] ⛰️, `Node`, `Process`,
`Disabled`, `WebSocket` or [`Mist`][Mist] 🌫️, according to the capability. - The
tables above show which set applies to each variable.

3. **Flavor overlays and build entry points.**
    - `Maintain Build` is the single build entry point. It accepts:
        - `--Variant <name>` to build one shell variant by name, resolving its
          workbench entry and tier set at build time.
        - `--Profile <name>` to build a configuration profile. Profiles include
          `debug`, `debug-electron`, `debug-mountain`, `production`, `release`,
          `web-browser`, `bundler-preparation`, `oxc-bundle` and `swc-bundle`,
          plus route profiles such as `debug-electron-bundled` and
          `debug-headless`.
        - `--Flavor <name>[+<name>...]` to select `.env.Land.<name>` overlays,
          joined by `+`. The known flavor overlays are `RustOnly`, `NodeFirst`,
          `Full` and `Bundled`; `RustOnly`, `NodeFirst` and `Full` are mutually
          exclusive.
    - The shipped flavor overlays are:
        - `.env.Land.RustOnly`: every subsystem routes to
          [`Mountain`][Mountain] ⛰️ Rust where a native implementation exists;
          [`Cocoon`][Cocoon] 🦋 still runs extension code that needs Node.js
          APIs.
        - `.env.Land.NodeFirst`: every API surface routes to
          [`Cocoon`][Cocoon] 🦋 Node.js; [`Mountain`][Mountain] ⛰️ becomes a
          thin IPC pass-through.
        - `.env.Land.Full`: native Rust where it exists, [`Mist`][Mist] 🌫️
          WebSocket is on for high-frequency calls, and `TierIPC=NodeDeferred`.
        - `.env.Land.Bundled`: the bundled-workbench overlay.
    - A shell variant selects default flavors when none are named:
        - `Node` -> `NodeFirst`.
        - `Mountain` / `Mountain/WebviewHost` -> `RustOnly`.
        - `Electron` -> `Full`.
        - `Bundled/Browser`, `Bundled/Electron`, `Bundled/Sessions` and
          `Bundled/Workbench` -> `Full` + `Bundled`.
        - Other shells -> no default overlay.
    - `--Flavor` applies `.env.Land.<name>` on top of the resolved base
      environment; `--Variant` resolves the shell, workbench entry, tier table
      and flavor digest; `--Profile` maps a profile to its route and overlay
      rows.

    **ProductFlavor encoding:** each flavor overlay sets `ProductFlavor` to a
    10-character code. The code encodes routing decisions in 5 two-char groups.

| Group | Encodes                                             | Values                                                                                                                      |
| ----- | --------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- |
| G1    | IPC mode and WebSocket                              | `IW`=IPC [`Mountain`][Mountain] ⛰️ + WS Disabled, `IF`=IPC NodeDeferred + WS [`Mist`][Mist] 🌫️, `IN`=IPC Node + WS Disabled |
| G2    | Tasks and Auth                                      | `TN`=Tasks Node + Auth Node + Encryption [`Mountain`][Mountain] ⛰️, `TA`=all [`Mountain`][Mountain]                         |
| G3    | Terminal and SCM and Debug                          | `MM`=all [`Mountain`][Mountain] ⛰️, `NN`=all Node                                                                           |
| G4    | Search, LanguageFeatures and OutputChannel          | `MM`=all [`Mountain`][Mountain] ⛰️                                                                                          |
| G5    | Storage, Model, TreeView, NativeHost and Encryption | `MM`=all [`Mountain`][Mountain] ⛰️                                                                                          |

    **Flavor reference:**

| Flavor                      | Code         | Identity            |
| --------------------------- | ------------ | ------------------- |
| Default (full)              | `IWTNMMMMMM` | `fiddee-IWTNMMMMMM` |
| RustOnly                    | `IWTAMMMMMM` | `fiddee-IWTAMMMMMM` |
| NodeFirst                   | `INTNNNNNNN` | `fiddee-INTNNNNNNN` |
| Full + [`Mist`][Mist] 🌫️ WS | `IFTNMMMMMM` | `fiddee-IFTNMMMMMM` |

    - Set `ProductFlavorLong=true` to use short human-readable names.
    - The flavor code is appended to every filesystem identity: the data
      folder, the URL protocol, and the binary identifier.
    - Each flavor therefore runs in complete isolation.

---

## Phase 2: Build-Time Propagation ⚙️

`Maintain Build` resolves the environment before any compilation starts.

1. **Environment resolution and overlay application.**
    - `Maintain Build` resolves `.env.Land` (falling through to
      `.env.Land.Sample` when `.env.Land` is absent) and the selected
      `.env.Land.<Flavor>` overlays.
    - The resolved environment is passed to the build transaction.
    - `Maintain Script Environment` resolves the tier environment through
      `CodegenProduct::Product::Environment`, prints the `Tier`, `Product` and
      `Network` sections, and prints `CargoFeatures` and `CocoonTierDefine`.
    - A one-off command such as `TierStorage=Node Maintain Build ...` wins for
      the keys the caller supplies.
    - The resolved tier set is echoed before the build starts, so CI logs show
      the exact configuration for each run.

2. **Cargo feature derivation.**
    - `CodegenTier::Output::Tier::Features::Fn` derives the comma-joined
      `CargoFeatures` from the resolved environment.
    - `CargoFeatures::Const` maps no tier value to a Cargo feature; tier values
      are runtime `Tier*` environment constants. The feature mapping table is
      the extension point when a future capability needs a compile-time Cargo
      feature.
    - [`Mountain`][Mountain] ⛰️'s build pipeline calls
      `Compositional::Environment::Emit::Emit_Tiers::Fn`, which emits tier
      defaults, tier feature cfgs for declared features, and every resolved
      `Tier*` value as `cargo:rustc-env`.

3. **[`Cocoon`][Cocoon] 🦋 tier define blob.**
    - `Maintain Script Environment` renders `CocoonTierDefine` as a JSON object
      of `__LandTier_<Capability>__` replacement tokens and their values
      (`Element/Maintain/Configuration/Source/Script/Build/Environment/Render/Define.rs`).
    - The tokens cover every `Tier*`, `Product*` and `Network*` entry in the
      resolved environment.
    - [`Cocoon`][Cocoon] 🦋's `Source/Configuration/BundlePlan.ts` parses the
      blob and merges it with `ResolveDefines` (the shared build defines from
      [`Wind`][Wind] 🍃) and the [`Cocoon`][Cocoon] 🦋 build, hosting, transport
      and variant defines.
    - `BundlePlan.ts` writes a `KEY=VALUE` define file; `Rest Bundle` (Rolldown)
      consumes that file. `Rest Compile` (OXC) compiles the
      [`Cocoon`][Cocoon] 🦋 sources.
    - New tiers added to `.env.Land` are picked up by the blob without a source
      change.

4. **[`Wind`][Wind] 🍃 and [`Sky`][Sky] 🌌 defines.**
    - `Maintain Codegen Tier` generates `Element/Wind/Source/Utility/Tier.ts`
      from the one capability table.
    - [`Sky`][Sky] 🌌's
      [`astro.config.ts`](https://github.com/CodeEditorLand/Sky/blob/Current/astro.config.ts)
      spreads `ResolveDefines(process.env)` and maps every `process.env` key
      that starts with `Tier` to `import.meta.env.<Key>` in the Vite `define`
      map.
    - [`Wind`][Wind] 🍃's generated `Tier.ts` reads
      `import.meta.env.Tier<Capability>` at build time, so the webview bundle
      carries the resolved values.
    - The wildcard sweep picks up new tiers without code changes.

---

## Phase 3: [`Mountain`][Mountain] ⛰️ - Rust Compile-Time and Runtime Propagation 🦀

[`Mountain`][Mountain] ⛰️ owns this phase.

1. **Build script (`Element/Mountain/Configuration/Build.rs`).**
    - `main()` runs `Maintain::Build::Transaction::Mountain::Fn(Root, IsDev)`
      and then `tauri_build::build()` unless this is a doc build or a Tauri dev
      run.
    - The [`Maintain`][Maintain] 💪🏻 transaction writes
      `Configuration/Generated/Rest/Environment.rs` through the
      `Config::Environment` step.
    - The generated file exposes `ALL`, `Get`, `Resolve` and `Tiers()`.
      `Resolve` reads the process environment first, then the generated table,
      and expands `$Key` / `${Key}` references depth-guarded at 16. `Tiers()`
      filters the `Tier*` rows.
    - `Emit_Tiers` emits compile-time defaults for every `Tier*` key discovered
      in the `.env.Land*` files, emits `cargo:rustc-env` for every resolved
      `Tier*` value, and watches each key for changes.

2. **Runtime dispatch in `MountainIPCInvoke`
   (`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs`).**
    - Per-subsystem dispatch arms read a baked constant such as `TierSCM::Const`
      (defined with `env!("TierSCM", "Mountain")`) and call
      `TierRoutesToNode(BakedConst, "TierSCM")`.
    - `TierRoutesToNode`
      (`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Tier/Routing/TierRoutesToNode.rs`)
      resolves the route tier: the runtime environment overrides the baked
      constant.
    - Dispatch arms gate on the result:

    ```rust
    "git:exec" | "git:clone" /* ... */
        if TierRoutesToNode(TierSCM, "TierSCM") =>
    {
        forward_to_cocoon!("scm", command, Arguments)
    },
    "git:exec" => { /* Mountain's native git handler */ },
    ```

    - The same pattern guards `terminal:*`, `storage:*`, `debug:*`, `search:*`,
      `tasks:*`, `auth:*`, `encryption:*` and the other subsystem groups with a
      native [`Mountain`][Mountain] ⛰️ handler.

3. **Boot banner (`Element/Mountain/Configuration/Source/LandFixTier.rs`).**
    - `LogResolvedTiers()` is called from
      `Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run.rs`
      before the Tokio runtime starts.
    - It iterates the generated `Tiers()` table and logs one
      `[LandFix:Tier] <Key>=<Value>` line per key.
    - The runtime environment wins over the baked value, so a shell export at
      launch still overrides without a rebuild.

---

## Phase 4: [`Cocoon`][Cocoon] 🦋 - Bundle Defines and Runtime Dispatch ⚙️

[`Cocoon`][Cocoon] 🦋 owns this phase.

1. **Bundle plan (`Element/Cocoon/Source/Configuration/BundlePlan.ts`).**
    - `node Configuration/BundlePlan.js <Variant> <DefineFile> <TargetFile> <On>`
      computes the bundle target for the selected content variant.
    - It builds the define table from `CocoonTierDefine`, `ResolveDefines`, the
      [`Cocoon`][Cocoon] 🦋 build/hosting/transport/variant defines and
      `NODE_ENV`.
    - It writes the define file and the `ENTRY`/`OUTFILE` target plan;
      `Rest Bundle` performs the bundling.
    - `Element/Cocoon/Source/Configuration/Variants.ts` owns the variant table:
      content variants (`Main`, `Child`, `Bridge`, `Hooks`, `Bundle`, `Source`),
      hosting variants (`ServerChild`, `CocoonChild`, `CocoonInProcess`,
      `WebWorker`, `WASM`, `None`) and transport variants (`Pipe`,
      `InheritedSocket`, `MessagePort`, `Bridge`, `Stdio`).
    - The default hosting path is single-process `CocoonInProcess`; the
      `Child`/`WebWorker`/`Stdio` variants remain available.
      `LAND_EXTHOST_CHILD=1` selects the `Child` content variant and
      `CocoonChild` hosting row;
      `Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Child.ts` is the
      child-host entry.
    - [`Cocoon`][Cocoon] 🦋's build uses `Rest Compile` (OXC) and `Rest Bundle`
      (Rolldown) through `Source/Configuration/{Route,Variants,BundlePlan}.ts`
      and `Configuration/BundlePlan.js`.

2. **Runtime dispatch.**
    - [`Cocoon`][Cocoon] 🦋 does not keep a hand-written `Tier` module; the
      resolved tier values reach its bundle through the `CocoonTierDefine`
      define map.
    - Extension-host code in the bundle uses the defines supplied by the build.
    - The generated TypeScript mirror for the webview side is
      `Element/Wind/Source/Utility/Tier.ts`; the extension-host side reads the
      same resolved values from its bundle defines.

---

## Phase 5: [`Wind`][Wind] 🍃 and [`Sky`][Sky] 🌌 - Webview Dispatch 🌐

[`Wind`][Wind] 🍃 and [`Sky`][Sky] 🌌 own this phase.

1. **`Wind/Source/Utility/Tier.ts`
   ([`Element/Wind/Source/Utility/Tier.ts`](https://github.com/CodeEditorLand/Wind/blob/Current/Source/Utility/Tier.ts)).**
    - The file is generated by `Maintain Codegen Tier`; do not edit it by hand.
    - It declares one union type per capability and a `Pick<...>(...)` table.
    - Resolution order: `globalThis.__LandTiers` first, then
      `import.meta.env.Tier<Capability>`, then the hard-coded default.
    - On first import, the module logs `[LandFix:Tier] Wind tier set resolved:`
      with the resolved object.
    - The source of truth is
      `Element/Maintain/CodegenTier/Source/Output/Tier/Table/Capabilities.rs`;
      the generator is `Element/Maintain/CodegenTier/Source/Output/Tier.rs`.

2. **[`Sky`][Sky] 🌌 define forwarding (`Element/Sky/astro.config.ts`).**
    - `ResolveDefines(process.env)` supplies the shared build defines.
    - The config maps every `process.env` key starting with `Tier` to
      `import.meta.env.<Key>` as a JSON string.
    - [`Wind`][Wind] 🍃's `Tier.ts` therefore sees the same tier values
      [`Mountain`][Mountain] ⛰️ and [`Cocoon`][Cocoon] 🦋 received.

3. **Cross-Element agreement.**
    - [`Mountain`][Mountain] ⛰️ logs one `[LandFix:Tier] <Key>=<Value>` line per
      key.
    - [`Wind`][Wind] 🍃 logs one `[LandFix:Tier] Wind tier set resolved:`
      object.
    - The two logs must agree for each capability. A mismatch means one build
      tool read a different environment or a polyfill failed to populate
      `globalThis.__LandTiers`.
    - Both are grep-able from the boot log.

---

## Phase 6: Adding a New Tier ➕

1. **Declare the capability.**
    - Add a row to `.env.Land.Sample` and `.env.Land` with the default value.
    - Add the capability to the `Capabilities` table in
      `Element/Maintain/CodegenTier/Source/Output/Tier/Table/Capabilities.rs`
      with its allowed values and default.
    - The generated `Wind/Source/Utility/Tier.ts` is produced by
      `Maintain Codegen Tier` from that table; do not edit the generated file by
      hand.

2. **Add to `turbo.json`.**
    - Add the variable name to `globalEnv`.
    - Turbo then treats it as a cache-invalidating input.
    - `CocoonTierDefine` is already listed in `globalEnv`.

3. **Bake the default in [`Mountain`][Mountain] ⛰️.**
    - Add the default and the allowed values to the capability table so
      `Emit_Tiers` discovers the key from `.env.Land*` and writes it into
      `Configuration/Generated/Rest/Environment.rs`.
    - If the new tier should gate a Cargo feature:
        - Add the feature to `Mountain/Cargo.toml [features]`.
        - Add the matching `(Key, Value, Feature)` row to
          `Element/Maintain/CodegenTier/Source/Output/Tier/CargoFeatures.rs`.
    - Add the runtime dispatch arm in `MountainIPCInvoke` using
      `TierRoutesToNode` and a baked `Tier<Name>` constant.

4. **Extend the TypeScript type declarations.**
    - Add the capability to the `Capabilities` table; the generator writes the
      matching `Tier<Capability>Value` union and `Pick<...>(...)` entry in
      `Element/Wind/Source/Utility/Tier.ts`.
    - Add the capability to `Element/Wind/Source/Configuration/Defines.ts` if
      the webview define table needs a static entry; dynamic `Tier*` variables
      are already swept by [`Sky`][Sky] 🌌's `astro.config.ts`.

5. **Update flavor overlays.**
    - Add the tier, with the correct flavor-specific value, to the overlay
      files: `.env.Land.RustOnly`, `.env.Land.NodeFirst` and `.env.Land.Full`.
    - Add it to `.env.Land.Bundled` when the bundled flavor needs a value.

6. **Extend the boot banner.**
    - [`Mountain`][Mountain] ⛰️'s `LogResolvedTiers()` iterates the generated
      `Tiers()` table, so the new capability appears in the boot log once it is
      in the generated environment.
    - [`Wind`][Wind] 🍃's generated `Tier.ts` logs the whole resolved object, so
      the new capability appears in the webview log.

---

## Failure Modes ⚠️

- **`.env.Land` missing:**
    - `Maintain Build` falls back to `.env.Land.Sample`.
    - `Emit_Tier_Defaults` scans the `.env.Land*` files for defaults.
    - `Utility/Tier.ts` falls back to the same defaults.
    - All paths converge on the same baseline.
- **Typo in `.env.Land`:**
    - The build does not validate every capability value against the generated
      table.
    - `Utility/Tier.ts` accepts the value as an opaque string; the union
      literals apply at the type level only.
    - `Emit_Tier_Features` ignores a value that matches no declared feature.
    - The boot banner shows the value verbatim, so it is visible at boot.
- **Banner disagreement:**
    - Compare the `[LandFix:Tier]` lines in [`Mountain`][Mountain] ⛰️'s boot log
      with the `[LandFix:Tier] Wind tier set resolved:` object in the webview
      log.
    - If they disagree on a capability, one build tool did not see the overlay.
    - The usual cause is that the shell that launched the build did not resolve
      `.env.Land` through `Maintain Build`. Re-run under `Maintain Build`, the
      sole supported entry point.
- **Flavor override surprises:**
    - A `--Flavor` argument overrides values in `.env.Land`.
    - A `--Variant` selects its default flavor overlay when no `--Flavor` is
      named.
    - A `--Profile` maps to its route and overlay rows.
    - Confirm the resolved shell, workbench entry, tier table and flavor digest
      printed by `Maintain Build`.
- **`TierWebSocket=Mist` requires the `MistWebSocket` Cargo feature:**
    - Setting this without the `MistWebSocket` feature leaves the WebSocket
      transport out of the binary.
    - Check the [`Mountain`][Mountain] ⛰️ boot log for
      `[Lifecycle] [Setup] TierWebSocket=Mist - starting WebSocket transport`
      when the feature is compiled in.

---

## Related Source Files 📚

| Element                   | Path                                                                                                           | Role                                                     |
| ------------------------- | -------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------- |
| Repo root                 | [`.env.Land.Sample`](https://github.com/CodeEditorLand/Land/blob/Current/.env.Land.Sample)                     | Canonical default tier set                               |
| Repo root                 | `.env.Land`                                                                                                    | Local override set (gitignored)                          |
| Repo root                 | [`.env.Land.RustOnly`](https://github.com/CodeEditorLand/Land/blob/Current/.env.Land.RustOnly)                 | Flavor overlay: native Rust everywhere                   |
| Repo root                 | [`.env.Land.NodeFirst`](https://github.com/CodeEditorLand/Land/blob/Current/.env.Land.NodeFirst)               | Flavor overlay: [`Cocoon`][Cocoon] 🦋 Node.js everywhere |
| Repo root                 | [`.env.Land.Full`](https://github.com/CodeEditorLand/Land/blob/Current/.env.Land.Full)                         | Flavor overlay: native plus [`Mist`][Mist] 🌫️ WebSocket  |
| Repo root                 | [`turbo.json`](https://github.com/CodeEditorLand/Land/blob/Current/turbo.json)                                 | Tier names registered in `globalEnv`                     |
| [`Maintain`][Maintain] 💪🏻 | `Element/Maintain/Configuration/Source/CLI/Build/Argument.rs`                                                  | `--Variant`, `--Profile`, `--Flavor`                     |
| [`Maintain`][Maintain] 💪🏻 | `Element/Maintain/Configuration/Source/Build/Resolution/Variant/Flavor/Flavors.rs`                             | Flavor overlay vocabulary                                |
| [`Maintain`][Maintain] 💪🏻 | `Element/Maintain/Configuration/Source/Build/Resolution/Variant/Flavor/Default_Flavor.rs`                      | Per-shell default overlays                               |
| [`Maintain`][Maintain] 💪🏻 | `Element/Maintain/CodegenTier/Source/Output/Tier/Table/Capabilities.rs`                                        | One tier capability table                                |
| [`Maintain`][Maintain] 💪🏻 | `Element/Maintain/CodegenTier/Source/Output/Tier.rs`                                                           | [`Wind`][Wind] 🍃 tier mirror generator                  |
| [`Maintain`][Maintain] 💪🏻 | `Element/Maintain/Configuration/Source/Script/Build/Environment/Render/Define.rs`                              | `CocoonTierDefine` renderer                              |
| [`Mountain`][Mountain] ⛰️ | `Element/Mountain/Configuration/Build.rs`                                                                      | Build script entry                                       |
| [`Mountain`][Mountain] ⛰️ | `Element/Mountain/Configuration/Generated/Rest/Environment.rs`                                                 | Generated tier environment table                         |
| [`Mountain`][Mountain] ⛰️ | `Element/Mountain/Configuration/Source/LandFixTier.rs`                                                         | Runtime banner, all tiers                                |
| [`Mountain`][Mountain] ⛰️ | `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs`      | Per-subsystem dispatch arms                              |
| [`Mountain`][Mountain] ⛰️ | `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Tier/Routing/TierRoutesToNode.rs` | Runtime-over-baked route tier resolution                 |
| [`Cocoon`][Cocoon] 🦋     | `Element/Cocoon/Source/Configuration/BundlePlan.ts`                                                            | Bundle define plan                                       |
| [`Cocoon`][Cocoon] 🦋     | `Element/Cocoon/Source/Configuration/Variants.ts`                                                              | Content, hosting and transport variants                  |
| [`Wind`][Wind] 🍃         | `Element/Wind/Source/Utility/Tier.ts`                                                                          | Generated webview-side dispatcher                        |
| [`Sky`][Sky] 🌌           | `Element/Sky/astro.config.ts`                                                                                  | Vite `define` forwarding, wildcard sweep                 |

---

## Related Documentation 📖

- [Workflow][Workflow] - workflow index and per-Element architecture table
- [Application Startup and Handshake][WorkflowApplicationStartupAndHandshake] -
  Workflow #1
- [Opening a File from the UI][WorkflowOpeningAFileFromTheUI] - Workflow #2
- [Invoking a Language Feature (Hover
  Provider)][WorkflowInvokingALanguageFeatureHoverProvider] - Workflow #3
- [Saving a File with Save
  Participants][WorkflowSavingAFileWithSaveParticipants] - Workflow #4
- [Executing a Command from the Command
  Palette][WorkflowExecutingACommandFromTheCommandPalette] - Workflow #5
- [Creating and Interacting with a Webview
  Panel][WorkflowCreatingAndInteractingWithAWebviewPanel] - Workflow #6
- [Creating and Interacting with an Integrated
  Terminal][WorkflowCreatingAndInteractingWithAnIntegratedTerminal] - Workflow
  #7
- [User Data Synchronization][WorkflowUserDataSynchronization] - Workflow #9
- [Running Extension Tests][WorkflowRunningExtensionTests] - Workflow #10
- [InterComponentProtocol][InterComponentProtocol] - Tauri IPC, gRPC, and
  connection lifecycle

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
[Workflow]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow.md
[WorkflowApplicationStartupAndHandshake]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/ApplicationStartupAndHandshake.md
[WorkflowOpeningAFileFromTheUI]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/OpeningAFileFromTheUI.md
[WorkflowInvokingALanguageFeatureHoverProvider]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/InvokingALanguageFeatureHoverProvider.md
[WorkflowSavingAFileWithSaveParticipants]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/SavingAFileWithSaveParticipants.md
[WorkflowExecutingACommandFromTheCommandPalette]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/ExecutingACommandFromTheCommandPalette.md
[WorkflowCreatingAndInteractingWithAWebviewPanel]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/CreatingAndInteractingWithAWebviewPanel.md
[WorkflowCreatingAndInteractingWithAnIntegratedTerminal]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/CreatingAndInteractingWithAnIntegratedTerminal.md
[WorkflowUserDataSynchronization]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/UserDataSynchronization.md
[WorkflowRunningExtensionTests]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/RunningExtensionTests.md
[InterComponentProtocol]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md

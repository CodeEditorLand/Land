# Land Documentation

This is the master index for the Land code editor's GitHub-facing documentation.
It catalogues the documents in `Documentation/GitHub/` (architecture, build,
workflow, ownership and shared-primitive references), the workflow walkthroughs,
the telemetry module notes and the per-Element `Documentation/GitHub/` trees,
plus the generated Alembic register and coverage matrix.

Land comprises 17 Elements: [`Air`][Air] 🪁, [`Cache`][Cache] 📦,
[`Cocoon`][Cocoon] 🦋, [`Common`][Common] 🧑🏻‍🏭, [`Echo`][Echo] 📣,
[`Exchange`][Exchange] 🔁, [`Grove`][Grove] 🌳, [`Maintain`][Maintain] 💪🏻,
[`Mist`][Mist] 🌫️, [`Mountain`][Mountain] ⛰️, [`Rest`][Rest] ⛱️,
[`SideCar`][SideCar] 🚃, [`Sky`][Sky] 🌌, [`Vine`][Vine] 🌿,
[`Water`][Water] 💧, [`Wind`][Wind] 🍃 and [`Worker`][Worker] 🍩.
[`Rest`][Rest] ⛱️ owns the compiled VS Code tree.

- [**Cocoon**][Cocoon] 🦋 is the default single-process `Node.js` host of the
  vanilla VS Code `extensionHostProcess.js` from [`Rest`][Rest] ⛱️
  (`RPCProtocol` / `MainContext` / `ExtHostContext`). The `CocoonChild`,
  `WebWorker` and `Stdio` hosting variants remain available.
- [**Grove**][Grove] 🌳 is the `Rust`/`WASM` extension host (`Wasmtime` sandbox)
  providing the `extension-host` capability; it is not a store.
- [**Exchange**][Exchange] 🔁 is the Element-agnostic export plane. It scans
  each Element's Composite assembly as source, projects
  `Composite::Vocabulary::Export::Export::ExportExport` records, resolves
  `Requires`/`Provides` and publishes the `Store::Interface::Export` family.
- [**Common**][Common] 🧑🏻‍🏭 owns the canonical type system through the
  domain-neutral `Substrate/Carrier` core: `Common::Notice` does
  `pub use Carrier::*;` and adds Common domain subjects
  (`Container<Subject: Kind>` = `Notice<Subject: Kind>`, `Row`/`Item`,
  `Link<R>`, `Facet`, `Channel`, `Placeholder`, measurement types), with the
  Canonical Type Ontology layer at `Substrate/Carrier/Source/Ontology.rs` +
  `Source/Ontology/**`
  (`TypeDescriptor`/`TypeRegistry`/`TypeGraph`/`TypeRelation`). See [Container /
  Carrier Algebra][ContainerCarrierAlgebra].
- [**Wind**][Wind] 🍃 is the `Electron`→`Tauri` compatibility layer; it owns the
  route manifest in `Element/Wind/Source/Configuration/{Route,RouteCatalog}.ts`,
  which [`Sky`][Sky] 🌌 consumes through `@codeeditorland/wind`, and the tracked
  shim in `Element/Wind/Source/Shim/`.
- [**Sky**][Sky] 🌌 has 10 shells, one shared `CSP.ts` and a `SkyBridge` with
  185 unique `sky://` channels in the generated `SkyChannels.ts`
  (`SkyChannelCount`).
- `Maintain Codegen Protocol`/`Surface`/`LanguageFeatureSurface` emit
  [`Mountain`][Mountain] ⛰️'s `Configuration/Generated/Surface/` and
  `Configuration/Override/Surface/` tables and [Vine][Vine] 🌿's
  `Element/Vine/Configuration/Generated/` tree; `SurfaceTree::Elements()` is
  empty at HEAD.
- [**Maintain**][Maintain] 💪🏻 owns the build, update and format CLI. Each
  Element keeps its own build/smoke scripts (`prepublishOnly.sh`, and `Run.sh`
  where present), and `Maintain Build` selects a `--Profile <name>` and a shell
  `--Variant <name>`.
- **Telemetry** is `OTLP`-only and dev opt-in. `.env.Land.Telemetry` sets
  `Emit=false`, `Capture=false`, `Trace=` (empty) and `Record=0`; `Record` gates
  [`Mountain`][Mountain] ⛰️'s dev-log file sink, and release builds compile
  telemetry out.
- [**Vine**][Vine] 🌿 gRPC is loopback + token + optional TLS.

```mermaid
graph TB
    Index["Documentation index"]
    Arch["Architecture"]
    Editor["EditorCore"]
    Proto["InterComponentProtocol"]
    Rust["RustInfrastructure"]
    Algebra["Container/Carrier Algebra"]
    Build["Building and BuildPipeline"]
    Flow["Workflow examples"]
    Elements["Per-Element Architecture docs"]

    Index --> Arch
    Index --> Editor
    Index --> Proto
    Index --> Rust
    Index --> Algebra
    Index --> Build
    Index --> Flow
    Index --> Elements
    Arch --> Editor
    Arch --> Proto
    Arch --> Rust
    Rust --> Algebra
```

---

## Table of Contents 📑

1. [System Architecture](#system-architecture)
2. [Build System](#build-system)
3. [Workflow Examples](#workflow-examples)
4. [Module Notes](#module-notes)
5. [Per-Element Documentation](#per-element-documentation)
6. [Deep Dives](#deep-dives)
7. [Related Documentation](#related-documentation)
8. [Coverage Summary](#coverage-summary)
9. [Low-Level Shim and Coverage Telemetry](#low-level-shim-and-coverage-telemetry)

---

## System Architecture 🏗️

Documents covering the overall Land system, its components, and their
interactions: process model, IPC and protocols, the canonical type system, the
shared derivation engine and shared-primitive ownership, build, environment and
filesystem references.

| Document                                                   | Lines | Topics                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| ---------------------------------------------------------- | ----- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`Architecture.md`][Architecture]                          | 710+  | End-to-end system architecture: process model, component map, IPC layers, service boundaries, data-flow patterns and trust boundaries.                                                                                                                                                                                                                                                                                                                                                                                                             |
| [`EditorCore.md`][EditorCore]                              | 620+  | Workbench adaptation over the bundled VS Code tree: [`Wind`][Wind] 🍃 compatibility layer, service composition, command dispatch and workbench variants.                                                                                                                                                                                                                                                                                                                                                                                           |
| [`Polyfills.md`][Polyfills]                                | 480+  | Runtime polyfills and interception: preload shim, SkyBridge, [`Cocoon`][Cocoon] 🦋 prelude, [`Rest`][Rest] ⛱️ pipeline, [`Worker`][Worker] 🍩 service worker, LandFix diagnostics, OTLP telemetry bridge.                                                                                                                                                                                                                                                                                                                                          |
| [`RustInfrastructure.md`][RustInfrastructure]              | 690+  | Rust-side contracts and infrastructure: Substrate and [`Common`][Common] 🧑🏻‍🏭 contracts, [Echo][Echo] 📣 scheduler, [Mountain][Mountain] ⛰️ internals, [Mist][Mist] 🌫️ DNS, [`Air`][Air] 🪁 daemon, [`Rest`][Rest] ⛱️ OXC, [SideCar][SideCar] 🚃, [Grove][Grove] 🌳.                                                                                                                                                                                                                                                                                 |
| [`ContainerCarrierAlgebra.md`][ContainerCarrierAlgebra]    | 240+  | Canonical type system reference: `Carrier`/`Container`/`Notice`/`Link`/`Facet`/`Channel`/`Placeholder` primitives, measurement algebra, laws L1–L14, Canonical Type Ontology (`TypeDescriptor`/`TypeRegistry`/`TypeGraph`/`TypeRelation`), ownership and conversion rules.                                                                                                                                                                                                                                                                         |
| [`AlembicRegister.md`][AlembicRegister]                    | 990+  | Generated Alembic register from `Carrier::AlembicModel::Seed_Register()`: benchmark ratios, flows, laws A1-A8, `Store::Derived::Alembic` persistence and `Maintain.Codegen.Alembic` projections.                                                                                                                                                                                                                                                                                                                                                   |
| [`InterComponentProtocol.md`][InterComponentProtocol]      | 770+  | Cross-component wire contract: Tauri IPC catalog, [Vine][Vine] 🌿 gRPC proto definitions, MainContext relay, connection lifecycle and health monitoring.                                                                                                                                                                                                                                                                                                                                                                                           |
| [`RestSkyBundleProtocol.md`][RestSkyBundleProtocol]        | 500+  | [`Rest`][Rest] ⛱️–[`Sky`][Sky] 🌌 bundle protocol: manifests, asset rules and import rewriting between the compiled workbench and the Sky renderer.                                                                                                                                                                                                                                                                                                                                                                                                |
| [`Shim.md`][Shim]                                          | 320+  | Deep-shim interception: tracked [`Wind`][Wind] 🍃 and [Mountain][Mountain] ⛰️ shim modules, TierShim levels, SwallowMap decision matrix and performance notes.                                                                                                                                                                                                                                                                                                                                                                                     |
| [`VSCode-API-Coverage-Matrix.md`][VSCodeAPICoverageMatrix] | 670+  | Authoritative `vscode.*` coverage matrix: 105 tracked operations (55 Working, 6 Working with limits, 1 Working as always undefined, 43 Partial), implementation split across [`Sky`][Sky] 🌌, [`Cocoon`][Cocoon] 🦋 and [Mountain][Mountain] ⛰️, Track A vs Track B strategy, extension-host protocol, verification and gap register. The body was statically restored from git history after commit `6ca6e14a` removed 414 lines; fresh regeneration from typed rows via `Maintain Tools CoverageMatrix --Fix` is a recorded follow-up (task-12). |
| [`Derivation.md`][Derivation]                              | 260+  | `Hosted::Derivation` compile-time derivation engine: `Derive`/`Emit`/`Check`, content-addressed keys, predecessor folding, store cache, certificate and provenance contract, domain authoring.                                                                                                                                                                                                                                                                                                                                                     |
| [`Ownership/SharedPrimitives.md`][SharedPrimitives]        | 190+  | Canonical owner map for domain-neutral `Substrate/Hosted` primitives: `Substrate/Carrier` schema owner, MIME, glob, backoff and the per-mechanism owner table.                                                                                                                                                                                                                                                                                                                                                                                     |
| [`FilesystemFootprint.md`][FilesystemFootprint]            | 350+  | Filesystem footprint index: four ownership domains, bundle-identifier story, cross-cutting observations and six focused sub-documents.                                                                                                                                                                                                                                                                                                                                                                                                             |

---

## Build System 📦

Documents covering the build pipeline, environment configuration, and build
profiles: prerequisites, .env.Land* overlays, profile and preset catalogs, the
generated CLI conventions, CI gates and the GitHub release channels.

| Document                                            | Lines | Topics                                                                                                                                                                                                                        |
| --------------------------------------------------- | ----- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`Building.md`][Building]                           | 540+  | Build prerequisites and [Maintain][Maintain] 💪🏻 Build flow: 48 route profiles plus 48 Reactor variations, 25 presets (23 named + 2 extra), shell variants, GitHub release channels, running the application, troubleshooting. |
| [`BuildMatrix.md`][BuildMatrix]                     | 340+  | `.env.Land*` overlays, per-Element build systems and environment-variable mapping across the build graph.                                                                                                                     |
| [`EnvironmentVariables.md`][EnvironmentVariables]   | 780+  | Environment-variable catalog: multi-file `.env.Land*` system, sourcing cascade, capability table and the standard flag vocabulary.                                                                                            |
| [`BuildPipeline.md`][BuildPipeline]                 | 630+  | Build stages, per-Element environment propagation, profile system, artifact layout, [`Rest`][Rest] ⛱️ compilation, [`Worker`][Worker] 🍩 build and [SideCar][SideCar] 🚃 staging.                                             |
| [`ContinuousIntegration.md`][ContinuousIntegration] | -     | Checked-in CI workflows: validation gate commands, test lanes, cleanliness guard, regeneration and deferred checks.                                                                                                           |
| [`ReleaseChannels.md`][ReleaseChannels]             | -     | 96-profile GitHub release channels: exact profile-name tags, `Land - <profile>` titles, zero-asset publication and later asset attachment.                                                                                    |
| [`CLI.md`][CLI]                                     | 270+  | CLI conventions: one parser tree, PascalCase verbs and flags, lowercase aliases, standard flag vocabulary, help and README tutorial shape, migration inventory.                                                               |
| [`../Manual/README.md`][ManualREADME]               | -     | Generated manual: every profile, flavor, shell, preset and icon, plus the [Reactor and Proactor core reference][ManualReactor], with build and launch guidance                                                                |

---

## Workflow Examples 📖

Detailed end-to-end walkthroughs of specific user interactions and system
operations. Each walkthrough names the owning Elements, the phases of the
interaction, the source files it maps to and a verification status.

| Document                                                                                                               | Topics                                                                                                                                                                                                                                              |
| ---------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`Workflow.md`][Workflow]                                                                                              | Workflow catalogue, process model, per-Element reference table and WIP workflow list.                                                                                                                                                               |
| [`Workflow/ApplicationStartupAndHandshake.md`][WorkflowApplicationStartupAndHandshake]                                 | [Mountain][Mountain] ⛰️ setup, [Vine][Vine] 🌿 server, [`Cocoon`][Cocoon] 🦋 spawn and Ready→InitData→Initialized handshake, Sky/Wind workbench load and verification status.                                                                       |
| [`Workflow/OpeningAFileFromTheUI.md`][WorkflowOpeningAFileFromTheUI]                                                   | End-to-end file open: file explorer click to [`Rest`][Rest] ⛱️ workbench editor, [`Wind`][Wind] 🍃 filesystem provider and [Mountain][Mountain] ⛰️ `file:read`.                                                                                     |
| [`Workflow/InvokingALanguageFeatureHoverProvider.md`][WorkflowInvokingALanguageFeatureHoverProvider]                   | Extension hover provider registration, [Mountain][Mountain] ⛰️ Track/LanguageFeatureProvider dispatch, [`Sky`][Sky] 🌌 UI and verification status.                                                                                                  |
| [`Workflow/SavingAFileWithSaveParticipants.md`][WorkflowSavingAFileWithSaveParticipants]                               | Save interception with ExtHostSaveParticipant, workspace applyEdit and [Mountain][Mountain] ⛰️ file write.                                                                                                                                          |
| [`Workflow/ExecutingACommandFromTheCommandPalette.md`][WorkflowExecutingACommandFromTheCommandPalette]                 | Command registry, CommandProvider Native/Relay/Proxied dispatch, [Mountain][Mountain] ⛰️ command registry and failure paths.                                                                                                                        |
| [`Workflow/CreatingAndInteractingWithAWebviewPanel.md`][WorkflowCreatingAndInteractingWithAWebviewPanel]               | Extension webview panel lifecycle, serializer options, [`Sky`][Sky] 🌌 InstallWebView and message proxy.                                                                                                                                            |
| [`Workflow/CreatingAndInteractingWithAnIntegratedTerminal.md`][WorkflowCreatingAndInteractingWithAnIntegratedTerminal] | PTY process management, localPty routes, terminal bridge and I/O streaming to [`Sky`][Sky] 🌌 and [`Cocoon`][Cocoon] 🦋.                                                                                                                            |
| [`Workflow/UserDataSynchronization.md`][WorkflowUserDataSynchronization]                                               | Current no-provider state, storage router, memento hydration, secret encryption and the limits of sync.                                                                                                                                             |
| [`Workflow/RunningExtensionTests.md`][WorkflowRunningExtensionTests]                                                   | Testing API flow, TestProvider, [`Sky`][Sky] 🌌 tests bridge, run state machine and result publication.                                                                                                                                             |
| [`Workflow/TierGatedImplementationSelection.md`][WorkflowTierGatedImplementationSelection]                             | Tier gating across [Maintain][Maintain] 💪🏻, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋, [Mountain][Mountain] ⛰️ and [`Sky`][Sky] 🌌: capability table, generated `Tier.ts`, `BundlePlan`, `Rest Compile`/`Rest Bundle`, environment and tier routing. |

---

## Module Notes 🧩

| Document                                                   | Lines | Purpose                                                     |
| ---------------------------------------------------------- | ----- | ----------------------------------------------------------- |
| [`Module/Telemetry/Overview.md`][TelemetryOverview]        | 180+  | OTLP pipe, event names, configuration and bring-up sequence |
| [`Module/Telemetry/Effect-OTel.md`][TelemetryEffectOTel]   | 260+  | OpenTelemetry integration pattern across the tiers          |
| [`Module/Telemetry/Sidecars.md`][TelemetrySidecars]        | 250+  | Per-tier Rust sidecar telemetry wiring                      |
| [`Module/Telemetry/Tree-Shaking.md`][TelemetryTreeShaking] | 220+  | Production-zero telemetry contract                          |

---

## Per-Element Documentation 🗺️

Each Land Element with a `Documentation/GitHub/` directory has a `README.md`, an
`Architecture.md` and a `DeepDive.md` there, covering its current shape,
internal module structure, data flow and implementation details.

### Rust Elements 🦀

| Element                     | Role                                                                                                                                | Key Dependencies                                                        | Doc                               |
| --------------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------- | --------------------------------- |
| [**Common**][Common] 🧑🏻‍🏭     | Abstract core library: traits, Effect actions, DTOs and error types                                                                 | `Substrate`, `tauri`, `serde`, `tokio`                                  | [`Architecture.md`][ElementDoc1]  |
| [**Echo**][Echo] 📣         | Work-stealing task scheduler with priority tiers                                                                                    | [`Common`][Common] 🧑🏻‍🏭, `tokio`                                          | [`Architecture.md`][ElementDoc2]  |
| [**Cache**][Cache] 📦       | Process-wide mmap and canonical-path caches                                                                                         | [`Common`][Common] 🧑🏻‍🏭                                                   | [`Architecture.md`][ElementDoc3]  |
| [**Mountain**][Mountain] ⛰️ | Primary Tauri backend, gRPC host, sidecar orchestrator                                                                              | [`Common`][Common] 🧑🏻‍🏭, [`Echo`][Echo] 📣, [`Mist`][Mist] 🌫️             | [`Architecture.md`][ElementDoc4]  |
| [**Air**][Air] 🪁           | Background daemon: updates, indexing and crypto                                                                                     | [`Common`][Common] 🧑🏻‍🏭, [`Mist`][Mist] 🌫️                                | [`Architecture.md`][ElementDoc5]  |
| [**Mist**][Mist] 🌫️         | Loopback `editor.land` DNS zone and WebSocket transport (library-only)                                                              | [`Common`][Common] 🧑🏻‍🏭                                                   | [`Architecture.md`][ElementDoc6]  |
| [**Maintain**][Maintain] 💪🏻 | Rust CLI for build, codegen and maintenance procedures                                                                              | [`Common`][Common] 🧑🏻‍🏭                                                   | [`Architecture.md`][ElementDoc7]  |
| [**Grove**][Grove] 🌳       | WASM extension host (`Wasmtime` sandbox)                                                                                            | [`Common`][Common] 🧑🏻‍🏭                                                   | [`Architecture.md`][ElementDoc8]  |
| [**Rest**][Rest] ⛱️         | OXC-based TypeScript compiler and bundler                                                                                           | [`Common`][Common] 🧑🏻‍🏭                                                   | [`Architecture.md`][ElementDoc9]  |
| [**SideCar**][SideCar] 🚃   | Vendored Node.js runtime manager (`Download`, [`SideCar`][SideCar], `SideCarServe`)                                                 | [`Common`][Common] 🧑🏻‍🏭                                                   | [`Architecture.md`][ElementDoc10] |
| [**Exchange**][Exchange] 🔁 | Element-agnostic export plane: scans assemblies, resolves `Requires`/`Provides`, publishes `Store::Interface::Export`               | `Composite`, `Compositional`, `Hosted`, `Store`, `Syntactic`            | [`README.md`][ElementDoc11]       |
| [**Water**][Water] 💧       | Retired VS Code parity research archive (historical probes and tile research; excluded from the workspace; no generation ownership) | `Core`, `Policy`, `Tile` (research crates, excluded from the workspace) | [`README.md`][ElementDoc12]       |

### TypeScript Elements 📜

| Element                 | Role                                                                     | Framework                   | Doc                               |
| ----------------------- | ------------------------------------------------------------------------ | --------------------------- | --------------------------------- |
| [**Cocoon**][Cocoon] 🦋 | Default single-process Node.js host of vanilla `extensionHostProcess.js` | `Node.js`                   | [`Architecture.md`][ElementDoc13] |
| [**Wind**][Wind] 🍃     | Electron→Tauri compatibility layer; owns the route manifest and shim     | `Rest Compile` + TypeScript | [`Architecture.md`][ElementDoc14] |
| [**Sky**][Sky] 🌌       | Astro UI component layer: 10 shells, shared CSP, SkyBridge 185 channels  | `Astro`                     | [`Architecture.md`][ElementDoc15] |
| [**Worker**][Worker] 🍩 | Service worker: caching and CSS interception                             | `Rest Compile`              | [`Architecture.md`][ElementDoc16] |

### Protocol Layer 🔌

| Element             | Role                                    | Format           | Doc                               |
| ------------------- | --------------------------------------- | ---------------- | --------------------------------- |
| [**Vine**][Vine] 🌿 | gRPC protocol definitions and transport | Protocol Buffers | [`Architecture.md`][ElementDoc17] |

---

## Deep Dives 🔬

Most Elements also provide a `DeepDive.md` in their `Documentation/GitHub/`
directory with module-level detail and data shapes alongside `Architecture.md`.

| Element                     | DeepDive                      | Topics                                                                 |
| --------------------------- | ----------------------------- | ---------------------------------------------------------------------- |
| [**Air**][Air] 🪁           | [`DeepDive.md`][ElementDoc18] | Daemon architecture, gRPC server, update lifecycle, downloader         |
| [**Cache**][Cache] 📦       | [`DeepDive.md`][ElementDoc19] | Cache keys, byte budgets, LRU eviction, failure paths                  |
| [**Cocoon**][Cocoon] 🦋     | [`DeepDive.md`][ElementDoc20] | Module map, MainContext relay, reverse dispatch, hosting and transport |
| [**Common**][Common] 🧑🏻‍🏭     | [`DeepDive.md`][ElementDoc21] | Effect system, Environment DI, trait architecture, service lifting     |
| [**Echo**][Echo] 📣         | [`DeepDive.md`][ElementDoc22] | Queues, work stealing, priority scheduling, lifecycle                  |
| [**Exchange**][Exchange] 🔁 | [`DeepDive.md`][ElementDoc23] | Export plane modules, catalog and generation validation                |
| [**Grove**][Grove] 🌳       | [`DeepDive.md`][ElementDoc24] | WASM host layers, Wasmtime sandbox, transports                         |
| [**Maintain**][Maintain] 💪🏻 | [`DeepDive.md`][ElementDoc25] | Verb groups, build profiles, generator registry, gates                 |
| [**Mist**][Mist] 🌫️         | [`DeepDive.md`][ElementDoc26] | Zone records, refusal boundary, WebSocket transport                    |
| [**Mountain**][Mountain] ⛰️ | [`DeepDive.md`][ElementDoc27] | ApplicationRunTime, Track, state, [Vine][Vine] 🌿, process management  |
| [**Rest**][Rest] ⛱️         | [`DeepDive.md`][ElementDoc28] | OXC pipeline, tree-build phases, bundle protocol                       |
| [**SideCar**][SideCar] 🚃   | [`DeepDive.md`][ElementDoc29] | Vendoring pipeline, binary resolution, serve precedence                |
| [**Sky**][Sky] 🌌           | [`DeepDive.md`][ElementDoc30] | Astro page architecture, workbench variants, SkyBridge installers      |
| [**Vine**][Vine] 🌿         | [`DeepDive.md`][ElementDoc31] | Proto definitions, gRPC services, code generation                      |
| [**Water**][Water] 💧       | [`DeepDive.md`][ElementDoc32] | Fabric/Weave/Tile/Layer/Splash module reference                        |
| [**Wind**][Wind] 🍃         | [`DeepDive.md`][ElementDoc33] | Preload, channel routing, transport codecs, shim                       |
| [**Worker**][Worker] 🍩     | [`DeepDive.md`][ElementDoc34] | Caching, CSS interceptor, service worker lifecycle                     |

### Element-Specific Supplementary Docs 📎

Some Elements contain additional documentation beyond `DeepDive.md` and
`Architecture.md`:

| Element                     | File                                             | Topics                                                                               |
| --------------------------- | ------------------------------------------------ | ------------------------------------------------------------------------------------ |
| [**Mountain**][Mountain] ⛰️ | [`NamingConventions.md`][ElementDoc35]           | PascalCase conventions, provider/DTO naming                                          |
| [**Echo**][Echo] 📣         | [`CONTRIBUTING.md`][ElementDoc36]                | Community contribution guide                                                         |
| [**Cocoon**][Cocoon] 🦋     | [`CocoonImplementationPlan.md`][ElementDoc37]    | Integration reference: hosting, handshake, [Vine][Vine] 🌿 routes, MainContext relay |
| [**Cocoon**][Cocoon] 🦋     | [`CocoonImplementationSummary.md`][ElementDoc38] | Subsystem map and current capabilities                                               |
| [**Cocoon**][Cocoon] 🦋     | [`RefactoringStrategy.md`][ElementDoc39]         | Source conventions, naming and module rules                                          |
| [**Cocoon**][Cocoon] 🦋     | [`SourceRefactoringPlan.md`][ElementDoc40]       | Source reference and subsystem responsibilities                                      |
| [**Cocoon**][Cocoon] 🦋     | [`RefactoringBatchPlan.md`][ElementDoc41]        | Batch/ownership map and change order                                                 |
| [**Cocoon**][Cocoon] 🦋     | [`VsCodeValidationChecklist.md`][ElementDoc42]   | VS Code API compatibility validation                                                 |

---

## Related Documentation 📖

- [`Documentation/INDEX.md`][DocumentationINDEX] - master index for the whole
  set
- [`Documentation/Module/Telemetry/`][TelemetryDirectory] - Telemetry system
  docs (OTLP, integration pattern, sidecars, tree-shaking)
- `CHANGELOG.md` - Project changelog
- `CONTRIBUTING.md` - Contribution guidelines
- [`Building.md`][Building] - Build instructions and prerequisites
- [`Workflow.md`][Workflow] - Workflow document index
- [`Derivation.md`][Derivation] - shared compile-time derivation engine
- [`Ownership/SharedPrimitives.md`][SharedPrimitives] - canonical owner map for
  shared primitives
- [`VSCode-API-Coverage-Matrix.md`][VSCodeAPICoverageMatrix] - per-operation
  `vscode.*` coverage matrix

---

## Coverage Summary 📈

> [!NOTE] The current matrix tracks 105 `vscode.*` operations: **55 Working**,
> **6 Working (limits)**, **1 Working (always undefined)** and **43 Partial**.
>
> | Status                     | Operations |
> | -------------------------- | ---------- |
> | Working                    | 55         |
> | Working (limits)           | 6          |
> | Working (always undefined) | 1          |
> | Partial                    | 43         |
>
> Full per-namespace breakdown in
> [`VSCode-API-Coverage-Matrix.md`][VSCodeAPICoverageMatrix].

---

## Low-Level Shim and Coverage Telemetry 🔵

Two interception tiers sit behind `TierShim`: engine-level interception and
application-service interception. The tracked shim modules live in
`Element/Wind/Source/Shim/` (`SwallowMap`, `RedirectBus`, `IPCInterceptor`,
`EventInterceptor`, `AsyncProxy`, `ServiceRedirects`, `QuickInputRedirect`,
`NetworkProxy`, `Gate`, `Type`) and
`Element/Mountain/Configuration/Source/Shim/` (`Gate`, `NativeBus`,
`SwallowMap`).

| `TierShim` | Meaning                                  |
| ---------- | ---------------------------------------- |
| `None`     | Off (default)                            |
| `Proxy`    | Audit-only service proxy                 |
| `Replace`  | Swap individual services with Land shims |
| `Own`      | Land owns the `InstantiationService`     |
| `Preempt`  | Land controls `BrowserMain.open()`       |

> [!NOTE] Gated behind the `TierShim` environment variable (default: `None`).
> See [Shim.md][Shim] and [EnvironmentVariables.md][EnvironmentVariables].

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) | [GitHub
Repository][Land] | [Report an Issue][LandIssues]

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
[Water]: https://github.com/CodeEditorLand/Water
[Architecture]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Architecture.md
[EditorCore]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EditorCore.md
[Polyfills]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Polyfills.md
[RustInfrastructure]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RustInfrastructure.md
[ContainerCarrierAlgebra]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/ContainerCarrierAlgebra.md
[AlembicRegister]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/AlembicRegister.md
[InterComponentProtocol]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md
[RestSkyBundleProtocol]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RestSkyBundleProtocol.md
[Shim]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Shim.md
[VSCodeAPICoverageMatrix]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/VSCode-API-Coverage-Matrix.md
[FilesystemFootprint]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint.md
[FilesystemFootprintUserDotfile]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/UserDotfile.md
[FilesystemFootprintPlatformPaths]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/PlatformPaths.md
[FilesystemFootprintPerElement]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/PerElement.md
[FilesystemFootprintEnvironmentVariables]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/EnvironmentVariables.md
[FilesystemFootprintCleanup]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/Cleanup.md
[FilesystemFootprintEncapsulation]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/Encapsulation.md
[Derivation]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Derivation.md
[SharedPrimitives]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Ownership/SharedPrimitives.md
[Building]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Building.md
[BuildMatrix]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildMatrix.md
[EnvironmentVariables]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EnvironmentVariables.md
[BuildPipeline]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[ContinuousIntegration]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/ContinuousIntegration.md
[ReleaseChannels]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/ReleaseChannels.md
[CLI]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/CLI.md
[ManualREADME]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/Manual/README.md
[ManualReactor]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/Manual/Reactor.md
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
[WorkflowTierGatedImplementationSelection]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/TierGatedImplementationSelection.md
[TelemetryOverview]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/Module/Telemetry/Overview.md
[TelemetryEffectOTel]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/Module/Telemetry/Effect-OTel.md
[TelemetrySidecars]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/Module/Telemetry/Sidecars.md
[TelemetryTreeShaking]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/Module/Telemetry/Tree-Shaking.md
[TelemetryDirectory]:
	https://github.com/CodeEditorLand/Land/tree/Current/Documentation/Module/Telemetry/
[DocumentationINDEX]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/INDEX.md
[ElementDoc1]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/Architecture.md
[ElementDoc2]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/Architecture.md
[ElementDoc3]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/Architecture.md
[ElementDoc4]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/Architecture.md
[ElementDoc5]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/Architecture.md
[ElementDoc6]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/Architecture.md
[ElementDoc7]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/Architecture.md
[ElementDoc8]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/Architecture.md
[ElementDoc9]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/Architecture.md
[ElementDoc10]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/Architecture.md
[ElementDoc11]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[ElementDoc12]:
	https://github.com/CodeEditorLand/Water/blob/Current/Documentation/GitHub/README.md
[ElementDoc13]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/Architecture.md
[ElementDoc14]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/Architecture.md
[ElementDoc15]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/Architecture.md
[ElementDoc16]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/Architecture.md
[ElementDoc17]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/Architecture.md
[ElementDoc18]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/DeepDive.md
[ElementDoc19]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/DeepDive.md
[ElementDoc20]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/DeepDive.md
[ElementDoc21]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/DeepDive.md
[ElementDoc22]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/DeepDive.md
[ElementDoc23]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/DeepDive.md
[ElementDoc24]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/DeepDive.md
[ElementDoc25]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/DeepDive.md
[ElementDoc26]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/DeepDive.md
[ElementDoc27]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/DeepDive.md
[ElementDoc28]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/DeepDive.md
[ElementDoc29]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/DeepDive.md
[ElementDoc30]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/DeepDive.md
[ElementDoc31]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/DeepDive.md
[ElementDoc32]:
	https://github.com/CodeEditorLand/Water/blob/Current/Documentation/GitHub/DeepDive.md
[ElementDoc33]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/DeepDive.md
[ElementDoc34]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/DeepDive.md
[ElementDoc35]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/NamingConventions.md
[ElementDoc36]:
	https://github.com/CodeEditorLand/Echo/blob/Current/CONTRIBUTING.md
[ElementDoc37]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/CocoonImplementationPlan.md
[ElementDoc38]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/CocoonImplementationSummary.md
[ElementDoc39]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/RefactoringStrategy.md
[ElementDoc40]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/SourceRefactoringPlan.md
[ElementDoc41]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/RefactoringBatchPlan.md
[ElementDoc42]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/VsCodeValidationChecklist.md
[LandIssues]: https://github.com/CodeEditorLand/Land/issues

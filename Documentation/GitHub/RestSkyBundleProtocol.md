# Rest–Sky Workbench Bundle Protocol

Status: **proposed protocol** (not yet implemented).

## 1. Purpose

Define one contract between `Maintain`, `Rest`, and `Sky` for bundling the VS Code
workbench. `Rest` is upstream of `Sky` in the artifact DAG: `Sky` depends on
`@codeeditorland/rest`, and `Rest` owns the compiled VS Code tree, its module
graph, extensions, workers, wasm, NLS, and product configuration. `Sky` must
consume a **prebuilt Rest bundle**, not walk Rest's source/module graph with
Vite/Rollup.

The protocol separates three authorities:

| Actor                       | Authority                                                                                                                              |
| --------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| `Maintain` (`Build::Route`) | Resolve profile, route, variant, mode, defines, and output policy.                                                                     |
| `Rest`                      | Compile the VS Code platform; plan and bundle the workbench closure; emit the manifest and files.                                      |
| `Sky`                       | Build the shell, pages, Wind UI, and Worker UI; load the Rest bundle from its manifest; never resolve `out/vs/**` for a bundled route. |

The protocol is **transport-neutral**: it is a directory + manifest contract.
It can be carried by a CLI invocation, a Rust function call, or an environment
variable during the build.

## 1.1 Requirement formalization

The requirement is not "make `Sky` call Vite with more inputs". It is:

> **Rest must own the VS Code workbench graph and emit a complete, verified,
> variant-specific bundle. Sky must consume that bundle and apply only its
> shell/UI overlays. Every route/variant decision must be made once, in one
> central decision table, so new variants can be added without duplicating
> conditions in `Sky`, `Rest`, or `Maintain`.**

### Goals

1. **One decision authority.** `Maintain` resolves one plan row containing
   `mode`, `variant`, `entry`, `shims`, `overlays`, `base`, and `buildId`.
   `Rest` validates the plan; `Sky` renders the plan. No component infers a
   workbench variant from `Bundle`, `Pack`, `Boot`, or `Variant` flags.
2. **Rest owns platform bundling.** `Rest` compiles, transforms, shims, and
   bundles the VS Code workbench (including Electron payloads/shim). `Sky` must
   not put `out/vs/**` in its Vite/Rollup graph.
3. **Sky owns the overlay layer only.** `Sky` bundles its shell, Wind UI,
   Worker UI, NLS/telemetry/phase/preload/bootstrap/SkyBridge overlays, and
   imports the Rest bundle entry at runtime from the manifest.
4. **Every variant is data-driven.** `electron`, `browser`, and `workbench`
   (and any future variant) are rows in the decision table, not `if` chains
   scattered across `Sky`, `RouteShell`, and `astro.config.ts`.
5. **Electron is shimmed by Rest.** The Electron workbench entry is bundled
   only after Rest's payload/polyfill transforms are applied. `Sky` still owns
   the host-side Electron preload/bootstrap/SkyBridge overlay chain.
6. **Production fails closed.** A production bundle route with a missing,
   stale, or incomplete manifest fails the build; it never silently falls back
   to per-module serving.
7. **Versatile by construction.** A new variant requires: one decision row,
   one Rest entry selection, one Sky overlay profile, and one test/fixture.
   No new Vite workbench input or duplicated `BundledVariantFor` condition.

### Non-goals

- Replacing `Sky`'s Vite/Astro bundling of shell, Wind, Worker, or overlays.
- Bundling the extension host (`Cocoon`) into the web workbench bundle.
- Serving the entire VS Code tree from one file; the manifest permits a small
  number of content-addressed chunks plus declared runtime assets.
- Changing the Tauri embed mechanism beyond including the bundle directory.

### Actor swimlanes

| Step | Maintain                                    | Rest                                | Sky                               | Tauri/Mountain          |
| ---- | ------------------------------------------- | ----------------------------------- | --------------------------------- | ----------------------- |
| 1    | Resolve profile/route into one plan row     | —                                   | —                                 | —                       |
| 2    | Write `BundleRequest` / pass explicit flags | —                                   | —                                 | —                       |
| 3    | —                                           | Compile platform tree               | —                                 | —                       |
| 4    | —                                           | Plan graph + apply shims            | —                                 | —                       |
| 5    | —                                           | Bundle + assets + manifest (atomic) | —                                 | —                       |
| 6    | Validate manifest/files/hashes              | —                                   | —                                 | —                       |
| 7    | Pass `LAND_REST_BUNDLE_MANIFEST`            | —                                   | Read manifest                     | —                       |
| 8    | —                                           | —                                   | Emit page + overlays, copy bundle | —                       |
| 9    | —                                           | —                                   | —                                 | Embed frontend + bundle |

## 1.2 Central decision table

The plan row is the only place a variant is selected. `Maintain` computes it
from the profile/route; `Rest` receives the resolved values; `Sky` consumes
the resulting manifest.

| Plan field | Values                                                                                            | Owner           |
| ---------- | ------------------------------------------------------------------------------------------------- | --------------- |
| `mode`     | `modules`, `bundled`                                                                              | Maintain        |
| `variant`  | `electron`, `browser`, `workbench`, `sessions`                                                    | Maintain        |
| `entry`    | logical entry (`workbench`)                                                                       | Maintain → Rest |
| `shims`    | `rest-payload`, `electron-ipc`, `webview-polyfills`                                               | Rest            |
| `overlays` | `nls`, `telemetry`, `phase-advance`, `wind-preload`, `electron-bootstrap`, `skybridge`, `workers` | Maintain → Sky  |
| `base`     | `/RestBundle/<variant>/`                                                                          | Maintain        |
| `buildId`  | content/config digest                                                                             | Maintain → Rest |

Variant rows:

| Variant     | Rest entry (after compile/shim)                                                                                                       | Rest shims                                    | Sky overlays                                                                                      |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| `electron`  | `vs/code/electron-browser/workbench/workbench.js`                                                                                     | Rest payloads, Electron IPC/process polyfills | `nls`, `telemetry`, `phase-advance`, `wind-preload`, `electron-bootstrap`, `skybridge`, `workers` |
| `browser`   | `vs/code/browser/workbench/workbench.js`                                                                                              | Rest payloads, browser polyfills              | `nls`, `telemetry`, `workers`                                                                     |
| `workbench` | `vs/code/browser/workbench/workbench.js` (working web boot; the `vs/workbench/browser/workbench.js` class module is not a boot entry) | Rest payloads                                 | `nls`, `telemetry`, `workers`                                                                     |
| `sessions`  | `vs/sessions/electron-browser/sessions.js` (computed import rewritten to `../sessions.desktop.main.js`)                               | Rest payloads                                 | `nls`, `telemetry`, `workers`                                                                     |

Rules:

- `shims` are applied by `Rest` **before** bundling; they are part of the
  bundle entry, not a Sky Vite input.
- The `electron` and `sessions` boot entries have a computed
  `await import(workbenchUrl)`; `Rest` rewrites it to a literal relative import
  so Rolldown can follow the workbench graph.
- `overlays` are rendered by `Sky` **around** the Rest bundle; they are not
  platform code and do not enter the Rest bundle.
- A missing variant row is a build error, never an implicit fallback.
- The plan row is logged once before the build; the manifest repeats it so
  Sky and post-build verification can assert the same values.

## 2. Terms

- **Mode**: `modules` (per-module serving, development/watch) or `bundled`
  (one or more content-addressed JS chunks for the workbench closure).
- **Variant**: the workbench target, for example `electron` (Tauri/Electron
  desktop workbench), `browser`, `sessions`, or `workbench` (base web
  workbench).
- **Build ID**: stable identifier for one Rest bundle build, derived from the
  profile, route, variant, mode, source digest, and bundler configuration.
- **Bundle directory**: `Element/Rest/Target/Bundle/<BuildId>/<Variant>/`.
- **Manifest**: `manifest.json` inside the bundle directory, described below.
- **Runtime asset**: a file that is not inlined into the JS chunks but is
  required at runtime (worker, wasm, CSS, NLS, product config, extension
  assets). Every runtime asset MUST be listed in the manifest.
- **External**: a module specifier that is deliberately left outside the
  bundle. For a `bundled` workbench, externals are forbidden except declared
  runtime assets whose URL is resolved through the manifest.

## 3. Protocol Overview

```
Maintain                 Rest                         Sky
   |                      |                            |
   | 1. resolve route     |                            |
   |    variant/mode      |                            |
   |--------------------->|                            |
   | 2. BundleRequest     |                            |
   |                      | 3. compile (if needed)     |
   |                      | 4. plan graph              |
   |                      | 5. bundle + assets         |
   |                      | 6. write manifest atomically
   |<---------------------| 7. BundleReceipt           |
   | 8. validate manifest |                            |
   |----------------------|--------------------------->|
   |                      |                            | 9. read manifest
   |                      |                            | 10. emit shell/page
   |                      |                            |     + copy bundle
   |                      |                            | 11. Tauri embed
```

### 3.1 Step 1 — Maintain resolves the build plan

`Maintain` is the only actor that reads the build profile and route. It resolves
`Profile -> Route -> Variant -> Mode` and writes an explicit `BundleRequest`.
It MUST NOT let `Sky` infer the workbench variant from `Pack`, `Boot`, or
`Bundle` flags.

Required policy:

- `mode = bundled` only when the resolved route has a bundled workbench and the
  build is not a module-serving development build.
- A production profile MUST resolve to a bundled route or explicitly declare
  `mode = modules`; a `Bundle=true` flag alone MUST NOT silently produce a
  non-bundled production workbench.
- `variant` is selected here (for example `electron` for Tauri desktop).
- `entry` is a logical entry name, not a path chosen by `Sky`.

### 3.2 Step 2 — BundleRequest (Maintain → Rest)

The request is a JSON document, passed by path (`--Request <path>`) or by the
`LAND_REST_BUNDLE_REQUEST` environment variable:

```json
{
  "schema": "land.rest.bundle.request.v1",
  "buildId": "production-bundled-a8c4ddc1be15",
  "profile": "production-bundled",
  "route": "Bundled",
  "variant": "electron",
  "mode": "bundled",
  "entry": "workbench",
  "outDir": "Element/Rest/Target/Bundle",
  "baseUrl": "/RestBundle/electron/",
  "shims": ["rest-payload", "electron-ipc"],
  "overlays": ["nls", "telemetry", "phase-advance", "wind-preload", "electron-bootstrap", "skybridge", "workers"],
  "defines": {},
  "externals": [],
  "sourceDigest": "<sha256 of compiled Rest inputs>",
  "cacheKey": "<sha256 of sourceDigest + request fields>"
}
```

`Rest` MUST reject a request with an unknown schema, unknown variant, invalid
mode, or `mode=bundled` with a non-bundled entry. `Rest` MUST NOT read the
Land profile or route environment to guess missing fields.

### 3.3 Step 3 — Rest compile

`Rest` ensures the compiled platform tree exists:

- `Element/Rest/Target/Microsoft/VSCode/out/**`
- compiled extensions and their manifests
- NLS/product files and any source-to-output transforms

Compilation is idempotent and cacheable by `sourceDigest`.

### 3.4 Step 4 — Rest plan

`Rest` computes the bundle plan from the requested entry and its reachable
graph:

1. Select the entry file:
   - `electron` → `out/vs/code/electron-browser/workbench/workbench.js`
   - `browser` → `out/vs/code/browser/workbench/workbench.js`
   - `workbench` → `out/vs/code/browser/workbench/workbench.js` (the working web
     boot; `out/vs/workbench/browser/workbench.js` is a class module, not a boot
     entry)
   - `sessions` → `out/vs/sessions/electron-browser/sessions.js`
2. Walk static imports and known dynamic-import sites.
3. Apply the workbench transforms that rewrite computed-URL imports into
   literal imports so the bundler can follow them.
4. Classify every leaf as `entry`, `chunk`, `css`, `worker`, `wasm`, `nls`,
   `product`, or `extension-asset`.
5. Record every runtime asset that cannot be inlined.

The plan is internal to `Rest`; only the resulting manifest is public.

### 3.5 Step 5 — Rest bundle

`Rest` bundles with its Rolldown path:

- Format: ESM with code splitting for dynamic imports.
- Platform: browser.
- One logical entry, emitted as one entry chunk plus zero or more async/shared
  chunks.
- All workbench imports are bundled. Computed imports that cannot be resolved
  statically MUST either be rewritten to manifest assets or fail the build.
- CSS, workers, wasm, NLS, product JSON, and extension assets are copied into
  the bundle directory and listed in the manifest.
- Source maps are optional and listed when present.

### 3.6 Step 6 — Atomic publish

`Rest` writes the complete bundle into a temporary directory and publishes it
by atomic rename. It MUST NOT expose a manifest until every file in that
manifest exists. `Rest` then updates the build's `current` pointer only after
the manifest is complete.

### 3.7 Step 7 — BundleReceipt (Rest → Maintain)

`Rest` returns:

```json
{
  "schema": "land.rest.bundle.receipt.v1",
  "buildId": "...",
  "manifest": "Element/Rest/Target/Bundle/<buildId>/<variant>/manifest.json",
  "manifestDigest": "<sha256>",
  "status": "published"
}
```

### 3.8 Step 8 — Maintain validates

Before invoking `Sky`, `Maintain` MUST:

1. Parse the manifest and validate its schema.
2. Verify every declared file exists and matches its `sha256`.
3. Verify the entry chunk exists.
4. Verify the manifest contains no undeclared runtime assets.
5. For `mode=bundled`, reject any entry/chunk that imports an undeclared
   `/Static/Application/vs/**` module or any other unbundled VS Code path.
6. Pass the manifest path to `Sky` via `LAND_REST_BUNDLE_MANIFEST`.

A validation failure fails the build. There is no silent fallback to
`mode=modules` in a bundled profile.

### 3.9 Step 9–10 — Sky consumes the manifest

`Sky` reads the manifest and emits a page whose workbench bootstrap is:

```html
<script type="module">
  globalThis._VSCODE_FILE_ROOT = "<manifest.runtime.vscodeFileRoot>";
  await import("<manifest.base><manifest.entry>");
</script>
```

`Sky` applies the overlay list from the manifest before/around this bootstrap:
`nls`, `telemetry`, `phase-advance`, `wind-preload`, `electron-bootstrap`,
`skybridge`, and `workers` are Sky-owned components. The Electron overlay
order is fixed: `nls → telemetry → phase-advance → wind-preload →
electron-bootstrap → Rest bundle entry → skybridge`.

`Sky` MUST NOT:

- add the workbench entry to Vite/Rollup `input`,
- import `@codeeditorland/rest/.../out/vs/**` for the bundled workbench,
- resolve or bundle Rest's module graph,
- infer the variant from `Pack`/`Boot`/`Bundle`.

`Sky` copies the bundle directory into `Sky/Target/RestBundle/<variant>/` (the
`/RestBundle/...` URL space) so the Tauri frontend contains it. `Sky` continues
to bundle only its own shell, Wind UI, Worker UI, and overlay code.

### 3.11 Step 11 — Tauri embed

`Mountain`/Tauri embeds the final frontend including `Target/frontend/RestBundle/`.
The `Prepare_Frontend` step copies all non-`Static` Sky output (including
`RestBundle/`) into the embedded frontend, so no `Static` drop can lose the
bundle. The embedded asset resolver serves `manifest.base` paths from that
directory. No build-time behavior is required beyond embedding and retaining
the manifest.

## 4. Manifest schema (`land.rest.bundle.v1`)

```json
{
  "schema": "land.rest.bundle.v1",
  "buildId": "production-bundled-a8c4ddc1be15",
  "producer": {
    "name": "Rest",
    "version": "0.0.1"
  },
  "profile": "production-bundled",
  "route": "Bundled",
  "variant": "electron",
  "mode": "bundled",
  "base": "/RestBundle/electron/",
  "entry": "workbench-4f9c1e2a.js",
  "shims": ["rest-payload", "electron-ipc"],
  "overlays": ["nls", "telemetry", "phase-advance", "wind-preload", "electron-bootstrap", "skybridge", "workers"],
  "files": [
    {
      "path": "workbench-4f9c1e2a.js",
      "kind": "entry",
      "bytes": 123456,
      "sha256": "..."
    },
    {
      "path": "chunks/workbench.desktop.main-8b1d2c3e.js",
      "kind": "chunk",
      "bytes": 654321,
      "sha256": "..."
    },
    {
      "path": "assets/worker-....js",
      "kind": "worker",
      "bytes": 12345,
      "sha256": "..."
    }
  ],
  "runtime": {
    "vscodeFileRoot": "/Static/Application/",
    "workerBase": "/Worker.js",
    "nls": "/Static/Application/vs/nls.js",
    "product": "/Static/Application/product.json"
  },
  "runtimeAssets": [
    { "path": "/Static/Application/vs/nls.js", "kind": "nls" },
    { "path": "/Static/Application/product.json", "kind": "product" }
  ],
  "inputs": {
    "sourceDigest": "...",
    "cacheKey": "...",
    "entry": "workbench",
    "pack": "electron",
    "boot": true
  },
  "createdAt": "2026-12-22T17:00:00Z"
}
```

Rules:

- `schema` is exact and versioned.
- `entry` is relative to `base`.
- Every file loaded at runtime is in `files`; `kind` is one of `entry`,
  `chunk`, `css`, `worker`, `wasm`, `nls`, `product`, `asset`, `sourcemap`.
- `sha256` is lowercase hex of the file bytes.
- `buildId` and `inputs.cacheKey` are deterministic for identical inputs.
- `runtime.vscodeFileRoot` is the declared root for runtime-only assets. In the
  current integration it is `/Static/Application/` (nls, product, extensions,
  node_modules, and any runtime dynamic assets); the JS entry/chunks live under
  `base`. Every runtime URL that can be requested MUST be listed in
  `runtimeAssets`; an undeclared `/Static/Application/vs/**` module import is a
  validation failure.
- `shims` and `overlays` MUST be copied from the resolved plan row; Sky MUST
  reject a manifest whose `overlays` are not known.
- The manifest is immutable after publish.

## 5. Invariants

1. **Single producer.** Only `Rest` writes workbench bundle files and the
   manifest.
2. **Single consumer graph.** In `mode=bundled`, `Sky` does not resolve Rest's
   workbench graph; its Rollup/Vite input contains only shell/UI code.
3. **Manifest completeness.** Every runtime URL loaded by the bundled
   workbench closure is either inside a declared JS chunk or a declared runtime
   asset.
4. **Atomic handoff.** `Sky` sees either a complete, validated manifest or no
   manifest; it never sees a partially written bundle.
5. **Explicit mode.** `modules` and `bundled` are explicit request fields;
   production-bundled builds fail rather than fall back.
6. **Route authority.** `Maintain`/`Build::Route` chooses profile, route,
   variant, and mode; `Rest` validates the request; `Sky` does not infer them.
7. **No double bundling.** `Sky` must not re-bundle files already emitted by
   `Rest`; it references them from the manifest.
8. **Cache correctness.** Rest's cache key covers compiled source digest and
   bundler options; Sky's build cache key includes the manifest digest.

## 6. Mode and profile mapping

| Mode      | Who serves modules                                | Use                        |
| --------- | ------------------------------------------------- | -------------------------- |
| `modules` | Rest/Tauri serves per-module `out/vs/**` files    | Dev/watch, debugging, HMR  |
| `bundled` | Rest emits chunks; Sky/Tauri serve manifest files | Production and bundled dev |

`Build::Route` MUST map:

- `production` → `mode=bundled` with `variant=electron` for Tauri; the plan row
  is authoritative even when the shell route remains `Sidecar`/`Static`.
- `production-bundled` / `production-embedded` → `mode=bundled`,
  `variant=electron` for Tauri, with `Boot=true`/pack metadata used only by
  Rest's entry selection.
- `debug-*-bundled` → `mode=bundled` when the profile says so; otherwise
  `modules`.
- `Bundle=true` alone is insufficient: `mode` is an explicit resolved field,
  not an inference from a flag.

The current `production` profile resolves to `Sidecar`, `Variant=Mountain`,
`Pack=(empty)`, `Boot=false`. Under this protocol the central decision table
overrides that legacy inference: `production` resolves `mode=bundled`,
`variant=electron`, and `Sky` consumes the Rest manifest. The old `Pack`/`Boot`
values are retained only for compatibility diagnostics; they are not read by
`Sky` in bundled mode.

## 7. Failure and recovery rules

| Failure                                                               | Result                                                         |
| --------------------------------------------------------------------- | -------------------------------------------------------------- |
| Rest compile fails                                                    | Build fails; no manifest.                                      |
| Rest bundle fails                                                     | Build fails; no manifest; previous bundle remains untouched.   |
| Manifest missing/invalid                                              | Maintain fails before Sky; no page emitted.                    |
| File hash mismatch                                                    | Maintain fails; no page emitted.                               |
| Undeclared `/Static/Application/vs/**` import in bundled entry/chunks | Maintain fails; report offending file/import.                  |
| Missing runtime asset                                                 | Rest fails; manifest not published.                            |
| Stale `current` pointer                                               | Maintain uses explicit `buildId`; never reads a stale pointer. |
| Cache hit with changed defines/config                                 | Cache key changes; rebuild.                                    |

Recovery is always: fix the request/inputs and rerun the Rest bundle; do not
publish a partial bundle and do not fall back to per-module serving in a
bundled profile.

## 8. Suggested API surface

Rest:

```text
Rest WorkbenchBundle --Request <BundleRequest.json> --Out <BundleDir>
```

or Rust:

```text
Rest::Bundle::Workbench::Plan(request) -> Plan
Rest::Bundle::Workbench::Emit(plan) -> Receipt
Rest::Bundle::Manifest::Read(path) -> Manifest
Rest::Bundle::Manifest::Verify(manifest, dir) -> Result
```

Maintain:

```text
LAND_REST_BUNDLE_REQUEST=<path>
LAND_REST_BUNDLE_MANIFEST=<path>
```

Sky:

```text
ReadRestBundleManifest(path) -> Manifest
EmitRestBundlePage(manifest) -> PageScript
```

## 9. Migration plan

1. Add manifest/request/receipt structs and validation in Rest; add tests for
   round-trip, hashing, and atomic publish.
2. Add Rest workbench bundling (`WorkbenchBundle`) using Rolldown with
   multi-entry/code-splitting and the existing computed-import transform; emit
   manifest + runtime assets.
3. Update `Maintain` to resolve `BundleRequest` from `Build::Route`, run Rest
   before Sky, validate the manifest, and pass its path to Sky.
4. Update Sky to consume the manifest, remove the workbench from Vite/Rollup
   `input`/`BundledInputs`, and copy the bundle directory into the frontend.
5. Replace Sky's `Pack`/`Boot`/`BundledVariantFor` selection with the
   manifest-driven layout; the root page must select the Rest-produced
   workbench entry for every variant.
6. Make the central plan row resolve `production` to `mode=bundled`,
   `variant=electron`, and rebuild; verify the runtime network has no
   undeclared `/Static/Application/vs/**` requests.
7. Add dev `modules` mode using the same manifest shape so watch/HMR can
   bypass bundling without a second consumer contract.

## 10. Acceptance criteria

- `production-bundled` build emits `manifest.json` with `mode=bundled`.
- `Mountain`/Tauri final frontend contains every manifest file.
- Root page imports `manifest.base + manifest.entry`; it does not import
  `/Static/Application/vs/code/electron-browser/workbench/workbench.js`.
- All three primary variants (`electron`, `browser`, `workbench`) have a
  decision row, a Rest entry, a shim set, and a Sky overlay profile; the
  `electron` bundle contains the Rest payloads and runs the preload/bootstrap/
  SkyBridge overlay chain.
- At runtime, the workbench loads with no undeclared `/Static/Application/vs/**`
  requests; any such request is either absent or listed as a runtime asset.
- Workbench smoke checks (open folder, command palette, extension host) pass.
- Missing manifest or hash mismatch fails the build with a clear error.
- Changing a Rest input or bundle option changes `buildId`/`cacheKey` and
  invalidates Sky's cache.

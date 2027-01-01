# [`Rest`][Rest] ⛱️–[`Sky`][Sky] 🌌 Workbench Bundle Protocol

Status: **implemented**. The manifest/request types live in
`Element/Rest/Configuration/Source/Bundle/Manifest.rs`, the producer in
`Element/Rest/Configuration/Source/Bundle/Workbench.rs` and
`Element/Rest/Configuration/Source/CLI/Run/Build/WorkbenchBundle.rs`, the plan
and validation handoff in
`Element/Maintain/Configuration/Source/Build/Contract/Decision.rs` and
`Element/Maintain/Configuration/Source/Build/Transaction/Bundle.rs`, and the
[`Sky`][Sky] 🌌 consumer in `Element/Sky/Source/Function/RestBundle.ts`,
`Element/Sky/Source/Workbench/Manifest.astro` and `Element/Sky/astro.config.ts`.
The sections below describe the protocol as implemented.

---

## Table of Contents 📑

1. [Purpose](#1-purpose)
2. [Terms](#2-terms)
3. [Protocol Overview](#3-protocol-overview)
4. [Manifest schema (`land.rest.bundle.v1`)](#4-manifest-schema-landrestbundlev1)
5. [Invariants](#5-invariants)
6. [Mode and profile mapping](#6-mode-and-profile-mapping)
7. [Failure and recovery rules](#7-failure-and-recovery-rules)
8. [API surface](#8-api-surface)
9. [Implementation map](#9-implementation-map)
10. [Current limits](#10-current-limits)

---

## 1. Purpose 🎯

Define one contract between [`Maintain`][Maintain] 💪🏻, [`Rest`][Rest] ⛱️, and
[`Sky`][Sky] 🌌 for bundling the VS Code workbench. [`Rest`][Rest] ⛱️ is
upstream of [`Sky`][Sky] 🌌 in the artifact DAG: [`Sky`][Sky] 🌌 depends on
`@codeeditorland/rest`, and [`Rest`][Rest] ⛱️ owns the compiled VS Code tree,
its module graph, extensions, workers, wasm, NLS, and product configuration.
[`Sky`][Sky] 🌌 must consume a **prebuilt [`Rest`][Rest] ⛱️ bundle**, not walk
[`Rest`][Rest] ⛱️'s source/module graph with Vite/Rollup.

The protocol separates three authorities:

| Actor                                                   | Authority                                                                                                                                                                       |
| ------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`Maintain`][Maintain] 💪🏻 (`Build::Contract::Decision`) | Resolve profile, route, variant, mode, defines, and output policy.                                                                                                              |
| [`Rest`][Rest] ⛱️                                       | Compile the VS Code platform; plan and bundle the workbench closure; emit the manifest and files.                                                                               |
| [`Sky`][Sky] 🌌                                         | Build the shell, pages, [`Wind`][Wind] 🍃 UI, and [`Worker`][Worker] 🍩 UI; load the [`Rest`][Rest] ⛱️ bundle from its manifest; never resolve `out/vs/**` for a bundled route. |

The protocol is **transport-neutral**: it is a directory + manifest contract. It
can be carried by a CLI invocation, a Rust function call, or an environment
variable during the build.

### 1.1 Requirement formalization

The requirement is not "make [`Sky`][Sky] 🌌 call Vite with more inputs". It is:

> **[`Rest`][Rest] ⛱️ must own the VS Code workbench graph and emit a complete,
> verified, variant-specific bundle. [`Sky`][Sky] 🌌 must consume that bundle
> and apply only its shell/UI overlays. Every route/variant decision must be
> made once, in one central decision table, so new variants can be added without
> duplicating conditions in [`Sky`][Sky] 🌌, [`Rest`][Rest] ⛱️, or
> [`Maintain`][Maintain] 💪🏻.**

### Goals

1. **One decision authority.** [`Maintain`][Maintain] 💪🏻 resolves one plan row
   containing `mode`, `variant`, `entry`, `shims`, `overlays`, `base`, and
   `buildID`. [`Rest`][Rest] ⛱️ validates the plan; [`Sky`][Sky] 🌌 renders the
   plan. No component infers a workbench variant from `Bundle`, `Pack`, `Boot`,
   or `Variant` flags.
2. **[`Rest`][Rest] ⛱️ owns platform bundling.** [`Rest`][Rest] ⛱️ compiles,
   transforms, shims, and bundles the VS Code workbench (including Electron
   payloads/shim). [`Sky`][Sky] 🌌 must not put `out/vs/**` in its Vite/Rollup
   graph.
3. **[`Sky`][Sky] 🌌 owns the overlay layer only.** [`Sky`][Sky] 🌌 bundles its
   shell, [`Wind`][Wind] 🍃 UI, [`Worker`][Worker] 🍩 UI,
   NLS/telemetry/phase/preload/bootstrap/SkyBridge overlays, and imports the
   [`Rest`][Rest] ⛱️ bundle entry at runtime from the manifest.
4. **Every variant is data-driven.** `electron`, `browser`, and `workbench` (and
   any future variant) are rows in the decision table, not `if` chains scattered
   across [`Sky`][Sky] 🌌, `RouteShell`, and `astro.config.ts`.
5. **Electron is shimmed by [`Rest`][Rest] ⛱️.** The Electron workbench entry is
   bundled only after [`Rest`][Rest] ⛱️'s payload/polyfill transforms are
   applied. [`Sky`][Sky] 🌌 still owns the host-side Electron
   preload/bootstrap/SkyBridge overlay chain.
6. **Production fails closed.** A production bundle route with a missing, stale,
   or incomplete manifest fails the build; it never silently falls back to
   per-module serving.
7. **Versatile by construction.** A new variant requires: one decision row, one
   [`Rest`][Rest] ⛱️ entry selection, one [`Sky`][Sky] 🌌 overlay profile, and
   one test/fixture. No new Vite workbench input or duplicated
   `BundledVariantFor` condition.

### Non-goals

- Replacing [`Sky`][Sky] 🌌's Vite/Astro bundling of shell, [`Wind`][Wind] 🍃,
  [`Worker`][Worker] 🍩, or overlays.
- Bundling the extension host ([`Cocoon`][Cocoon] 🦋) into the web workbench
  bundle.
- Serving the entire VS Code tree from one file; the manifest declares the files
  the workbench bundle produced, while runtime assets stay in the compiled tree.
- Changing the Tauri embed mechanism beyond including the bundle directory.

### Actor swimlanes

| Step | [`Maintain`][Maintain] 💪🏻                   | [`Rest`][Rest] ⛱️                | [`Sky`][Sky] 🌌                   | Tauri/Mountain          |
| ---- | ------------------------------------------- | -------------------------------- | --------------------------------- | ----------------------- |
| 1    | Resolve profile/route into one plan row     | -                                | -                                 | -                       |
| 2    | Write `BundleRequest` / pass explicit flags | -                                | -                                 | -                       |
| 3    | -                                           | Use the compiled platform tree   | -                                 | -                       |
| 4    | -                                           | Plan graph + apply shims         | -                                 | -                       |
| 5    | -                                           | Bundle graph + manifest (atomic) | -                                 | -                       |
| 6    | Validate manifest/files/hashes              | -                                | -                                 | -                       |
| 7    | Pass `LAND_REST_BUNDLE_MANIFEST`            | -                                | Read manifest                     | -                       |
| 8    | -                                           | -                                | Emit page + overlays, copy bundle | -                       |
| 9    | -                                           | -                                | -                                 | Embed frontend + bundle |

### 1.2 Central decision table

The plan row is the only place a variant is selected. [`Maintain`][Maintain] 💪🏻
computes it from the profile/route; [`Rest`][Rest] ⛱️ receives the resolved
values; [`Sky`][Sky] 🌌 consumes the resulting manifest.

| Plan field | Values                                                                                            | Owner                                         |
| ---------- | ------------------------------------------------------------------------------------------------- | --------------------------------------------- |
| `mode`     | `modules`, `bundled`                                                                              | [`Maintain`][Maintain] 💪🏻                     |
| `variant`  | `electron`, `browser`, `workbench`, `sessions`                                                    | [`Maintain`][Maintain] 💪🏻                     |
| `entry`    | logical entry (`workbench`)                                                                       | [`Maintain`][Maintain] 💪🏻 → [`Rest`][Rest] ⛱️ |
| `shims`    | `rest-payload`, `electron-ipc`                                                                    | [`Rest`][Rest] ⛱️                             |
| `overlays` | `nls`, `telemetry`, `phase-advance`, `wind-preload`, `electron-bootstrap`, `skybridge`, `workers` | [`Maintain`][Maintain] 💪🏻 → [`Sky`][Sky] 🌌   |
| `base`     | `/RestBundle/<variant>/`                                                                          | [`Maintain`][Maintain] 💪🏻                     |
| `buildID`  | content/config digest                                                                             | [`Maintain`][Maintain] 💪🏻 → [`Rest`][Rest] ⛱️ |

Variant rows:

| Variant     | [`Rest`][Rest] ⛱️ entry (after compile/shim)                                                                                          | [`Rest`][Rest] shims           | [`Sky`][Sky] 🌌 overlays                                                                          |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------ | ------------------------------------------------------------------------------------------------- |
| `electron`  | `vs/code/electron-browser/workbench/workbench.js`                                                                                     | `rest-payload`, `electron-ipc` | `nls`, `telemetry`, `phase-advance`, `wind-preload`, `electron-bootstrap`, `skybridge`, `workers` |
| `browser`   | `vs/code/browser/workbench/workbench.js`                                                                                              | `rest-payload`                 | `nls`, `telemetry`, `workers`                                                                     |
| `workbench` | `vs/code/browser/workbench/workbench.js` (working web boot; the `vs/workbench/browser/workbench.js` class module is not a boot entry) | `rest-payload`                 | `nls`, `telemetry`, `workers`                                                                     |
| `sessions`  | `vs/sessions/electron-browser/sessions.js` (computed import rewritten to `../sessions.desktop.main.js`)                               | `rest-payload`                 | `nls`, `telemetry`, `workers`                                                                     |

Rules:

- `shims` are applied by [`Rest`][Rest] ⛱️ **before** bundling; they are part of
  the bundle entry, not a [`Sky`][Sky] 🌌 Vite input.
- The `electron` and `sessions` boot entries have a computed
  `await import(workbenchUrl)`; [`Rest`][Rest] ⛱️ rewrites it to a literal
  relative import so Rolldown can follow the workbench graph.
- `overlays` are rendered by [`Sky`][Sky] 🌌 **around** the [`Rest`][Rest] ⛱️
  bundle; they are not platform code and do not enter the [`Rest`][Rest] ⛱️
  bundle.
- A missing variant row is a build error, never an implicit fallback.
- The plan row is logged once before the build; the manifest repeats it so
  [`Sky`][Sky] 🌌 and post-build verification can assert the same values.

---

## 2. Terms 📖

- **Mode**: `modules` (per-module serving, development/watch) or `bundled` (a
  prebuilt JS bundle, currently `workbench.entry.js`, for the workbench
  closure).
- **Variant**: the workbench target, for example `electron` (Tauri/Electron
  desktop workbench), `browser`, `sessions`, or `workbench` (base web
  workbench).
- **Build ID**: stable identifier for one [`Rest`][Rest] ⛱️ bundle build,
  derived from the profile, route, variant, mode, source digest, and bundler
  configuration.
- **Bundle directory**: `Element/Rest/Target/Bundle/<BuildID>/<Variant>/`.
- **Manifest**: `manifest.json` inside the bundle directory, described below.
- **Runtime asset**: a file that is not inlined into the JS chunks but is
  required at runtime (worker, wasm, CSS, NLS, product config, extension
  assets). It stays in the compiled tree at `/Static/Application/`; the current
  producer does not copy it into the bundle or list it in the manifest.
- **External**: a module specifier that is deliberately left outside the bundle.
  For a `bundled` workbench, externals are forbidden.

---

## 3. Protocol Overview 🔌

```
Maintain                 Rest                         Sky
   |                      |                            |
   | 1. resolve route     |                            |
   |    variant/mode      |                            |
   |--------------------->|                            |
   | 2. BundleRequest     |                            |
    |                      | 3. use compiled tree       |
    |                      | 4. plan graph              |
    |                      | 5. bundle graph            |
    |                      | 6. write manifest atomically
    |<---------------------| 7. manifest + stdout       |
   | 8. validate manifest |                            |
   |----------------------|--------------------------->|
   |                      |                            | 9. read manifest
   |                      |                            | 10. emit shell/page
    |                      |                            |     + copy manifest files
   |                      |                            | 11. Tauri embed
```

### 3.1 Step 1 - [`Maintain`][Maintain] 💪🏻 resolves the build plan

[`Maintain`][Maintain] 💪🏻 is the only actor that reads the build profile and
route. It resolves `Profile -> Route -> Variant -> Mode` and writes an explicit
`BundleRequest`. It MUST NOT let [`Sky`][Sky] 🌌 infer the workbench variant
from `Pack`, `Boot`, or `Bundle` flags.

Required policy:

- `mode = bundled` only when the resolved route has a bundled workbench and the
  build is not a module-serving development build.
- A production profile MUST resolve to a bundled route or explicitly declare
  `mode = modules`; a `Bundle=true` flag alone MUST NOT silently produce a
  non-bundled production workbench.
- `variant` is selected here (for example `electron` for Tauri desktop).
- `entry` is a logical entry name, not a path chosen by [`Sky`][Sky] 🌌.

### 3.2 Step 2 - BundleRequest ([`Maintain`][Maintain] 💪🏻 → [`Rest`][Rest] ⛱️)

The request is a JSON document, passed by path (`--Request <path>`) or by the
`LAND_REST_BUNDLE_REQUEST` environment variable:

```json
{
	"schema": "land.rest.bundle.request.v1",
	"buildID": "production-bundled-a8c4ddc1be15",
	"profile": "production-bundled",
	"route": "Bundled",
	"variant": "electron",
	"mode": "bundled",
	"entry": "workbench",
	"outDir": "Element/Rest/Target/Bundle",
	"baseURL": "/RestBundle/electron/",
	"shims": ["rest-payload", "electron-ipc"],
	"overlays": [
		"nls",
		"telemetry",
		"phase-advance",
		"wind-preload",
		"electron-bootstrap",
		"skybridge",
		"workers"
	],
	"defines": {},
	"externals": [],
	"sourceDigest": "<sha256 of compiled Rest inputs>",
	"cacheKey": "<sha256 of sourceDigest + request fields>"
}
```

[`Rest`][Rest] ⛱️ MUST reject a request with an unknown schema, unknown variant,
invalid mode, or `mode=bundled` with a non-bundled entry. [`Rest`][Rest] ⛱️ MUST
NOT read the Land profile or route environment to guess missing fields.

### 3.3 Step 3 - [`Rest`][Rest] ⛱️ compile

`WorkbenchBundle` does **not** compile the platform tree; it requires the
compiled tree to already exist (produced by `Rest server`/`Rest Compile`):

- `Element/Rest/Target/Microsoft/VSCode/out/**`
- compiled extensions and their manifests
- NLS/product files and any source-to-output transforms

`Bundle::Workbench::Fn` resolves the tree from the working directory's known
layouts and refuses a missing compiled tree or missing entry as `Err`.

### 3.4 Step 4 - [`Rest`][Rest] ⛱️ plan

`Bundle::Workbench::Fn` selects the requested entry and its reachable graph:

1. Select the entry file:
    - `electron` → `out/vs/code/electron-browser/workbench/workbench.js`
    - `browser` → `out/vs/code/browser/workbench/workbench.js`
    - `workbench` → `out/vs/code/browser/workbench/workbench.js` (the working
      web boot; `out/vs/workbench/browser/workbench.js` is a class module, not a
      boot entry)
    - `sessions` → `out/vs/sessions/electron-browser/sessions.js`
2. Walk static imports and known dynamic-import sites.
3. Apply the workbench transforms that rewrite computed-URL imports into literal
   imports so the bundler can follow them.
4. Classify every produced file as `entry`, `chunk`, `css`, `wasm`, `sourcemap`,
   `product` or `asset`.
5. Record every produced file with its byte length and SHA-256.

The plan is internal to [`Rest`][Rest] ⛱️; only the resulting manifest and files
are public. Runtime assets that are resolved by `FileAccess` or
`importAMDNodeModule` (CSS, workers, wasm, NLS, product JSON, extensions) stay
in the compiled tree at `/Static/Application/`; the current producer does not
copy them into the bundle.

### 3.5 Step 5 - [`Rest`][Rest] ⛱️ bundle

[`Rest`][Rest] ⛱️ bundles with its Rolldown path:

- Format: ESM for the browser; the entry file is `workbench.entry.js`.
- Platform: browser.
- One logical entry; `CodeSplitting` and source maps are off in this path.
- All workbench imports are bundled. Computed imports that cannot be resolved
  statically MUST either be rewritten to manifest assets or fail the build.
- The manifest lists every file the bundle produced (`Collect_Files`), sorted by
  path; `manifest.json` is written last.

### 3.6 Step 6 - Atomic publish

[`Rest`][Rest] ⛱️ writes the complete bundle into a sibling staging directory
(`.<name>.staging-<pid>`), writes `manifest.json` there, and publishes by
renaming the staging directory onto `<Out>` (moving any previous tree aside and
restoring it if the rename fails). It does not expose a manifest until every
file in that manifest exists, and it keeps no `current` pointer.

### 3.7 Step 7 - BundleReceipt ([`Rest`][Rest] ⛱️ → [`Maintain`][Maintain] 💪🏻)

There is no receipt document: `Rest WorkbenchBundle` prints
`workbench-bundle\tmanifest=<path>\tfiles=<n>\tentry=<name>` and returns the
published `Manifest`. [`Maintain`][Maintain] 💪🏻 reads and validates
`<Out>/manifest.json` directly; the manifest is the handoff.

### 3.8 Step 8 - [`Maintain`][Maintain] 💪🏻 validates

Before invoking [`Sky`][Sky] 🌌, [`Maintain`][Maintain] 💪🏻 MUST:

1. Parse the manifest and validate its schema.
2. When present, require `buildID`, `variant` and `mode` to match the plan row.
3. Verify every declared file is a safe relative path, exists, and matches its
   `sha256`.
4. Verify the entry is a safe relative path, exists, and is listed in `files`.
5. For `mode=bundled`, require the manifest `base` to match the plan row and
   require `runtime.vscodeFileRoot` to be a safe URL path under that `base` (the
   bundle mount; a relative value resolves against `base`).
6. Pass the manifest path to [`Sky`][Sky] 🌌 via `LAND_REST_BUNDLE_MANIFEST`,
   along with `LAND_REST_BUNDLE_DIR`, `LAND_REST_BUNDLE_VARIANT`,
   `LAND_REST_BUNDLE_BASE`, `LAND_REST_BUNDLE_BUILD_ID`,
   `LAND_REST_BUNDLE_MODE`, `LAND_REST_BUNDLE_REQUEST`, `LandBundleCacheKey` and
   `LandBundleManifestDigest`.

A validation failure fails the build. There is no silent fallback to
`mode=modules` in a bundled profile.

### 3.9 Step 9–10 - [`Sky`][Sky] 🌌 consumes the manifest

[`Sky`][Sky] 🌌 reads the manifest and emits a page whose workbench bootstrap
is:

```html
<script type="module">
	globalThis._VSCODE_FILE_ROOT = "<manifest.runtime.vscodeFileRoot>";
	await import("<manifest.base><manifest.entry>");
</script>
```

[`Sky`][Sky] 🌌 applies the overlay list from the manifest before/around this
bootstrap: `nls`, `telemetry`, `phase-advance`, `wind-preload`,
`electron-bootstrap`, `skybridge`, and `workers` are Sky-owned components. The
Electron overlay order is fixed:
`nls → telemetry → phase-advance → wind-preload → electron-bootstrap → Rest bundle entry → skybridge`;
browser, sessions and workbench use `nls → telemetry → Rest bundle entry`. The
actual page shell is `Source/Workbench/Manifest.astro`, which requires
`LAND_REST_BUNDLE_MANIFEST` and imports the entry with `@vite-ignore`.

[`Sky`][Sky] 🌌 MUST NOT:

- add the workbench entry to Vite/Rollup `input`,
- import `@codeeditorland/rest/.../out/vs/**` for the bundled workbench,
- resolve or bundle [`Rest`][Rest] ⛱️'s module graph,
- infer the variant from `Pack`/`Boot`/`Bundle`.

[`Sky`][Sky] 🌌 verifies every manifest-declared file (bytes and `sha256`) and
copies it into `Target/RestBundle/<variant>/` (the `/RestBundle/...` URL space)
so the Tauri frontend contains it. [`Sky`][Sky] 🌌 continues to bundle only its
own shell, [`Wind`][Wind] 🍃 UI, Worker UI, and overlay code.

### 3.10 Step 11 - Tauri embed

[`Mountain`][Mountain] ⛰️/Tauri embeds the final frontend including
`Target/frontend/RestBundle/`. The `Prepare_Frontend` step copies all
non-`Static` [`Sky`][Sky] 🌌 output (including `RestBundle/`) into the embedded
frontend, so no `Static` drop can lose the bundle. The embedded asset resolver
serves `manifest.base` paths from that directory. No build-time behavior is
required beyond embedding and retaining the manifest.

---

## 4. Manifest schema (`land.rest.bundle.v1`) 📦

```json
{
	"schema": "land.rest.bundle.v1",
	"buildID": "production-bundled-a8c4ddc1be15",
	"producer": {
		"name": "Rest",
		"version": "0.0.1"
	},
	"profile": "production-bundled",
	"route": "Bundled",
	"variant": "electron",
	"mode": "bundled",
	"base": "/RestBundle/electron/",
	"entry": "workbench.entry.js",
	"shims": ["rest-payload", "electron-ipc"],
	"overlays": [
		"nls",
		"telemetry",
		"phase-advance",
		"wind-preload",
		"electron-bootstrap",
		"skybridge",
		"workers"
	],
	"files": [
		{
			"path": "workbench.entry.js",
			"kind": "entry",
			"bytes": 123456,
			"sha256": "..."
		}
	],
	"runtime": {
		"vscodeFileRoot": "/RestBundle/electron/",
		"workerBase": "/Worker.js",
		"nls": "/Static/Application/vs/nls.js",
		"product": "/Static/Application/product.json"
	},
	"inputs": {
		"sourceDigest": "...",
		"cacheKey": "...",
		"entry": "workbench"
	}
}
```

Rules:

- `schema` is exact and versioned.
- `entry` is relative to `base`.
- `files` lists every file the bundle produced; `kind` is one of `entry`,
  `chunk`, `css`, `worker`, `wasm`, `nls`, `product`, `asset`, `sourcemap`.
- `sha256` is lowercase hex of the file bytes.
- `buildID` and `inputs.cacheKey` are deterministic for identical inputs.
- `runtime.vscodeFileRoot` is the root the workbench's `FileAccess` resolves
  computed imports against. In `bundled` mode the producer emits the normalised
  request `baseURL` (`/RestBundle/<variant>/`), so the root is the bundle mount
  and is under `base`; in `modules` mode the root is `/Static/Application/`.
  Runtime-only assets (CSS, workers, wasm, NLS, product, extensions) stay in the
  compiled tree at `/Static/Application/` and are not listed in `files`; the
  manifest only declares files the bundle produced. The explicit `nls`,
  `product` and `workerBase` URLs keep naming that tree because they are not
  under `manifest.base`.
- `shims` and `overlays` are copied from the resolved plan row by the producer.
  [`Sky`][Sky] 🌌's validator checks the schema, mode, variant, base, entry,
  files and runtime root; it does not currently validate the `shims` or
  `overlays` values themselves.
- The manifest is immutable after publish.

---

## 5. Invariants 🔒

1. **Single producer.** Only [`Rest`][Rest] ⛱️ writes workbench bundle files and
   the manifest.
2. **Single consumer graph.** In `mode=bundled`, [`Sky`][Sky] 🌌 does not
   resolve [`Rest`][Rest] ⛱️'s workbench graph; its Rollup/Vite input contains
   only shell/UI code.
3. **Manifest completeness.** Every file loaded from the bundle directory is
   declared in `files`. Runtime assets stay in the compiled tree at
   `/Static/Application/` and are not listed by the current producer.
4. **Atomic handoff.** [`Sky`][Sky] 🌌 sees either a complete, validated
   manifest or no manifest; it never sees a partially written bundle.
5. **Explicit mode.** `modules` and `bundled` are explicit request fields;
   production-bundled builds fail rather than fall back.
6. **Route authority.** [`Maintain`][Maintain] 💪🏻 (`Build::Contract::Decision`)
   chooses profile, route, variant, and mode; [`Rest`][Rest] ⛱️ validates the
   request; [`Sky`][Sky] 🌌 does not infer them.
7. **No double bundling.** [`Sky`][Sky] 🌌 must not re-bundle files already
   emitted by [`Rest`][Rest] ⛱️; it references them from the manifest.
8. **Cache correctness.** [`Maintain`][Maintain] 💪🏻's cache key covers the
   compiled source digest and request fields; `LandBundleManifestDigest` records
   the manifest digest for the build scripts.

---

## 6. Mode and profile mapping 🗺️

| Mode      | Who serves modules                                                           | Use                        |
| --------- | ---------------------------------------------------------------------------- | -------------------------- |
| `modules` | Rest/Tauri serves per-module `out/vs/**` files                               | Dev/watch, debugging, HMR  |
| `bundled` | [`Rest`][Rest] ⛱️ emits the workbench bundle; Sky/Tauri serve manifest files | Production and bundled dev |

`Build::Contract::Decision` MUST map:

- `production` → `mode=bundled` with `variant=electron` for Tauri; the plan row
  is authoritative even when the shell route remains `Sidecar`/`Static`.
- `production-bundled` / `production-embedded` → `mode=bundled`,
  `variant=electron` for Tauri, with `Boot=true`/pack metadata retained only for
  compatibility diagnostics.
- `debug-*-bundled` → `mode=bundled` when the profile says so; otherwise
  `modules`.
- `Bundle=true` alone is insufficient: `mode` is an explicit resolved field, not
  an inference from a flag.

`Build::Contract::Decision::Resolve::Fn` implements this table:
`production`/`release` profiles and `*bundled*` profiles resolve to
`mode=bundled`; debug profiles without a bundled Route resolve to
`mode=modules`; a Tauri route resolves to `variant=electron`, a browser route to
`browser`, sessions profiles to `sessions`, and workbench profiles to
`workbench`. `LandBundleMode` and `LandBundleVariant` are explicit overrides.
`Pack`/`Boot` values are retained only for compatibility diagnostics; they are
not read by [`Sky`][Sky] 🌌 in manifest mode.

---

## 7. Failure and recovery rules 🛡️

| Failure                                                           | Result                                                                                      |
| ----------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| Compiled [`Rest`][Rest] ⛱️ tree or entry missing                  | [`Rest`][Rest] `WorkbenchBundle` fails; no manifest.                                        |
| [`Rest`][Rest] ⛱️ bundle fails                                    | Build fails; no manifest; the staging directory is removed and the previous bundle remains. |
| Manifest missing/invalid                                          | [`Maintain`][Maintain] 💪🏻 fails before [`Sky`][Sky] 🌌; no page emitted.                    |
| File hash mismatch                                                | [`Maintain`][Maintain] 💪🏻 fails; no page emitted.                                           |
| `runtime.vscodeFileRoot` not under `base` in bundled mode         | [`Maintain`][Maintain] 💪🏻 fails; [`Sky`][Sky] 🌌 also rejects the manifest.                 |
| Unknown variant/mode, non-workbench entry, or non-empty externals | [`Rest`][Rest] ⛱️ refuses; no manifest.                                                     |
| Publish rename fails                                              | The previous bundle is restored; build fails.                                               |
| Cache hit with changed defines/config                             | Cache key changes; rebuild.                                                                 |

Recovery is always: fix the request/inputs and rerun the [`Rest`][Rest] ⛱️
bundle; do not publish a partial bundle and do not fall back to per-module
serving in a bundled profile.

---

## 8. API surface 🧩

[`Rest`][Rest] ⛱️:

```text
Rest WorkbenchBundle --Request <BundleRequest.json> --Out <BundleDir>
```

or Rust (`Element/Rest/Configuration/Source/Bundle/`):

```text
Rest::Bundle::Workbench::Fn(Request, Out) -> Result<Manifest>
Rest::Bundle::Manifest::Read(path) -> Result<Manifest>
Rest::Bundle::Manifest::Write(path, manifest) -> Result<()>
manifest.Verify(dir) -> Result<()>
```

[`Maintain`][Maintain] 💪🏻 (`Element/Maintain/Configuration/Source/Build/`):

```text
Build::Contract::Decision::Resolve::Fn(Profile, Row, Environment) -> Type<Struct>
Build::Transaction::Bundle::Handoff::Ensure::Fn(LandRoot, Plan, Environment, Rest, Release) -> Type<Handoff>
```

Environment handoff: `LAND_REST_BUNDLE_REQUEST`, `LAND_REST_BUNDLE_MANIFEST`,
`LAND_REST_BUNDLE_DIR`, `LAND_REST_BUNDLE_VARIANT`, `LAND_REST_BUNDLE_BASE`,
`LAND_REST_BUNDLE_BUILD_ID`, `LAND_REST_BUNDLE_MODE`, `LandBundleCacheKey` and
`LandBundleManifestDigest`.

[`Sky`][Sky] 🌌 (`Element/Sky/Source/Function/RestBundle.ts`):

```text
ReadRestBundle(Env?) -> RestBundleState | null
ValidateRestBundleManifest(Value, Path) -> RestBundleManifest
RestBundleRuntime(Manifest, Path) -> RestBundleRuntimeInfo
CopyRestBundle(State, TargetDir) -> void
```

---

## 9. Implementation map 🗂️

- [**Rest**][Rest] ⛱️: `Element/Rest/Configuration/Source/Bundle/Manifest.rs`
  (`Request`, `Manifest`, `Read`/`Write`/`Verify`),
  `Element/Rest/Configuration/Source/Bundle/Workbench.rs` (entry selection,
  computed-import rewrite, Rolldown, staging publish, manifest),
  `Element/Rest/Configuration/Source/CLI/Run/Build/WorkbenchBundle.rs` (the
  `WorkbenchBundle` verb).
- [**Maintain**][Maintain] 💪🏻:
  `Element/Maintain/Configuration/Source/Build/Contract/Decision.rs` (one plan
  row), `Element/Maintain/Configuration/Source/Build/Transaction/Bundle.rs`
  (request, [`Rest`][Rest] ⛱️ invocation, manifest validation, environment
  handoff),
  `Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/Execute.rs`
  (runs [`Rest`][Rest] ⛱️ before [`Sky`][Sky] 🌌 and passes the handoff).
- [**Sky**][Sky] 🌌: `Element/Sky/Source/Function/RestBundle.ts` (manifest
  read/validate/runtime/copy), `Element/Sky/Source/Workbench/Manifest.astro`
  (manifest-mode page shell), `Element/Sky/astro.config.ts` (manifest mode
  switch, `astro:build:done` copy, modulepreload filtering).
- **Tauri/Mountain**:
  `Element/Mountain/Composition/Configuration/Source/Tauri.rs`
  (`Materialize_Static_Application_At`) copies every non-`Static`
  [`Sky`][Sky] 🌌 output entry, including `RestBundle/`, into `Target/frontend`.

---

## 10. Current limits ⚠️

- In `bundled` mode `runtime.vscodeFileRoot` is the bundle mount
  (`/RestBundle/<variant>/`), while runtime-only assets remain in the compiled
  tree at `/Static/Application/` and are not copied into the bundle. The
  explicit `nls`, `product` and `workerBase` URLs still name that tree; this
  split is intentional because those assets are not under `manifest.base`.
- The [`Rest`][Rest] ⛱️ producer bundles only the entry's Rolldown graph.
  Runtime assets (CSS, workers, wasm, NLS, product JSON, extensions) remain in
  the compiled tree at `/Static/Application/` and are not copied into the bundle
  or listed in the manifest.
- [`Maintain`][Maintain] 💪🏻 does not scan entry/chunk text for undeclared
  `/Static/Application/vs/**` imports; it checks the manifest's
  `runtime.vscodeFileRoot` and file hashes.
- [`Sky`][Sky] 🌌 verifies and copies only the files the manifest declares. It
  does not verify at runtime that the workbench makes no undeclared requests.
- Without `LAND_REST_BUNDLE_MANIFEST`, [`Sky`][Sky] 🌌 keeps the existing
  modules-mode `Pack`/`Boot` paths.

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
[Water]: https://github.com/CodeEditorLand/Water
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md

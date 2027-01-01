# VS Code API Coverage Matrix

> [!IMPORTANT] **Architecture at a glance.** Where this document and the source
> disagree, the source wins.
>
> - **17 Elements**: [`Air`][Air] 🪁, [`Cache`][Cache] 📦,
>   [`Cocoon`][Cocoon] 🦋, [`Common`][Common] 🧑🏻‍🏭, [`Echo`][Echo] 📣,
>   [`Exchange`][Exchange] 🔁, [`Grove`][Grove] 🌳, [`Maintain`][Maintain] 💪🏻,
>   [`Mist`][Mist] 🌫️, [`Mountain`][Mountain] ⛰️, [`Rest`][Rest] ⛱️,
>   [`SideCar`][SideCar] 🚃, [`Sky`][Sky] 🌌, [`Vine`][Vine] 🌿,
>   [`Water`][Water] 💧, [`Wind`][Wind] 🍃, [`Worker`][Worker] 🍩.
>   [`Rest`][Rest] ⛱️ owns the compiled VS Code tree.
> - [**Cocoon**][Cocoon] 🦋: `Node.js` host of the vanilla VS Code
>   `extensionHostProcess.js` from [`Rest`][Rest] ⛱️ (`RPCProtocol` /
>   `MainContext` / `ExtHostContext`). The default `CocoonInProcess` plan is
>   single-process; the `CocoonChild`, `WebWorker` and `Stdio` hosting variants
>   remain available. `MainContext` has 565 methods: all `Relay` (`RELAY_COUNT`
>   565, `UPSTREAM_COUNT` 0; six authored `Native` bootstrap overrides), with
>   [Mountain][Mountain] ⛰️ `-32601`/`Unimplemented` recorded as `Passthrough`
>   and resolved `undefined`. Reverse calls (`webview.*`, `progress.cancel`,
>   `configuration.changed`/`configuration.change`, `$deltaWorkSpaceFolders`,
>   `$activateByEvent`, `$deltaExtensions`, `tree.handleDrag`/`handleDrop`/
>   `releaseDragOperation`, `scm.provideOriginalResource`/`provideHistoryItems`/
>   `provideArtifactGroups`/`provideArtifacts`/`validateInput`,
>   `webview.deserialize`, `ExtHostCustomEditors$onSaveCustomDocument`/
>   `resolveCustomEditor`, `debug.focusStackFrame`, `$fileWatcher:event`,
>   `decorations.provide`, `uri.handle`, the debug configuration/adapter/session
>   routes, `test.*`, `quickInput.*`, `fs.*` and the language-feature
>   `$provide*`/`$prepare*` set) dispatch through
>   `Element/Cocoon/Source/Protocol/Reverse.ts`; `InitData` is read from
>   `LAND_INIT_DATA_FILE` when [Mountain][Mountain] ⛰️ supplies it, and the init
>   payload propagates `landConfiguration` (configuration data/keys), workspace
>   folders and extension deltas. The boot handshake has a 30 s timeout and
>   explicit transport error handling.
> - [**Grove**][Grove] 🌳: `Rust`/`WASM` extension host (`Wasmtime` sandbox)
>   providing the `extension-host` capability; not a store.
> - [**Exchange**][Exchange] 🔁: the Element-agnostic export plane; scans each
>   Element's Composite assembly as source, projects
>   `Composite::Vocabulary::Export::Export::ExportExport` records, resolves
>   `Requires`/`Provides` and publishes the `Store::Interface::Export` family;
>   the candidate record is `Composite::Structure::Proposal::Proposal::Struct`.
> - [**Wind**][Wind] 🍃: `Electron`→`Tauri` compatibility layer; owns the route
>   manifest in `Element/Wind/Source/Configuration/Route.ts` and
>   `Element/Wind/Source/Configuration/RouteCatalog.ts`, consumed by
>   [`Sky`][Sky] 🌌 via `@codeeditorland/wind`; the tracked shim lives in
>   `Element/Wind/Source/Shim/`.
> - [**Sky**][Sky] 🌌: 10 shells, one shared
>   `Element/Sky/Source/Function/CSP.ts`, `SkyBridge` with 182 `sky://` channels
>   in the generated `Element/Sky/Source/Function/Generated/SkyChannels.ts` (not
>   part of CI), duplicate-bridge pruning plus a `RegisteredChannels` guard, the
>   full `Services.d.ts` bag with `GetServices` aliases, output-registry wiring,
>   a tree drag/drop controller, `Element/Sky/Source/Workbench/Boot.ts`
>   lifecycle and bundled `RouteShell` variants.
> - [**Maintain**][Maintain] 💪🏻:
>   `Maintain Codegen Protocol`/`Surface`/`LanguageFeatureSurface` emit
>   [Mountain][Mountain] ⛰️'s
>   `Element/Mountain/Configuration/Generated/Surface/` and
>   `Element/Mountain/Configuration/Override/Surface/` tables and
>   [Vine][Vine] 🌿's `Element/Vine/Configuration/Generated/` tree;
>   `SurfaceTree::Elements()` returns an empty list (no Element consumes a
>   generated shared surface tree).
> - **[Mountain][Mountain] ⛰️ `Track` and `EffectClaims`**: 29 effect domains
>   (`MainThread` at index 28, `SCM` at 19, `Authentication` at 27). The
>   generated `Element/Mountain/Configuration/Generated/Rest/EffectClaims.rs`
>   table has 659 rows: 645 `Exact` plus 14 `Prefix`/`Suffix`/`Gate` rows.
>   `MainThread` owns 388 claims; all 565 `MainThread` methods are covered (39
>   explicit `GenericRequest` routes plus 526 `Track`-claimed).
>   `Registration::Const` has 37 snake-case registration rows; the camelCase
>   MainThread registration wires come from the generated
>   `MainThreadOwnership::Rows` table. `ILanguageFeaturesService` maps 32
>   provider variants (including `DocumentRangeSemanticTokens`, `NewSymbolNames`
>   and `StructuralDiff`);
>   `Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/`
>   has 7 provider dispatch paths and 9 modules.
> - **Overrides**: the typed `Maintain.Codegen.Surface` policy
>   (`Element/Maintain/CodegenSurface/Source/Surface/Policy.rs`) authors 195
>   override rows (108 `Discard` / 46 `Native` / 41 `Relay`), emitted into
>   `Element/Mountain/Configuration/Override/Surface/Surfaces.rs`. Override rows
>   win over generated rows. `Element/Mountain/Configuration/Source/Tile.rs` has
>   51 manual tiles.
>   `Element/Mountain/Configuration/Generated/Surface/Surfaces.rs` has 403 rows
>   (28 `Native` / 375 `Passthrough`); 195 of its 196 generated `VSCodeAPI`
>   `Passthrough` rows are covered by the override table (108 `Discard` / 46
>   `Native` / 41 `Relay`), leaving `VSCodeAPI/env/openExternal` as generated
>   `Passthrough`. The effective `VSCodeAPI` table is 224 rows: 74 `Native` (28
>   generated + 46 override) / 41 `Relay` / 108 `Discard` / 1 `Passthrough`; the
>   override partition is 46 `Native` / 41 `Relay` over 51 manual tiles.
> - [**Maintain**][Maintain] 💪🏻: owns the build/update/format CLI; each Element
>   keeps its own build/smoke scripts (`prepublishOnly.sh`, and `Run.sh` where
>   present). `Maintain Build` selects a `--Profile <name>` and a shell
>   `--Variant <name>`.
> - **Telemetry**: `OTLP`-only, dev opt-in. [`Mountain`][Mountain] ⛰️,
>   [`Cocoon`][Cocoon] 🦋 and the renderer emit spans; `.env.Land.Telemetry`
>   sets `Emit=false`, `Capture=false`, `Trace=` (empty), `Record=0`; provider
>   and [`Cocoon`][Cocoon] 🦋 fallbacks are `true`/`true`/`all`, while
>   [Common][Common] 🧑🏻‍🏭's runtime loader falls back to `false`/`false`. `Record`
>   gates [`Mountain`][Mountain] ⛰️'s dev-log file sink. Release builds compile
>   telemetry out.
> - [**Vine**][Vine] 🌿 gRPC: loopback + token + optional TLS.
>
> **Fidelity:** Maintain Codegen Protocol/Surface/LanguageFeatureSurface own the
> generation pipeline; [Water][Water] 💧 is a retired research archive excluded
> from the workspace (probes -> Tiles -> exported representations); reading VS
> Code source and porting it by hand is equally faithful.

Authoritative map of every top-level `vscode.*` API surface and its
implementation split across [`Sky`][Sky] 🌌 (workbench renderer),
[`Cocoon`][Cocoon] 🦋 (extension-host `Node.js` host), and
[`Mountain`][Mountain] ⛰️ (`Rust` backend). Drives the `dual-track` strategy:

- `Track A - Stock-Node`:
    - [`Cocoon`][Cocoon] 🦋 imports the vanilla `VS Code`
      `extensionHostProcess.js` from [`Rest`][Rest] ⛱️ in-process and speaks the
      stock `RPCProtocol` / `MainContext` / `ExtHostContext` protocol.
    - The workbench's `mainThread*.ts` runs inside [`Sky`][Sky] 🌌
      ([`Sky`][Sky] 🌌 ships the patched `vs/workbench` bundle).
    - `MainContext` calls are `Relay`ed to [`Mountain`][Mountain] ⛰️; reverse
      calls dispatch through `Element/Cocoon/Source/Protocol/Reverse.ts`.
    - Yields **maximum compatibility** for any API the stock implementation
      handles in-process.
- `Track B - Rust-native`:
    - [`Mountain`][Mountain] ⛰️ owns the backend.
    - [`Cocoon`][Cocoon] 🦋 relays operations to [`Mountain`][Mountain] ⛰️ over
      the generic [`Vine`][Vine] 🌿 gRPC envelope, which does the work natively:
      filesystem, process, terminal, search, `git`.
    - Faster and safer than bouncing through `Node.js` for I/O-heavy APIs.

The two tracks are **not mutually exclusive**:

- Most APIs live on `Track A` by default (stock compat guaranteed).
- Individual operations are promoted to `Track B` when a measured benefit
  exists.
- Routing is the generated `MainContext` table plus `Relay.ts` shape-aware
  normalization and [`Mountain`][Mountain] ⛰️'s `Track`/`GenericRequest`
  dispatch.

---

## Table of Contents 📑

1. [Dual-track routing](#dual-track-routing)
2. [Legend](#legend)
3. [Coverage summary](#coverage-summary)
4. [Top-level namespaces](#1-top-level-namespaces)
5. [Domain-grouped preferred-primary matrix](#2-domain-grouped-preferred-primary-matrix)
6. [Extension-host protocol](#3-extension-host-protocol)
7. [Native acceleration](#4-native-acceleration)
8. [Verification](#5-verification)
9. [Gap register](#6-gap-register)
10. [Related Documentation](#related-documentation)

---

## Dual-track routing 🗺️

```mermaid
sequenceDiagram
    participant Ext as Extension
    participant EH as Cocoon (vanilla ext host)
    participant Ct as MainContext / Relay
    participant Mt as Mountain
    participant Sk as Sky
    participant Wb as Workbench services

    Ext->>EH: vscode API call
    alt Track A - Stock-Node
        EH->>Ct: MainContext proxy call
        Ct->>Mt: generic gRPC envelope (Relay)
        Mt->>Sk: sky:// channel or Tauri event
        Sk->>Wb: mainThread handler
        Wb-->>Sk: result
        Sk-->>Mt: reverse call or response
        Mt-->>Ct: response
        Ct-->>EH: RPC result
    else Track B - Rust-native
        EH->>Mt: generic gRPC envelope
        Mt->>Mt: native filesystem / process / terminal / search / git
        Mt-->>EH: gRPC response
    else Track S - Sky-direct
        Sk->>Wb: __CEL_SERVICES__ accessor
        Wb-->>Sk: result
    end
    EH-->>Ext: resolved result
```

---

## Legend 📋

| Track | Meaning                                                                                           |
| ----- | ------------------------------------------------------------------------------------------------- |
| `A`   | `Stock-Node` - vanilla `extHost` in [`Cocoon`][Cocoon] 🦋                                         |
| `B`   | `Rust-native` - [`Mountain`][Mountain] ⛰️ owns backend, generic `gRPC` from [`Cocoon`][Cocoon] 🦋 |
| `S`   | `Sky-direct` - call via `__CEL_SERVICES__.*` workbench accessor                                   |

Combined values (`A+B`, `A+S`) mean both tracks participate in the operation.

Status symbols:

| Status                     | Meaning                                                         |
| -------------------------- | --------------------------------------------------------------- |
| Working                    | Working end-to-end (activation + feature render path confirmed) |
| Working (limits)           | Working with the documented limits                              |
| Working (always undefined) | Working; the API value is always `undefined` by design          |
| Partial                    | Partial - `RPC` wired but UI render gap, or missing sub-method  |
| Stubbed                    | Stubbed / dropped-on-floor - registration accepted, no effect   |
| Not attempted              | Not yet attempted                                               |

---

## Coverage summary 📊

Counts derived from the per-operation tables in section 1 (105 operations):

| Status                     | Operations |
| -------------------------- | ---------- |
| Working                    | 55         |
| Working (limits)           | 6          |
| Working (always undefined) | 1          |
| Partial                    | 43         |

| Namespace group                                                     | Operations | Working | Working (limits) | Partial |
| ------------------------------------------------------------------- | ---------- | ------- | ---------------- | ------- |
| `vscode.commands`                                                   | 4          | 4       | 0                | 0       |
| `vscode.window` - Editors                                           | 4          | 4       | 0                | 0       |
| `vscode.window` - Surfaces (TreeView, StatusBar, Webview, Terminal) | 23         | 19      | 2                | 2       |
| `vscode.workspace`                                                  | 18         | 12      | 0                | 6       |
| `vscode.languages`                                                  | 18         | 4       | 0                | 14      |
| `vscode.debug`                                                      | 7          | 1       | 1                | 5       |
| `vscode.tasks`                                                      | 4          | 1       | 0                | 3       |
| `vscode.scm`                                                        | 3          | 2       | 0                | 1       |
| `vscode.env`                                                        | 7          | 3       | 4                | 0       |
| `vscode.extensions`                                                 | 3          | 3       | 0                | 0       |
| `vscode.authentication`                                             | 3          | 0       | 0                | 3       |
| `vscode.notebooks`                                                  | 3          | 0       | 0                | 3       |
| `vscode.tests`                                                      | 2          | 0       | 0                | 2       |
| `vscode.chat` / `vscode.lm`                                         | 3          | 0       | 0                | 3       |
| `vscode.l10n`                                                       | 2          | 2       | 0                | 0       |
| `vscode.comments`                                                   | 1          | 0       | 0                | 1       |

> `vscode.env` includes one `Working (always undefined)` row
> (`remoteName`/`remoteAuthority`), counted under `Working (limits)` in the
> namespace table. The per-operation status in section 1 and the gap register in
> section 6 are authoritative.

---

## 1. Top-level namespaces 🗺️

### `vscode.commands` 💻

| Operation                   | Primary | Status  | Stock file           | [`Mountain`][Mountain] ⛰️ | [`Sky`][Sky] 🌌                                    |
| --------------------------- | ------- | ------- | -------------------- | ------------------------- | -------------------------------------------------- |
| `registerCommand`           | `A+S`   | Working | `extHostCommands.ts` | `commands` channel        | `__CEL_SERVICES__.CommandRegistry.registerCommand` |
| `registerTextEditorCommand` | `A`     | Working | `extHostCommands.ts` | -                         | -                                                  |
| `executeCommand`            | `A+S`   | Working | `extHostCommands.ts` | `commands:execute`        | `__CEL_SERVICES__.Commands.executeCommand`         |
| `getCommands`               | `A`     | Working | `extHostCommands.ts` | -                         | -                                                  |

### `vscode.window` - Editors 🧩

| Operation                     | Primary | Status  | Stock file                                        | [`Mountain`][Mountain] ⛰️                                                                                                                                      | [`Sky`][Sky] 🌌                                                                                                                                                                          |
| ----------------------------- | ------- | ------- | ------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `activeTextEditor`            | `A`     | Working | `extHostTextEditor.ts`                            | -                                                                                                                                                              | `IEditorService.activeTextEditorControl`                                                                                                                                                 |
| `visibleTextEditors`          | `A`     | Working | `extHostTextEditors.ts`                           | -                                                                                                                                                              | -                                                                                                                                                                                        |
| `showTextDocument`            | `A`     | Working | `extHostTextEditors.ts` -> `$tryShowTextDocument` | `showTextDocument` round-trip (`sky://window/showTextDocument`, options normalized; reply mapped to the `EditorFlow` editor id by [Cocoon][Cocoon] 🦋 `Relay`) | `_workbench.open` (fallback `vscode.open` with the view column as arg 2) with `viewColumn`/`preserveFocus`/`selection`/`pinned`; resolves `{ editorId, uri, viewColumn, preserveFocus }` |
| `onDidChangeActiveTextEditor` | `A`     | Working | event from `mainThread`                           | -                                                                                                                                                              | -                                                                                                                                                                                        |

### `vscode.window` - Surfaces (TreeView, StatusBar, Webview, Terminal) 🧩

| Operation                                                            | Primary      | Status           | Stock file                    | [`Mountain`][Mountain] ⛰️                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | [`Sky`][Sky] 🌌                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| -------------------------------------------------------------------- | ------------ | ---------------- | ----------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `createStatusBarItem`                                                | `S` (native) | Working          | `extHostStatusBar.ts`         | `sky://statusbar/{update,dispose,set-entry}`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | `__CEL_SERVICES__.Statusbar.addEntry`                                                                                                                                                                                                                                                                                                                                                                                                               |
| `setStatusBarMessage`                                                | `S`          | Working          | `extHostStatusBar.ts`         | `sky://statusbar/set-message`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | `CustomEvent` fan-out                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `createTreeView`                                                     | `A+S`        | Working          | `extHostTreeViews.ts`         | `tree.register` + `tree:getChildren` + `sky://tree-view/{create,dispose,refresh}`                                                                                                                                                                                                                                                                                                                                                                                                                                             | `__CEL_SERVICES__.TreeViewByViewID(id).dataProvider` attach from `cel:tree-view:create`                                                                                                                                                                                                                                                                                                                                                             |
| `registerTreeDataProvider`                                           | `A+S`        | Working          | `extHostTreeViews.ts`         | `$provideTreeChildren` `gRPC` -> [`Cocoon`][Cocoon] 🦋                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | `dataProvider` attached to native `ITreeView`                                                                                                                                                                                                                                                                                                                                                                                                       |
| `createWebviewPanel`                                                 | `A`          | Working          | `extHostWebviewPanels.ts`     | `$webview:create` -> `createWebviewPanel` (`Track/Webview`); `webview.setHtml` / `setOptions` / `postMessage`; `webview:findInFrame` (`Webview.rs`)                                                                                                                                                                                                                                                                                                                                                                           | `InstallWebView` opens a workbench webview via `WebviewPanels.openWebview` (placeholder fallback); reverse `webview.message` / `webview.dispose` / `webview.viewState`                                                                                                                                                                                                                                                                              |
| `registerWebviewViewProvider`                                        | `A`          | Working          | `extHostWebviewView.ts`       | `webview.registerView` / `unregisterView` / `updateView`; `$resolveWebviewView` reverse request (`cocoon:request`)                                                                                                                                                                                                                                                                                                                                                                                                            | `InstallWebView` registers a `WebviewViews.register` resolver; `webview.resolveView`, `webview.viewState`, `webview.setHtml`                                                                                                                                                                                                                                                                                                                        |
| `registerCustomEditorProvider`                                       | `A`          | Partial          | `extHostCustomEditors.ts`     | `registerCustomEditorProvider` / `$resolveCustomEditor` (`Track/Webview`, `Element/Mountain/Configuration/Source/Environment/Workspace/CustomEditorProvider.rs`); `$onSaveCustomDocument` save notification                                                                                                                                                                                                                                                                                                                   | `InstallWebView` registers capabilities via `CustomEditor.registerCustomEditorCapabilities` and `EditorResolver.registerEditor`; content rendering still depends on the ext-host resolve path                                                                                                                                                                                                                                                       |
| `createTerminal`                                                     | `B`          | Working          | -                             | `terminal:create` / `PTY` via `portable-pty`; `$acceptTerminalOpened` `gRPC`; `$acceptDefaultProfile` is sent at [Cocoon][Cocoon] 🦋 connect (`SendDefaultProfileAtInit`, state machine `ShellResolved` -> `ProfileSelected` -> `ChangedNotified` exposed by `DefaultProfilePhase`) and answers the built-in `land.default` profile locally with the resolved default shell                                                                                                                                                   | workbench terminal panel                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `onDidOpen/CloseTerminal`                                            | `B`          | Working          | -                             | `$acceptTerminalOpened` / `$acceptTerminalClosed` `gRPC` -> `window.didOpenTerminal` / `window.didCloseTerminal` Emitter                                                                                                                                                                                                                                                                                                                                                                                                      | -                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| `onDidStartTerminalShellExecution`                                   | `B`          | Working          | -                             | `localPty:shellExecutionStart` (OSC 633 C) -> `$acceptTerminalShellExecutionStart` `gRPC`                                                                                                                                                                                                                                                                                                                                                                                                                                     | workbench terminal                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `onDidEndTerminalShellExecution`                                     | `B`          | Working          | -                             | `localPty:shellExecutionEnd` (OSC 633 D) -> `$acceptTerminalShellExecutionEnd` `gRPC`                                                                                                                                                                                                                                                                                                                                                                                                                                         | -                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| `onDidExecuteTerminalCommand`                                        | `B`          | Working          | -                             | `localPty:shellExecutionEnd` also fans to `$acceptExecutedTerminalCommand` `gRPC`                                                                                                                                                                                                                                                                                                                                                                                                                                             | -                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| `createOutputChannel`                                                | `S`          | Working          | `extHostOutput.ts`            | `sky://output/{create,append,clear,replace,show,hide,reveal,dispose}`                                                                                                                                                                                                                                                                                                                                                                                                                                                         | `InstallEditorAndOutput` applies create/append/clear/replace/show/hide/dispose to the output registry and workbench output panel; `InstallFanOut` applies `output/reveal`                                                                                                                                                                                                                                                                           |
| `showInformationMessage` / `showWarningMessage` / `showErrorMessage` | `A`          | Working          | `extHostMessageService.ts`    | `sky://ui/show-message-request` + `ResolveUIRequest`                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | `DOM` toast fallback                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `showQuickPick` / `createQuickPick`                                  | `A`          | Working          | `extHostQuickOpen.ts`         | `UserInterface.ShowQuickPick` / `showQuickPick` -> `sky://quickpick/show` + `ResolveUIRequest`; `quickInput:showQuickPick`                                                                                                                                                                                                                                                                                                                                                                                                    | `InstallUIRequests` answers via `__CEL_SERVICES__.QuickInput.createQuickPick` (DOM fallback); [Wind][Wind] 🍃 shim answers `quickInput:*`                                                                                                                                                                                                                                                                                                           |
| `showInputBox`                                                       | `A`          | Working          | `extHostQuickOpen.ts`         | `UserInterface.ShowInputBox` / `showInputBox` -> `sky://input-box/show` + `ResolveUIRequest`; `quickInput:showInputBox`                                                                                                                                                                                                                                                                                                                                                                                                       | `InstallUIRequests` answers via `__CEL_SERVICES__.QuickInput.createInputBox` (`window.prompt` fallback)                                                                                                                                                                                                                                                                                                                                             |
| `showOpenDialog` / `showSaveDialog`                                  | `B`          | Working          | `extHostDialogs.ts`           | `nativeHost:showOpenDialog` / `showSaveDialog` (`Tauri`); `WindowUI` emits `sky://dialog/open`/`save` with `{ nonce, args }`, and `UserInterfaceProvider` sends the dialog DTO (`title`, `defaultPath`, `filterList`, `canSelect*`, `openLabel`/`saveLabel`) to [Sky][Sky] 🌌 before the native fallback; generic-request `WindowDialogs::ShowOpenDialog`/`ShowSaveDialog` reply `UriComponents[]`/`UriComponents` or `null`                                                                                                  | `InstallSimpleRelays` maps `title`/`defaultUri`/`defaultPath`/`filters`/`filterList`/`properties`/`canSelect*`/labels onto `IFileDialogService` and falls back to `dialog:showOpenDialog`/`dialog:showSaveDialog`; limits: native dialog handlers ignore `buttonLabel`                                                                                                                                                                              |
| `showWorkspaceFolderPick`                                            | `A`          | Working          | `extHostDialogs.ts`           | native `_workbench.pickWorkspaceFolder` in `Command/Bootstrap.rs` (reads workspace folders, `sky://quickpick/show`, returns `{ uri, name, index }`)                                                                                                                                                                                                                                                                                                                                                                           | workbench quick-pick through `ResolveUIRequest`                                                                                                                                                                                                                                                                                                                                                                                                     |
| `withProgress`                                                       | `A+S`        | Working          | `extHostProgress.ts`          | `startProgress` / `progressReport` / `progressEnd` and `withProgress` -> `sky://progress/*`; reverse `progress.cancel` -> `ExtHostProgress.$acceptProgressCanceled`                                                                                                                                                                                                                                                                                                                                                           | `__CEL_SERVICES__.Progress` / `Element/Sky/Source/Function/Sky/Bridge/Progress.ts` (cancellable)                                                                                                                                                                                                                                                                                                                                                    |
| `registerFileDecorationProvider`                                     | `A`          | Working          | `extHostDecorations.ts`       | `registerDecorationProvider` acknowledged (`Providers::Acknowledge`); `$onDidChange` acknowledged (`DecorationsChanged`); `decorations:*` UI handlers exist; `$provideFileDecoration` / `decorations.provide` reverse paths into `ExtHostDecorations` are mapped in `Element/Cocoon/Source/Protocol/Reverse.ts`; [Mountain][Mountain] ⛰️ forwards `MainThreadDecorationsShape.$onDidChange` as `sky://decorations/changed` (`Providers::DecorationsChanged`)                                                                  | `IDecorationsService` is exposed by `CELExposeAccessor` and `InstallTasksAndDecorations` registers a provider that refreshes on `sky://decorations/changed` (a `null` resource list refreshes every decoration)                                                                                                                                                                                                                                     |
| `registerUriHandler`                                                 | `A`          | Working (limits) | `extHostUrls.ts`              | `registerUriHandler` / `unregisterUriHandler` acknowledged (`Providers::Acknowledge`); `$createAppUri` relayed; `uri.handle` maps `$handleUri` into `ExtHostUrls` in `Element/Cocoon/Source/Protocol/Reverse.ts`                                                                                                                                                                                                                                                                                                              | Limits: `uri.handle` needs a payload handle or a Relay-captured registration, else `MissingHandle`                                                                                                                                                                                                                                                                                                                                                  |
| `onDidChangeWindowState`                                             | `A`          | Working (limits) | `extHostWindow.ts`            | `$getInitialState` reads [Mountain][Mountain] ⛰️'s `WindowStateDTO` (`IsFocused`/`IsActive`) through `Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/WindowUI.rs` `getInitialState`; `Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Close.rs` records Tauri `WindowEvent::Focused` in `WorkspaceState::SetWindowFocused` and sends `ExtHostWindow$onDidChangeWindowFocus` / `ExtHostWindow$onDidChangeWindowActive` alongside `ExtHostWindow$onDidChangeActiveNativeWindowHandle` | Limits: only the main window's `Focused` event is tracked, so `active` mirrors `focused` (no occlusion/minimize or auxiliary-window events); notifications are sent only when a flag changes and are dropped while [Cocoon][Cocoon] 🦋 is disconnected (the ext host reads the current state through `$getInitialState` on connect)                                                                                                                 |
| `showNotebookDocument`                                               | `A`          | Partial          | `extHostNotebookDocuments.ts` | `tryShowNotebookDocument` emits `sky://editor/openDocument`; `tryCreateNotebook` / `tryOpenNotebook` / `trySaveNotebook` handled (`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread.rs`)                                                                                                                                                                                                                                                                                                  | notebook document/editor state lives in `MainThreadNotebooks` (hydration, open/close, cell status bar); `MainThreadNotebooks` stores kernel DTOs and affinity, emits `sky://notebook/kernel-registered`, `sky://notebook/kernel-updated`, `sky://notebook/kernel-removed` and `sky://notebook/kernel-affinity`, and [Sky][Sky] 🌌 registers kernels with `INotebookKernelService` and forwards `ExtHostNotebookKernels$executeCells`/`$cancelCells` |

### `vscode.workspace` 🧩

| Operation                                                                                                 | Primary | Status  | Stock file                           | [`Mountain`][Mountain] ⛰️                                                                                                                                                                                                                                                                | [`Sky`][Sky] 🌌                              |
| --------------------------------------------------------------------------------------------------------- | ------- | ------- | ------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------- |
| `workspaceFolders`                                                                                        | `A`     | Working | `extHostWorkspace.ts`                | seeded via `InitializationData.FoldersWire`                                                                                                                                                                                                                                              | -                                            |
| `onDidChangeWorkspaceFolders`                                                                             | `A`     | Working | `extHostWorkspace.ts`                | `sky://workspace/foldersChanged`                                                                                                                                                                                                                                                         | -                                            |
| `getWorkspaceFolder`                                                                                      | `A+B`   | Working | `extHostWorkspace.ts`                | -                                                                                                                                                                                                                                                                                        | -                                            |
| `textDocuments`                                                                                           | `A`     | Working | `extHostDocuments.ts`                | `sky://lifecycle/synchronizeDocuments`                                                                                                                                                                                                                                                   | -                                            |
| `openTextDocument`                                                                                        | `A+B`   | Working | `extHostDocuments.ts`                | `file:read` `gRPC`                                                                                                                                                                                                                                                                       | -                                            |
| `onDidOpen/Close/SaveTextDocument`                                                                        | `A`     | Working | `extHostDocuments.ts`                | -                                                                                                                                                                                                                                                                                        | -                                            |
| `onWillSaveTextDocument`                                                                                  | `A`     | Partial | `extHostDocumentSaveParticipant.ts`  | `$participateInSave` `gRPC`                                                                                                                                                                                                                                                              | -                                            |
| `applyEdit`                                                                                               | `A+S`   | Partial | `extHostBulkEdits.ts`                | `sky://workspace/applyEdit` + `ResolveUIRequest`                                                                                                                                                                                                                                         | `workbench.action.applyThemeFromFile` (stub) |
[Water]: https://github.com/CodeEditorLand/Water

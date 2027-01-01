# VS Code API Coverage Matrix

This document maps the top-level `vscode.*` API surfaces Land implements and the
ownership split between [`Sky`][Sky] 🌌 (workbench renderer),
[`Cocoon`][Cocoon] 🦋 (extension-host `Node.js` host), and
[`Mountain`][Mountain] ⛰️ (`Rust` backend). Section 1 lists each operation with
its primary track, status and stock file. Sections 2-4 describe the routing
strategy, the extension-host protocol and the native acceleration domains.
Sections 5-6 cover verification and the gap register, and the Reference Links
block defines every label used above.

The body from `## Table of Contents` through the link definitions is rendered
from typed rows by `Maintain Tools CoverageMatrix --Fix`
(`Element/Maintain/ToolsCore/Source/CoverageMatrix.rs`); the preamble above it
is authored by hand. Regenerate the body after changing Rest facts or Maintain
derived rows instead of editing it by hand.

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
>   [`Mountain`][Mountain] ⛰️ `-32601`/`Unimplemented` recorded as `Passthrough`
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
>   `LAND_INIT_DATA_FILE` when [`Mountain`][Mountain] ⛰️ supplies it, and the
>   init payload propagates `landConfiguration` (configuration data/keys),
>   workspace folders and extension deltas. The boot handshake has a 30 s
>   timeout and explicit transport error handling.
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
>   `Element/Sky/Source/Function/CSP.ts`, `SkyBridge` with 185 `sky://` channels
>   in the generated `Element/Sky/Source/Function/Generated/SkyChannels.ts`
>   (emitted by `Maintain Codegen Sync`), duplicate-bridge pruning plus a
>   `RegisteredChannels` guard, the full `Services.d.ts` bag with `GetServices`
>   aliases, output-registry wiring, a tree drag/drop controller,
>   `Element/Sky/Source/Workbench/Boot.ts` lifecycle and bundled `RouteShell`
>   variants.
> - [**Maintain**][Maintain] 💪🏻: `Maintain Codegen Protocol` emits
>   [`Mountain`][Mountain] ⛰️'s
>   `Element/Mountain/Configuration/Generated/Surface/RPC.rs` plus
>   [`Vine`][Vine] 🌿's `Element/Vine/Configuration/Generated/` (`RPC.rs`,
>   `Module.rs`, `Protocol.proto`) and the typed `Derived::Protocol` rows.
>   `Maintain Codegen LanguageFeatureSurface` emits
>   `Element/Mountain/Configuration/Generated/Surface/ILanguageFeaturesService.rs`.
>   The former `Maintain.Codegen.Surface` tables are retired: `DeriveTransport`
>   projects the `Store::Derived::Kind::Surface` rows (`Generated/<Surface>` and
>   `Override/<Surface>`) from the Rest facts and the typed policy in
>   `Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceRows.rs`
>   and `ExtensionAPI/Policy.rs`.
> - **[`Mountain`][Mountain] ⛰️ `Track` and `EffectClaims`**: effect claims are
>   projected from the canonical `SurfaceDescriptor` rows of kind `Effect`
>   (`Element/Mountain/Configuration/Source/Library/Tables/EffectClaims.rs`
>   re-exports `Surface::Projection::EffectClaims`); the superseded generated
>   `Generated/Rest/EffectClaims.rs` and `Generated/Rest/MainThreadOwnership.rs`
>   tables are deleted. MainThread ownership is a `SurfaceDescriptor` row kind
>   `MainThreadProtocol`: the generated
>   `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts`
>   `MainThreadMethodRows` has 565 methods, all with owner `StockRenderer`
>   (`AwaitRenderer` / `RequiresReplyRouting` 262). `ILanguageFeaturesService`
>   maps 32 provider variants (including `DocumentRangeSemanticTokens`,
>   `NewSymbolNames` and `StructuralDiff`);
>   `Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/`
>   holds 12 modules.
> - **Overrides**: the typed `ExtensionAPI::Policy::Rows`
>   (`Element/Maintain/DeriveTransport/Source/Transport/Project/ExtensionAPI/Policy.rs`)
>   authors 171 classification rows for the `VSCodeAPI/<namespace>/<member>`
>   surfaces that have no manual tile: 170 `Discard` (the stock extension host
>   owns the member) and 1 `Passthrough` (`VSCodeAPI/env/openExternal`, reason
>   `HostBoundary:OpenExternal`). `Native` and `Relay` rows are never authored
>   there: they are derived from the manual tile contracts, so 50 manual
>   `VSCodeAPI` tiles yield 47 `Resolve` (`Native`) and 3 `Relay`
>   (`workspace/applyEdit`, `workspace/openTextDocument`, `workspace/saveAll`).
>   The `Tile::Registry::Tiles::Const` list
>   (`Element/Mountain/Configuration/Source/Tile/Registry/Tiles.rs`) has 51
>   entries (the 50 `VSCodeAPI` tiles plus
>   `ExtHostRPC/MainThreadCommandsShape/executeCommand`). Override rows win over
>   generated rows.
> - [**Maintain**][Maintain] 💪🏻: owns the build/update/format CLI; each Element
>   keeps its own build/smoke scripts (`prepublishOnly.sh`, and `Run.sh` where
>   present). `Maintain Build` selects a `--Profile <name>` and a shell
>   `--Variant <name>`.
> - **Telemetry**: `OTLP`-only, dev opt-in. [`Mountain`][Mountain] ⛰️,
>   [`Cocoon`][Cocoon] 🦋 and the renderer emit spans; `.env.Land.Telemetry`
>   sets `Emit=false`, `Capture=false`, `Trace=` (empty), `Record=0`; provider
>   and [`Cocoon`][Cocoon] 🦋 fallbacks are `true`/`true`/`all`, while
>   [`Common`][Common] 🧑🏻‍🏭's runtime loader falls back to `false`/`false`.
>   `Record` gates [`Mountain`][Mountain] ⛰️'s dev-log file sink. Release builds
>   compile telemetry out.
> - [**Vine**][Vine] 🌿 gRPC: loopback + token + optional TLS.
>
> **Fidelity:** `Maintain Codegen Protocol`, the `DeriveTransport` surface
> projection and `Codegen LanguageFeatureSurface` own the generation pipeline;
> [Water][Water] 💧 is a retired research archive excluded from the workspace
> (probes -> Tiles -> exported representations); reading VS Code source and
> porting it by hand is equally faithful.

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

| Operation                     | Primary | Status  | Stock file                                        | [`Mountain`][Mountain] ⛰️                                                                                                                                        | [`Sky`][Sky] 🌌                                                                                                                                                                          |
| ----------------------------- | ------- | ------- | ------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `activeTextEditor`            | `A`     | Working | `extHostTextEditor.ts`                            | -                                                                                                                                                                | `IEditorService.activeTextEditorControl`                                                                                                                                                 |
| `visibleTextEditors`          | `A`     | Working | `extHostTextEditors.ts`                           | -                                                                                                                                                                | -                                                                                                                                                                                        |
| `showTextDocument`            | `A`     | Working | `extHostTextEditors.ts` -> `$tryShowTextDocument` | `showTextDocument` round-trip (`sky://window/showTextDocument`, options normalized; reply mapped to the `EditorFlow` editor id by [`Cocoon`][Cocoon] 🦋 `Relay`) | `_workbench.open` (fallback `vscode.open` with the view column as arg 2) with `viewColumn`/`preserveFocus`/`selection`/`pinned`; resolves `{ editorId, uri, viewColumn, preserveFocus }` |
| `onDidChangeActiveTextEditor` | `A`     | Working | event from `mainThread`                           | -                                                                                                                                                                | -                                                                                                                                                                                        |

### `vscode.window` - Surfaces (TreeView, StatusBar, Webview, Terminal) 🧩

| Operation                                                            | Primary      | Status           | Stock file                    | [`Mountain`][Mountain] ⛰️                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | [`Sky`][Sky] 🌌                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| -------------------------------------------------------------------- | ------------ | ---------------- | ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `createStatusBarItem`                                                | `S` (native) | Working          | `extHostStatusBar.ts`         | `sky://statusbar/{update,dispose,set-entry}`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | `__CEL_SERVICES__.Statusbar.addEntry`                                                                                                                                                                                                                                                                                                                                                                                                                 |
| `setStatusBarMessage`                                                | `S`          | Working          | `extHostStatusBar.ts`         | `sky://statusbar/set-message`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   | `CustomEvent` fan-out                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| `createTreeView`                                                     | `A+S`        | Working          | `extHostTreeViews.ts`         | `tree.register` + `tree:getChildren` + `sky://tree-view/{create,dispose,refresh}`                                                                                                                                                                                                                                                                                                                                                                                                                                               | `__CEL_SERVICES__.TreeViewByViewID(id).dataProvider` attach from `cel:tree-view:create`                                                                                                                                                                                                                                                                                                                                                               |
| `registerTreeDataProvider`                                           | `A+S`        | Working          | `extHostTreeViews.ts`         | `$provideTreeChildren` `gRPC` -> [`Cocoon`][Cocoon] 🦋                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | `dataProvider` attached to native `ITreeView`                                                                                                                                                                                                                                                                                                                                                                                                         |
| `createWebviewPanel`                                                 | `A`          | Working          | `extHostWebviewPanels.ts`     | `$webview:create` -> `createWebviewPanel` (`Track/Webview`); `webview.setHtml` / `setOptions` / `postMessage`; `webview:findInFrame` (`Webview.rs`)                                                                                                                                                                                                                                                                                                                                                                             | `InstallWebView` opens a workbench webview via `WebviewPanels.openWebview` (placeholder fallback); reverse `webview.message` / `webview.dispose` / `webview.viewState`                                                                                                                                                                                                                                                                                |
| `registerWebviewViewProvider`                                        | `A`          | Working          | `extHostWebviewView.ts`       | `webview.registerView` / `unregisterView` / `updateView`; `$resolveWebviewView` reverse request (`cocoon:request`)                                                                                                                                                                                                                                                                                                                                                                                                              | `InstallWebView` registers a `WebviewViews.register` resolver; `webview.resolveView`, `webview.viewState`, `webview.setHtml`                                                                                                                                                                                                                                                                                                                          |
| `registerCustomEditorProvider`                                       | `A`          | Partial          | `extHostCustomEditors.ts`     | `registerCustomEditorProvider` / `$resolveCustomEditor` (`Track/Webview`, `Element/Mountain/Configuration/Source/Environment/Workspace/CustomEditorProvider.rs`); `$onSaveCustomDocument` save notification                                                                                                                                                                                                                                                                                                                     | `InstallWebView` registers capabilities via `CustomEditor.registerCustomEditorCapabilities` and `EditorResolver.registerEditor`; content rendering still depends on the ext-host resolve path                                                                                                                                                                                                                                                         |
| `createTerminal`                                                     | `B`          | Working          | -                             | `terminal:create` / `PTY` via `portable-pty`; `$acceptTerminalOpened` `gRPC`; `$acceptDefaultProfile` is sent at [`Cocoon`][Cocoon] 🦋 connect (`SendDefaultProfileAtInit`, state machine `ShellResolved` -> `ProfileSelected` -> `ChangedNotified` exposed by `DefaultProfilePhase`) and answers the built-in `land.default` profile locally with the resolved default shell                                                                                                                                                   | workbench terminal panel                                                                                                                                                                                                                                                                                                                                                                                                                              |
| `onDidOpen/CloseTerminal`                                            | `B`          | Working          | -                             | `$acceptTerminalOpened` / `$acceptTerminalClosed` `gRPC` -> `window.didOpenTerminal` / `window.didCloseTerminal` Emitter                                                                                                                                                                                                                                                                                                                                                                                                        | -                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `onDidStartTerminalShellExecution`                                   | `B`          | Working          | -                             | `localPty:shellExecutionStart` (OSC 633 C) -> `$acceptTerminalShellExecutionStart` `gRPC`                                                                                                                                                                                                                                                                                                                                                                                                                                       | workbench terminal                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `onDidEndTerminalShellExecution`                                     | `B`          | Working          | -                             | `localPty:shellExecutionEnd` (OSC 633 D) -> `$acceptTerminalShellExecutionEnd` `gRPC`                                                                                                                                                                                                                                                                                                                                                                                                                                           | -                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `onDidExecuteTerminalCommand`                                        | `B`          | Working          | -                             | `localPty:shellExecutionEnd` also fans to `$acceptExecutedTerminalCommand` `gRPC`                                                                                                                                                                                                                                                                                                                                                                                                                                               | -                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `createOutputChannel`                                                | `S`          | Working          | `extHostOutput.ts`            | `sky://output/{create,append,clear,replace,show,hide,reveal,dispose}`                                                                                                                                                                                                                                                                                                                                                                                                                                                           | `InstallEditorAndOutput` applies create/append/clear/replace/show/hide/dispose to the output registry and workbench output panel; `InstallFanOut` applies `output/reveal`                                                                                                                                                                                                                                                                             |
| `showInformationMessage` / `showWarningMessage` / `showErrorMessage` | `A`          | Working          | `extHostMessageService.ts`    | `sky://ui/show-message-request` + `ResolveUIRequest`                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | `DOM` toast fallback                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| `showQuickPick` / `createQuickPick`                                  | `A`          | Working          | `extHostQuickOpen.ts`         | `UserInterface.ShowQuickPick` / `showQuickPick` -> `sky://quickpick/show` + `ResolveUIRequest`; `quickInput:showQuickPick`                                                                                                                                                                                                                                                                                                                                                                                                      | `InstallUIRequests` answers via `__CEL_SERVICES__.QuickInput.createQuickPick` (DOM fallback); [`Wind`][Wind] 🍃 shim answers `quickInput:*`                                                                                                                                                                                                                                                                                                           |
| `showInputBox`                                                       | `A`          | Working          | `extHostQuickOpen.ts`         | `UserInterface.ShowInputBox` / `showInputBox` -> `sky://input-box/show` + `ResolveUIRequest`; `quickInput:showInputBox`                                                                                                                                                                                                                                                                                                                                                                                                         | `InstallUIRequests` answers via `__CEL_SERVICES__.QuickInput.createInputBox` (`window.prompt` fallback)                                                                                                                                                                                                                                                                                                                                               |
| `showOpenDialog` / `showSaveDialog`                                  | `B`          | Working          | `extHostDialogs.ts`           | `nativeHost:showOpenDialog` / `showSaveDialog` (`Tauri`); `WindowUI` emits `sky://dialog/open`/`save` with `{ nonce, args }`, and `UserInterfaceProvider` sends the dialog DTO (`title`, `defaultPath`, `filterList`, `canSelect*`, `openLabel`/`saveLabel`) to [`Sky`][Sky] 🌌 before the native fallback; generic-request `WindowDialogs::ShowOpenDialog`/`ShowSaveDialog` reply `UriComponents[]`/`UriComponents` or `null`                                                                                                  | `InstallSimpleRelays` maps `title`/`defaultUri`/`defaultPath`/`filters`/`filterList`/`properties`/`canSelect*`/labels onto `IFileDialogService` and falls back to `dialog:showOpenDialog`/`dialog:showSaveDialog`; limits: native dialog handlers ignore `buttonLabel`                                                                                                                                                                                |
| `showWorkspaceFolderPick`                                            | `A`          | Working          | `extHostDialogs.ts`           | native `_workbench.pickWorkspaceFolder` in `Command/Bootstrap.rs` (reads workspace folders, `sky://quickpick/show`, returns `{ uri, name, index }`)                                                                                                                                                                                                                                                                                                                                                                             | workbench quick-pick through `ResolveUIRequest`                                                                                                                                                                                                                                                                                                                                                                                                       |
| `withProgress`                                                       | `A+S`        | Working          | `extHostProgress.ts`          | `startProgress` / `progressReport` / `progressEnd` and `withProgress` -> `sky://progress/*`; reverse `progress.cancel` -> `ExtHostProgress.$acceptProgressCanceled`                                                                                                                                                                                                                                                                                                                                                             | `__CEL_SERVICES__.Progress` / `Element/Sky/Source/Function/Sky/Bridge/Progress.ts` (cancellable)                                                                                                                                                                                                                                                                                                                                                      |
| `registerFileDecorationProvider`                                     | `A`          | Working          | `extHostDecorations.ts`       | `registerDecorationProvider` acknowledged (`Providers::Acknowledge`); `$onDidChange` acknowledged (`DecorationsChanged`); `decorations:*` UI handlers exist; `$provideFileDecoration` / `decorations.provide` reverse paths into `ExtHostDecorations` are mapped in `Element/Cocoon/Source/Protocol/Reverse.ts`; [`Mountain`][Mountain] ⛰️ forwards `MainThreadDecorationsShape.$onDidChange` as `sky://decorations/changed` (`Providers::DecorationsChanged`)                                                                  | `IDecorationsService` is exposed by `CELExposeAccessor` and `InstallTasksAndDecorations` registers a provider that refreshes on `sky://decorations/changed` (a `null` resource list refreshes every decoration)                                                                                                                                                                                                                                       |
| `registerUriHandler`                                                 | `A`          | Working (limits) | `extHostUrls.ts`              | `registerUriHandler` / `unregisterUriHandler` acknowledged (`Providers::Acknowledge`); `$createAppUri` relayed; `uri.handle` maps `$handleUri` into `ExtHostUrls` in `Element/Cocoon/Source/Protocol/Reverse.ts`                                                                                                                                                                                                                                                                                                                | Limits: `uri.handle` needs a payload handle or a Relay-captured registration, else `MissingHandle`                                                                                                                                                                                                                                                                                                                                                    |
| `onDidChangeWindowState`                                             | `A`          | Working (limits) | `extHostWindow.ts`            | `$getInitialState` reads [`Mountain`][Mountain] ⛰️'s `WindowStateDTO` (`IsFocused`/`IsActive`) through `Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/WindowUI.rs` `getInitialState`; `Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Close.rs` records Tauri `WindowEvent::Focused` in `WorkspaceState::SetWindowFocused` and sends `ExtHostWindow$onDidChangeWindowFocus` / `ExtHostWindow$onDidChangeWindowActive` alongside `ExtHostWindow$onDidChangeActiveNativeWindowHandle` | Limits: only the main window's `Focused` event is tracked, so `active` mirrors `focused` (no occlusion/minimize or auxiliary-window events); notifications are sent only when a flag changes and are dropped while [`Cocoon`][Cocoon] 🦋 is disconnected (the ext host reads the current state through `$getInitialState` on connect)                                                                                                                 |
| `showNotebookDocument`                                               | `A`          | Partial          | `extHostNotebookDocuments.ts` | `tryShowNotebookDocument` emits `sky://editor/openDocument`; `tryCreateNotebook` / `tryOpenNotebook` / `trySaveNotebook` handled (`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread.rs`)                                                                                                                                                                                                                                                                                                    | notebook document/editor state lives in `MainThreadNotebooks` (hydration, open/close, cell status bar); `MainThreadNotebooks` stores kernel DTOs and affinity, emits `sky://notebook/kernel-registered`, `sky://notebook/kernel-updated`, `sky://notebook/kernel-removed` and `sky://notebook/kernel-affinity`, and [`Sky`][Sky] 🌌 registers kernels with `INotebookKernelService` and forwards `ExtHostNotebookKernels$executeCells`/`$cancelCells` |

### `vscode.workspace` 🧩

| Operation                                                                                                 | Primary | Status  | Stock file                           | [`Mountain`][Mountain] ⛰️                                                                                                                                                                                                                                                                  | [`Sky`][Sky] 🌌                              |
| --------------------------------------------------------------------------------------------------------- | ------- | ------- | ------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------- |
| `workspaceFolders`                                                                                        | `A`     | Working | `extHostWorkspace.ts`                | seeded via `InitializationData.FoldersWire`                                                                                                                                                                                                                                                | -                                            |
| `onDidChangeWorkspaceFolders`                                                                             | `A`     | Working | `extHostWorkspace.ts`                | `sky://workspace/foldersChanged`                                                                                                                                                                                                                                                           | -                                            |
| `getWorkspaceFolder`                                                                                      | `A+B`   | Working | `extHostWorkspace.ts`                | -                                                                                                                                                                                                                                                                                          | -                                            |
| `textDocuments`                                                                                           | `A`     | Working | `extHostDocuments.ts`                | `sky://lifecycle/synchronizeDocuments`                                                                                                                                                                                                                                                     | -                                            |
| `openTextDocument`                                                                                        | `A+B`   | Working | `extHostDocuments.ts`                | `file:read` `gRPC`                                                                                                                                                                                                                                                                         | -                                            |
| `onDidOpen/Close/SaveTextDocument`                                                                        | `A`     | Working | `extHostDocuments.ts`                | -                                                                                                                                                                                                                                                                                          | -                                            |
| `onWillSaveTextDocument`                                                                                  | `A`     | Partial | `extHostDocumentSaveParticipant.ts`  | `$participateInSave` `gRPC`                                                                                                                                                                                                                                                                | -                                            |
| `applyEdit`                                                                                               | `A+S`   | Partial | `extHostBulkEdits.ts`                | `sky://workspace/applyEdit` + `ResolveUIRequest`                                                                                                                                                                                                                                           | `workbench.action.applyThemeFromFile` (stub) |
| `save` / `saveAs`                                                                                         | `A+B`   | Working | `extHostDocuments.ts`                | `Workspace.Save` -> `sky://workspace/save` (fires `document.willSave`, then `$acceptModelSaved`); `Workspace.SaveAs` -> `sky://workspace/saveAs`; `saveAll` -> `sky://workspace/saveAll`                                                                                                   | [`Sky`][Sky] 🌌 workbench save handlers      |
| `fs.readFile` / `writeFile` / `stat` / `readDirectory` / `createDirectory` / `delete` / `rename` / `copy` | `B`     | Working | `extHostFileSystemConsumer.ts`       | `file:*` `gRPC`                                                                                                                                                                                                                                                                            | -                                            |
| `fs.isWritableFileSystem`                                                                                 | `A`     | Working | -                                    | -                                                                                                                                                                                                                                                                                          | -                                            |
| `registerFileSystemProvider`                                                                              | `A`     | Partial | `extHostFileSystem.ts`               | `registerFileSystemProvider` / `unregisterProvider` acknowledged (`Providers::Acknowledge`); provider registry lives in the ext host; `fs.*` relayed to [`Mountain`][Mountain] ⛰️                                                                                                          | -                                            |
| `createFileSystemWatcher`                                                                                 | `B`     | Partial | `extHostFileSystemEventService.ts`   | `notify` watcher in `Element/Mountain/Configuration/Source/Environment/Workspace/FileWatcherProvider.rs`; `watch` / `unwatch` relayed to `Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/FileWatcher.rs`; `$fileWatcher:event` emitted to [`Cocoon`][Cocoon] 🦋 | -                                            |
| `findFiles`                                                                                               | `B`     | Working | `extHostSearch.ts`                   | `search:findFiles` (`globset`)                                                                                                                                                                                                                                                             | new `ISearchResultProvider`                  |
| `findTextInFiles`                                                                                         | `B`     | Working | `extHostSearch.ts`                   | `search:findInFiles`                                                                                                                                                                                                                                                                       | new provider                                 |
| `registerTextDocumentContentProvider`                                                                     | `A`     | Partial | `extHostDocumentContentProviders.ts` | `register_text_document_content_provider` notif-drop covered                                                                                                                                                                                                                               | -                                            |
| `getConfiguration` / `onDidChangeConfiguration`                                                           | `A+B`   | Working | `extHostConfiguration.ts`            | `Configuration` cache                                                                                                                                                                                                                                                                      | `IConfigurationService`                      |
| `registerTaskProvider`                                                                                    | `A`     | Partial | `extHostTask.ts`                     | `registerTaskProvider` / `unregisterTaskProvider` acknowledged (`Providers::Acknowledge`)                                                                                                                                                                                                  | -                                            |

### `vscode.languages` 🧩

| Operation                                | Primary | Status  | Stock file                   | [`Mountain`][Mountain] ⛰️                                                                                                       | [`Sky`][Sky] 🌌                                                  |
| ---------------------------------------- | ------- | ------- | ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| `registerCompletionItemProvider`         | `A`     | Partial | `extHostLanguageFeatures.ts` | `register_completion_item_provider` + `GetCompletions` `gRPC`                                                                   | -                                                                |
| `registerHoverProvider`                  | `A`     | Partial | same                         | `register_hover_provider` + `GetHoverAtPosition` `gRPC`                                                                         | -                                                                |
| `registerDefinitionProvider`             | `A`     | Partial | same                         | `register_definition_provider` + `GetDefinition` `gRPC`                                                                         | -                                                                |
| `registerReferenceProvider`              | `A`     | Partial | same                         | `register_reference_provider` + `GetReferences` `gRPC`                                                                          | -                                                                |
| `registerDocumentSymbolProvider`         | `A`     | Partial | same                         | `GetDocumentSymbols` `gRPC`                                                                                                     | -                                                                |
| `registerCodeActionsProvider`            | `A`     | Partial | same                         | `register_code_actions_provider`                                                                                                | -                                                                |
| `registerCodeLensProvider`               | `A`     | Partial | same                         | `register_code_lens_provider`                                                                                                   | -                                                                |
| `registerDocumentFormattingEditProvider` | `A`     | Partial | same                         | `register_document_formatting_provider`                                                                                         | -                                                                |
| `registerRenameProvider`                 | `A`     | Partial | same                         | `register_rename_provider`                                                                                                      | -                                                                |
| `registerInlayHintsProvider`             | `A`     | Partial | same                         | `register_inlay_hints_provider`                                                                                                 | -                                                                |
| `registerFoldingRangeProvider`           | `A`     | Partial | same                         | `register_folding_range_provider`                                                                                               | -                                                                |
| `registerSemanticTokensProvider`         | `A`     | Partial | same                         | `register_semantic_tokens_provider`                                                                                             | -                                                                |
| `registerSignatureHelpProvider`          | `A`     | Partial | same                         | `register_signature_help_provider`                                                                                              | -                                                                |
| `registerInlineCompletionItemProvider`   | `A+B`   | Partial | same                         | `register_inline_completion_item_provider` + `language:provideInlineCompletions` `IPC` -> `ProvideInlineCompletionItems` `gRPC` | `ILanguageFeaturesService.inlineCompletionsProvider.register(*)` |
| `setTextDocumentLanguage`                | `A+S`   | Working | `extHostLanguages.ts`        | `sky://languages/setDocumentLanguage`                                                                                           | `Monaco` language setter                                         |
| `setLanguageConfiguration`               | `A+S`   | Working | `extHostLanguages.ts`        | `sky://language/configure`                                                                                                      | -                                                                |
| `createDiagnosticCollection`             | `A+S`   | Working | `extHostDiagnostics.ts`      | `sky://diagnostics/changed`                                                                                                     | workbench diagnostics                                            |
| `match`                                  | `A`     | Working | `extHost.api.impl.ts`        | -                                                                                                                               | -                                                                |

### `vscode.debug` 🐛

| Operation                                         | Primary | Status           | Stock file               | [`Mountain`][Mountain] ⛰️                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | [`Sky`][Sky] 🌌                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| ------------------------------------------------- | ------- | ---------------- | ------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `registerDebugConfigurationProvider`              | `A`     | Partial          | `extHostDebugService.ts` | `registerDebugConfigurationProvider` / `unregisterDebugConfigurationProvider` acknowledged by the `MainThread` fallback; `DebugProvider::StartDebugging` calls `$resolveDebugConfiguration` reverse-RPC                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | -                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `registerDebugAdapterDescriptorFactory`           | `A`     | Partial          | same                     | `registerDebugAdapterDescriptorFactory` acknowledged; `StartDebugging` calls `$provideDebugAdapter` reverse-RPC (then `$startDASession` for an inline `implementation` adapter)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | -                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `registerDebugAdapterTrackerFactory`              | `A`     | Partial          | same                     | acknowledged by the `MainThread` fallback and recorded in `MainThread.Services.DebugTrackerFactories` (bookkeeping only; [`Mountain`][Mountain] ⛰️ never reads it). The compiled ext host keeps the tracker factories and attaches them only inside `$startDASession` for inline `implementation` adapters; Mountain-spawned `executable`/`server`/`pipeServer` adapters get no tracker callbacks (vanilla VS Code attaches trackers to the extension-host adapter only)                                                                                                                                                                                                                               | -                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `startDebugging`                                  | `A+B`   | Working (limits) | same                     | `Debug.Start` -> `DebugProvider::StartDebugging` spawns/connects `executable`, `server`, `pipeServer` adapters (`Element/Mountain/Configuration/Source/Environment/Runtime/DebugProvider/SpawnExecutableAdapter.rs`, `Element/Mountain/Configuration/Source/Environment/Runtime/DebugProvider/ConnectServerAdapter.rs`, `Element/Mountain/Configuration/Source/Environment/Runtime/DebugProvider/ConnectPipeServerAdapter.rs`) and emits `sky://debug/sessionStart`; reverse-RPC `$resolveDebugConfiguration` / `$provideDebugAdapter` / `$startDASession` and `$onDidStartDebugSession`/`$onDidTerminateDebugSession` are mapped in [`Cocoon`][Cocoon] 🦋 `Element/Cocoon/Source/Protocol/Reverse.ts` | `Element/Sky/Source/Function/Sky/Bridge/InstallDebug.ts` relays `sky://debug/*`                                                                                                                                                                                                                                                                                                                                                                                                                              |
| `activeDebugSession` / `onDidStart/ChangeSession` | `A`     | Partial          | same                     | live getter `__activeDebugSession`; `debug.didStartSession` / `debug.didChangeActiveSession` Emitter events; `debug:getSessions` forwards to [`Cocoon`][Cocoon] 🦋                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | -                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `addBreakpoints` / `removeBreakpoints`            | `A+S`   | Partial          | same                     | `debug:addBreakpoints` / `debug:removeBreakpoints` (`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Debug.rs`) update state and emit `sky://debug/breakpointsChanged`, then forward to [`Cocoon`][Cocoon] 🦋; Track's `Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Debug.rs` emits `sky://debug/addBreakpoints`/`removeBreakpoints` records with `id`, `line`/`character`, 1-based `lineNumber`/`column` and `location`                                                                                                                                                                                                                     | `InstallDebug` normalizes `sky://debug/addBreakpoints`/`removeBreakpoints` payloads (array, `{ breakpoints }`, `{ added }`/`{ removed }`), calls `IDebugService.addBreakpoints(uri, rawBps)` per URI plus `addFunctionBreakpoint`/`addDataBreakpoint`, and removes by preserved id first, then URI+line+column for source records, function name (+condition/hitCondition) for function records and data id/label for data records (`removeBreakpoints`/`removeFunctionBreakpoints`/`removeDataBreakpoints`) |
| `activeStackItem`                                 | `A`     | Working          | same                     | [`Sky`][Sky] 🌌's `InstallDebug` subscribes to `IDebugService.getViewModel()` `onDidFocusStackFrame`/`onDidFocusThread` and sends `debug.focusStackFrame`; `Element/Cocoon/Source/Protocol/Reverse.ts` maps it to `ExtHostDebugService.$acceptStackFrameFocus`                                                                                                                                                                                                                                                                                                                                                                                                                                         | `InstallDebug` forwards focus changes                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |

### `vscode.tasks` 🧩

| Operation                                            | Primary | Status  | Stock file       | [`Mountain`][Mountain] ⛰️                                                                                                                                                                                                                                                                                                                                                                                                         | [`Sky`][Sky] 🌌 |
| ---------------------------------------------------- | ------- | ------- | ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------- |
| `registerTaskProvider`                               | `A`     | Partial | `extHostTask.ts` | `registerTaskProvider` / `unregisterTaskProvider` acknowledged (`Providers::Acknowledge`)                                                                                                                                                                                                                                                                                                                                         | -               |
| `fetchTasks`                                         | `A`     | Partial | same             | `Task.Fetch` -> [`Mountain`][Mountain] ⛰️ round-trip to `ExtHostTaskService.fetchTasks` (no native task catalogue)                                                                                                                                                                                                                                                                                                                | -               |
| `executeTask`                                        | `A+B`   | Working | same             | `Task.Execute` runs `shell` / `process` tasks locally in [`Mountain`][Mountain] ⛰️ (`tokio::process::Command`), streams stdout/stderr to an output channel, notifies [`Cocoon`][Cocoon] 🦋 `$onDidStartTask` / `$onDidStartTaskProcess` / `$onDidEndTaskProcess` / `$onDidEndTask`, emits `sky://task/completed`; extension-provided/custom tasks fall back to the [`Cocoon`][Cocoon] proxy; `Task.Terminate` kills the local pid | -               |
| `taskExecutions` / `onDidStartTask` / `onDidEndTask` | `A`     | Partial | same             | live `Executions` Map; `task.didStart` / `task.didEnd` / `task.didStartProcess` / `task.didEndProcess` Emitter events                                                                                                                                                                                                                                                                                                             | -               |

### `vscode.scm` 🌿

| Operation                       | Primary | Status  | Stock file                               | [`Mountain`][Mountain] ⛰️                                                                                                                                                                                                                                                                                                                                                                                                                 | [`Sky`][Sky] 🌌                                                                                                                                                                                                                                                              |
| ------------------------------- | ------- | ------- | ---------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `createSourceControl`           | `A+S`   | Working | `extHostSCM.ts`                          | stock renderer `MainThreadSCM` owns providers, groups and resources; Mountain keeps no SCM mirror (`Element/Mountain/Configuration/Source/Command/SourceControlManagement/Status/GetAllSourceControlManagementState.rs` returns empty maps), and its SCM surface is the pure `createSourceControl` decision tile at `Element/Mountain/Configuration/Source/VSCodeAPI/scm/createSourceControl.rs` plus the Git handlers and Tauri commands | stock renderer owns SCM (`SkySCMAdapter` Owner `StockRenderer`, `SkySCMChannels` empty, native provider owns repository and yields to stock); Cocoon coalesces raw `$scm:*` relay frames (`Element/Cocoon/Source/Protocol/Server/Function/Notification/CoalesceSCMFrame.ts`) |
| `inputBox.value` read/write     | `A`     | Partial | `extHostSCM.ts`                          | stock renderer `MainThreadSCM` owns the SCM input box; `$scm:setInputBoxValue` / `$scm:setInputBoxPlaceholder` frames are coalesced in Cocoon and relayed to the renderer; Mountain keeps no SCM state                                                                                                                                                                                                                                    | -                                                                                                                                                                                                                                                                            |
| `$gitExec` (built-in `git` ext) | `B`     | Working | `git/out/model.js` -> `localGit` channel | `localGit:exec` via `HandleExec.rs`; `git:clone/pull/checkout/revParse/fetch/revListCount/cancel/isAvailable` in `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git/` handlers                                                                                                                                                                                                                              | -                                                                                                                                                                                                                                                                            |

> SCM depth limits: the stock renderer `MainThreadSCM` owns providers, groups
> and resources; Mountain keeps no SCM mirror
> (`Element/Mountain/Configuration/Source/Command/SourceControlManagement/Status/GetAllSourceControlManagementState.rs`
> returns empty maps). Mountain-side SCM work is the pure `createSourceControl`
> decision tile at
> `Element/Mountain/Configuration/Source/VSCodeAPI/scm/createSourceControl.rs`
> plus the Git wire handlers and Tauri SCM commands. Merge-conflict resolution
> UI is pending (git operations live in the bundled git extension over `git:*`
> and the SCM Tauri commands).

### `vscode.env` ⚙️

| Operation                                                                    | Primary | Status                     | Stock file            | [`Mountain`][Mountain] ⛰️                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | [`Sky`][Sky] 🌌                                                                                                                                          |
| ---------------------------------------------------------------------------- | ------- | -------------------------- | --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `appName` / `appRoot` / `uriScheme` / `language` / `machineId` / `sessionId` | `A`     | Working                    | `extHost.api.impl.ts` | `appName` / `appRoot` / `appUriScheme` / `appLanguage` seeded in `InitData.environment`; `machineId` / `sessionId` in `InitData.telemetryInfo`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | -                                                                                                                                                        |
| `shell` / `isNewAppInstall`                                                  | `A`     | Working (limits)           | same                  | Native tiles exist: `VSCodeAPI/env/shell` resolves an `Environment:GetValue` read for key `shell`, and `VSCodeAPI/env/isNewAppInstall` is a pure decision returning `false`. `InitData.environment` seeds `shell` (terminal-profile resolution with `SHELL`/`COMSPEC` fallback) and `isNewAppInstall` (`IsNewAppInstallAt`/`NewInstallMarker`: `true` until `User/globalStorage/storage.json` exists) in `ProcessManagement/InitializationData.rs`; the seeded `environment.isNewAppInstall` is a separate dynamic init-data field. Limits: vanilla `extHost.api.impl.ts` computes the `env.isNewAppInstall` API value from `initData.telemetryInfo.firstSessionDate` (not `environment.isNewAppInstall`); Land fixes `firstSessionDate` at the `FirstSessionDate` seed `2024-01-01T00:00:00.000Z`, so the API value and the tile decision are deterministically `false`; live `telemetryInfo` is not read by the tile. | -                                                                                                                                                        |
| `isAppPortable`                                                              | `A`     | Working (limits)           | same                  | `InitData.environment` seeds `isPortable: false` in `ProcessManagement/InitializationData.rs`; [`Cocoon`][Cocoon] 🦋 `Protocol/InitData.ts` preserves it and vanilla `extHost.api.impl.ts` reads it for `isAppPortable`. Limit: hard-coded false, so portable installs are not detected.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | -                                                                                                                                                        |
| `clipboard.readText` / `writeText`                                           | `B`     | Working                    | `extHostClipboard.ts` | `nativeHost:readClipboard` / `writeClipboard` via `Tauri`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | -                                                                                                                                                        |
| `openExternal`                                                               | `B`     | Working                    | `extHostWindow.ts`    | `MainThreadWindowShape.$openUri` -> [`Mountain`][Mountain] ⛰️ `WindowUI` openUri -> `NativeHost/OpenExternal` for external schemes (http/https/mailto/etc.) without a [`Sky`][Sky] 🌌 UI request; editor open via [`Sky`][Sky] `EditorOpenDocument` for file/untitled/other schemes                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     | `EditorOpenDocument` routes external schemes to `nativeHost:openExternal` and opens `file`/`untitled` through `_workbench.open` (fallback `vscode.open`) |
| `asExternalUri`                                                              | `A`     | Working (limits)           | same                  | `asExternalUri` / `MainThreadWindowShape.$asExternalUri` (`WindowUI` `Window.AsExternalUri`), the `env:asExternalUri` / `env:resolveExternalUri` IPC handler (`DispatchMatch`) and `Providers::AsExternalUri` all resolve through the shared `ResolveWithTunnel` and return `{ scheme, authority, path, query, fragment, uri }` with the resolved `uri`; loopback URIs rewrite to an existing tunnel's `localAddress` (or open one on demand when the tunnel provider is active). The pure `VSCodeAPI/env/asExternalUri` tile is an echo-only compatibility path without tunnel state. Limits: bare filesystem paths and unparseable URIs fall back to `file:///`; non-loopback URIs are unchanged                                                                                                                                                                                                                      | -                                                                                                                                                        |
| `remoteName` / `remoteAuthority`                                             | `A`     | Working (always undefined) | `extHostWorkspace.ts` | -                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | -                                                                                                                                                        |

> **Extension secrets:**
>
> - `context.secrets.get/store/delete` are backed by `encryption:encrypt` /
>   `encryption:decrypt` `IPC`.
> - Cipher: `AES-256-GCM`.
> - Key: machine-stable, derived as `SHA-256` of the machine `UUID`.
> - Handlers live in
>   `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Encryption/`.

### `vscode.extensions` 🧩

| Operation          | Primary | Status  | Stock file            | [`Mountain`][Mountain] ⛰️ | [`Sky`][Sky] 🌌 |
| ------------------ | ------- | ------- | --------------------- | ------------------------- | --------------- |
| `getExtension(id)` | `A`     | Working | `extHost.api.impl.ts` | `extensions:get`          | -               |
| `all`              | `A`     | Working | same                  | `extensions:getInstalled` | -               |
| `onDidChange`      | `A`     | Working | same                  | `$deltaExtensions` `gRPC` | -               |

### `vscode.authentication` 🔐

| Operation                        | Primary | Status  | Stock file                 | [`Mountain`][Mountain] ⛰️                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | [`Sky`][Sky] 🌌 |
| -------------------------------- | ------- | ------- | -------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------- |
| `registerAuthenticationProvider` | `A`     | Partial | `extHostAuthentication.ts` | `register_authentication_provider`; `$onDidChangeAuthenticationSessions`, `$onDidUnregisterAuthenticationProvider` and `$onDidChangeDynamicAuthProviderTokens` (plus `ExtHostAuthentication$*` aliases) reverse routes reach `ExtHostAuthentication`. The [`Common`][Common] 🧑🏻‍🏭 `Authentication` trait has callers for `getSessionsFromChallenges`/`createSessionFromChallenges`/`registerDynamicAuthProvider`/`registerXaaAuthProvider` and forwards options on `createSession`. Limit: `getAccounts` has no [`Mountain`][Mountain] ⛰️ caller. | -               |
| `getSession`                     | `A`     | Partial | same                       | `$getSession` `gRPC`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | -               |
| `getAccounts`                    | `A`     | Partial | same                       | -                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               | -               |

### `vscode.notebooks` 📖

| Operation                                   | Primary | Status  | Stock file                  | [`Mountain`][Mountain] ⛰️                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | [`Sky`][Sky] 🌌 |
| ------------------------------------------- | ------- | ------- | --------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------- |
| `createNotebookController`                  | `A`     | Partial | `extHostNotebookKernels.ts` | `addKernel` / `removeKernel` / `updateKernel` / `addKernelDetectionTask` and execution methods acknowledged; kernel lifecycle is mirrored to [`Sky`][Sky] 🌌 (`sky://notebook/kernel-*`), and [`Sky`][Sky] registers the kernel with `INotebookKernelService`, forwards `ExtHostNotebookKernels$acceptNotebookAssociation`, and calls `ExtHostNotebookKernels$executeCells`/`$cancelCells` through `cocoon:request` (limits: selection/execution stay workbench-owned; `updateExecution` outputs and `editType` 3 execution state plus `completeExecution` completion fields are projected into stored cells, creating a minimal synthetic document for an unknown `createExecution` URI) | -               |
| `registerNotebookCellStatusBarItemProvider` | `A`     | Partial | -                           | `registerNotebookCellStatusBarItemProvider` acknowledged by the `MainThread` fallback; `ExtHostNotebook$provideNotebookCellStatusBarItems` / `releaseNotebookCellStatusBarItems` (and `notebook.*` aliases) marshal pulls/releases, and `MainThreadNotebooks::ProvideCellStatusBar` emits `sky://notebook/cell-status-bar`. Each returned cacheId is released through `ExtHostNotebook$releaseNotebookCellStatusBarItems` after the emit.                                                                                                                                                                                                                                                 | -               |
| `registerNotebookSerializer`                | `A`     | Partial | `extHostNotebook.ts`        | `registerNotebookSerializer` / `unregisterNotebookSerializer` acknowledged; `tryCreateNotebook` / `tryOpenNotebook` / `trySaveNotebook` / `tryShowNotebookDocument` handled in `Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread.rs`; `ExtHostNotebook$dataToNotebook` / `notebookToData` (and `notebook.*` aliases) marshal serializer calls and [`Mountain`][Mountain] ⛰️ hydrates `file:` notebooks through the matching serializer. `trySaveNotebook` / `SaveNotebook` serialize through `ExtHostNotebook$notebookToData` and send the real bytes to `sky://workspace/save`.                                                                      | -               |

### `vscode.tests` 🧪

| Operation                     | Primary | Status  | Stock file          | [`Mountain`][Mountain] ⛰️                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | [`Sky`][Sky] 🌌                                                                                                                                                                                                                                                                                                                                          |
| ----------------------------- | ------- | ------- | ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `createTestController`        | `A`     | Partial | `extHostTesting.ts` | `sky://test/registered` emit plus `sky://tests/controller-created` (`Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider.rs`); `registerTestController` / `updateController` / `unregisterTestController` acknowledged; `runTests` mints a run id (`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread.rs`) and `TestProvider::RunTests` proxies to [`Cocoon`][Cocoon] 🦋 `ExtHostTesting$runControllerTests`                                                                           | `Element/Sky/Source/Function/Sky/Bridge/InstallTests.ts` registers an `ITestController` adapter with `ITestService` per controller and applies run/profile/diff updates                                                                                                                                                                                  |
| `Run profile` / `run request` | `A`     | Partial | same                | `TestProvider` runs/proxies test runs through [`Cocoon`][Cocoon] 🦋 `ExtHostTesting$runControllerTests`; `TestProvider`/`MainThreadTesting` emit `sky://tests/{run-started,run-updated,run-ended,result,profile,profile-updated,profile-removed,diff,coverage,task-started,task-finished}` and reverse-send `ExtHostTesting$publishTestResults`/`$disposeRun`/`$setDefaultRunProfiles`/`$acceptDiff` from real stored run/result state (`RunStarted -> ResultsPublished -> RunDisposed`); no native test runner in [`Mountain`][Mountain] ⛰️ | `InstallTests` registers profile/result adapters with `ITestService`/`ITestProfileService`/`ITestResultService`, applies run/result/diff updates and profiles, and relays `ExtHostTesting$provideTestFollowups`/`$executeTestFollowup`/`$disposeTestFollowups`/`$getTestsRelatedToCode`/`$cancelExtensionTestRun`; `sky://tests/coverage` is a DOM relay |

### `vscode.chat` / `vscode.lm` 💬

| Operation                           | Primary | Status  | Stock file                 | [`Mountain`][Mountain] ⛰️                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | [`Sky`][Sky] 🌌 |
| ----------------------------------- | ------- | ------- | -------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------- |
| `createChatParticipant`             | `A`     | Partial | `extHostChatAgents2.ts`    | chat registrations/events acknowledged by the `MainThread` fallback; no chat backend                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | -               |
| `registerLanguageModelChatProvider` | `A`     | Partial | `extHostLanguageModels.ts` | `registerLanguageModelProvider` / `onLMProviderChange` / `selectChatModels` / `tryStartChatRequest` / `reportResponsePart` / `reportResponseDone` / `cancelLanguageModelChatRequest` wired to the ext-host provider callbacks (`$provideLanguageModelChatInfo`, `$startChatRequest`, `$acceptResponsePart`, `$acceptResponseDone`, `$cancelLanguageModelChatRequest`, `$onChatModelsChange`, `$provideTokenLength`, `$isFileIgnored`); request state `started -> streaming -> done / errored / cancelled`; binary `data` parts are revived into `VSBuffer` entries inside `SerializableObjectWithBuffers` by the `Reverse` routes; no built-in Copilot model backend | -               |
| `selectChatModels`                  | `A`     | Partial | same                       | returns model identifiers pulled from the registered provider extensions through `$provideLanguageModelChatInfo`; no built-in model backend                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          | -               |

### `vscode.l10n` 🌐

| Operation         | Primary | Status  | Stock file                      | [`Mountain`][Mountain] ⛰️        | [`Sky`][Sky] 🌌 |
| ----------------- | ------- | ------- | ------------------------------- | -------------------------------- | --------------- |
| `t(message, ...)` | `A`     | Working | `vs/base/common/l10n.ts`        | -                                | -               |
| `bundle` / `uri`  | `A`     | Working | `extHostLocalizationService.ts` | `NLS` bundle loaded at scan time | -               |

### `vscode.comments` 💬

| Operation                 | Primary | Status  | Stock file           | [`Mountain`][Mountain] ⛰️                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | [`Sky`][Sky] 🌌 |
| ------------------------- | ------- | ------- | -------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------- |
| `createCommentController` | `A`     | Partial | `extHostComments.ts` | in-process thread store in `Element/Mountain/Configuration/Source/Environment/Language/CommentsProvider/`; `MainThreadServices` mirrors controller/thread mutations as `sky://comments/threads-changed` and invokes the comments senders for template create/update, thread delete and `setActiveComment`; `CommentsProvider::SendProvideCommentingRanges` and [`Sky`][Sky] 🌌's `InstallComments` bridge controller are wired (`getDocumentComments` requests `ExtHostComments$provideCommentingRanges` with `[controllerHandle, uriComponents]`, caches per controller/document version, and drops the cache on model-content/`updateCommentingRanges`/snapshot refresh; `getNotebookComments` handles `vscode-notebook-cell` threads). Limits: comment bodies pass through as stored; notebook cell threads need `isDocumentCommentThread: false` or a non-range to be recognized; no Comments viewlet is painted for plain thread snapshots | -               |

---

## 2. Domain-grouped preferred-primary matrix 🗺️

Grouped to highlight where `Rust` wins vs where `Stock-Node` wins.

### `Rust`-native primary (`Track B` wins) ⚡

High I/O, process, or syscall-bound operations where `Node.js` adds latency and
the stock code ultimately bridges to the same native syscall anyway:

- `File system` - `workspace.fs.*`, scanner reads. [`Mountain`][Mountain] ⛰️
  owns `File::*` via `tokio`; gives zero-copy, sandbox gating, and transparent
  scheme resolution. Stock `extHostFileSystemConsumer.ts` would just marshal
  `JSON` over `IPC` to do the same syscall.
- `Find files / text search` - `workspace.findFiles` / `findTextInFiles`.
  [`Mountain`][Mountain] ⛰️'s `globset` + walk is measured faster than
  `Node.js`'s `glob` package; migrating to the `ripgrep` crate is the next perf
  tier.
- `Terminal PTY` - already [`Mountain`][Mountain] ⛰️-owned via `portable-pty`.
  Stock `extHostTerminalService.ts` is a shim that forwards to a native `PTY`
  regardless; [`Land`][Land] 🏞️ cuts out the middle hop.
- `Git subprocess` - the built-in `git` extension's `$gitExec` call pattern.
  [`Mountain`][Mountain] ⛰️ spawns `git` as a child process and returns raw
  stdout. Working.
- `File watch` - `createFileSystemWatcher`. [`Mountain`][Mountain] ⛰️'s
  `FileWatcherProvider` uses the `notify` crate and relays `watch`/`unwatch`
  through
  `Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/FileWatcher.rs`;
  `$fileWatcher:event` maps into `ExtHostFileSystemEventService.$onFileEvent` in
  `Element/Cocoon/Source/Protocol/Reverse.ts`.
- `Native dialogs / clipboard / openExternal` - `Tauri` already covers these. No
  `Node.js` alternative in an `Electron`-less build anyway.
- `Process spawn for debug adapters / task exec` - working with limits:
  `DebugProvider` spawns/connects `executable`, `server` and `pipeServer`
  adapters, and `Task.Execute` spawns `shell`/`process` tasks via
  `tokio::process`; extension-provided adapters/tasks fall back to the
  [`Cocoon`][Cocoon] 🦋 proxy.

### `Node.js`-stock primary (`Track A` wins) 📋

State-heavy or coordination-heavy APIs where stock `VS Code` already handles
nuance (revision history, undo merge, decoration overlay, language feature
merge, cancellation token propagation) that would need re-implementation.
Reusing the stock file unchanged is cheaper than maintaining an original `Rust`
backend:

- `Command registry` - `extHostCommands.ts` already does arg validation,
  contributed-command routing, cancellation. [`Sky`][Sky] 🌌 calls the real
  `ICommandService`; [`Cocoon`][Cocoon] 🦋 mirrors through stock.
- `Language features` - `extHostLanguageFeatures.ts` manages provider
  registries, merges results from multiple providers, caches. A `Rust` rewrite
  would take months; the `gRPC` path just proxies, which is cheap.
- `Editor / document / selection` - `extHostDocuments.ts`,
  `extHostTextEditor.ts` - source-of-truth for dirty state, encoding, `EOL`,
  versions. Must live in the extension host where edits originate.
- `Configuration` - `extHostConfiguration.ts` with scope resolution, override
  patterns, deprecation chains. Reuse stock.
- `Messages / dialogs / quick-input` - `extHostMessageService.ts`,
  `extHostQuickOpen.ts`. The UI is [`Sky`][Sky] 🌌's, but the request/response
  serialisation is stock.
- `Progress` - `extHostProgress.ts` with cancellation, chained progress
  reporters. Stock.
- `Secrets / storage / memento` - `extHostSecrets.ts`, `extHostStorage.ts` -
  state shapes are `VS Code`-specific; reuse stock.
- `Authentication` - complex session lifecycle, provider precedence. Stock.
- `Debug` / `Tasks` - protocol-heavy (`DAP`, task schema). Stock core +
  [`Mountain`][Mountain] ⛰️-owned process spawn for the transport.
- `Webviews` - `extHostWebview.ts` plus `iframe`-in-workbench UI. Stock
  end-to-end; [`Sky`][Sky] 🌌 hosts the `iframe`.
- `Notebooks` - large surface, tightly coupled to workbench layout manager.
  Stock.
- `Tree views` - `extHostTreeViews.ts` handles visibility, selection, reveal,
  description updates. Stock + [`Sky`][Sky] 🌌 render.

### Hybrid (per-operation split) 🔀

- `SCM` - `extHostSCM.ts` stock for provider registration and resource-state
  updates, but `git.createSourceControl` needs a round trip to the workbench's
  `ISCMService` ([`Sky`][Sky] 🌌-direct) for the viewlet to render; the `git`
  extension's `$gitExec` stays [`Mountain`][Mountain] ⛰️-native.
- `Terminal shell integration` - shell events via `extHost`, `PTY` via
  [`Mountain`][Mountain] ⛰️.
- `FileSystemProvider` - if an extension registers one, [`Cocoon`][Cocoon] 🦋
  forwards reads via `gRPC` to [`Mountain`][Mountain] ⛰️ for disk ops; the
  provider interface itself lives in stock.
- `Status bar` - stock `extHostStatusBar.ts` manages entry lifecycle;
  [`Sky`][Sky] 🌌's native `IStatusbarService` renders via
  `__CEL_SERVICES__.Statusbar` (landed).

---

## 3. Extension-host protocol 🧭

[`Cocoon`][Cocoon] 🦋 hosts the vanilla `extensionHostProcess.js` in-process
with the stock `RPCProtocol`, `MainContext` and `ExtHostContext` from
[`Rest`][Rest] ⛱️; the stock `mainThread*` classes run inside the
[`Sky`][Sky] 🌌 workbench bundle.

### MainContext dispatch 🔀

- `Element/Cocoon/Source/Protocol/MainContext.ts` holds 565 methods, all `Relay`
  (`RELAY_COUNT` 565, `UPSTREAM_COUNT` 0); six authored `Native` bootstrap
  overrides handle the handshake.
- Ext-host `MainContext` calls are `Relay`ed to [`Mountain`][Mountain] ⛰️
  (`Vine.CocoonService/ProcessMountainRequest`); a [`Mountain`][Mountain] ⛰️
  `-32601`/`Unimplemented` answer is recorded as `Passthrough` and resolved as
  `undefined`.
- `Element/Cocoon/Source/Protocol/Relay.ts` performs shape-aware normalization
  before dispatch.
- Reverse calls (`webview.*`, `progress.cancel`,
  `configuration.changed`/`configuration.change`, `$deltaWorkSpaceFolders`,
  `$activateByEvent`, `$deltaExtensions`, `tree.handleDrag`/`handleDrop`/
  `releaseDragOperation`, `scm.*`, `webview.deserialize`,
  `ExtHostCustomEditors$*`, `debug.focusStackFrame`, `$fileWatcher:event`,
  `decorations.provide`, `uri.handle`, the debug configuration/adapter/session
  routes, `test.*`, `quickInput.*`, `fs.*` and the language-feature
  `$provide*`/`$prepare*` set) dispatch through
  `Element/Cocoon/Source/Protocol/Reverse.ts`.
- `InitData` is read from `LAND_INIT_DATA_FILE` when [`Mountain`][Mountain] ⛰️
  supplies it; the init payload propagates `landConfiguration` (configuration
  data/keys), workspace folders and extension deltas.
- The boot handshake (`Ready` -> `InitData` -> `Initialized` -> `RPCProtocol`)
  has a 30 s timeout and explicit transport error handling.

### [`Sky`][Sky] 🌌 <-> [`Cocoon`][Cocoon] 🦋 IPC 🌐

- [`Sky`][Sky] 🌌 <-> [`Cocoon`][Cocoon] 🦋 calls use `cocoon:notify` /
  `cocoon:request` IPC, dispatched by
  `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs`.
- [`Mountain`][Mountain] ⛰️ forwards ext-host requests through the
  [`Vine`][Vine] 🌿 gRPC service; `Element/Cocoon/Source/Protocol/Server.ts`
  binds the [`Cocoon`][Cocoon] 🦋 service on
  `127.0.0.1:${COCOON_GRPC_PORT || 50052}` and
  `Element/Cocoon/Source/Protocol/Relay.ts` reaches [`Mountain`][Mountain] ⛰️ on
  `MOUNTAIN_GRPC_HOST` (default `127.0.0.1`) and `MOUNTAIN_GRPC_PORT` (default
  `50051`).

### Transport lanes 🛣️

- [`Cocoon`][Cocoon] 🦋 <-> [`Mountain`][Mountain] ⛰️ is `gRPC` (`Vine.proto`).
- [`Sky`][Sky] 🌌 <-> [`Mountain`][Mountain] ⛰️ is `Tauri` IPC, or the
  route-selected renderer bridge (`gRPC` for `VinegRPC`/`VinegRPCWeb`, browser
  host for browser routes).
- [`Sky`][Sky] 🌌 <-> [`Cocoon`][Cocoon] 🦋 goes through
  [`Mountain`][Mountain] ⛰️'s `cocoon:notify` / `cocoon:request` IPC.

---

## 4. Native acceleration ⚡

For each domain where `Rust` is the preferred primary, the pattern is:

1. Route the method through the generic `gRPC` envelope
   (`ProcessCocoonRequest`/`ProcessMountainRequest` or the `Envelope` stream);
   `Vine.proto` has four generic RPCs each on `MountainService` and
   `CocoonService` and five on `RendererService`, and no per-method typed RPC is
   added. The typed handlers under
   `Element/Mountain/Configuration/Source/RPC/Cocoon/` are not on the request
   path; the generic envelope is.
2. Implement the `Rust` handler under
   `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/<Domain>/<Method>.rs`
    - one file per method (per `PascalCase` naming convention).
3. Route the method through the generated `MainContext` table plus `Relay.ts`
   shape-aware normalization and [`Mountain`][Mountain] ⛰️'s `Track` /
   `GenericRequest` dispatch.

Current native domains:

1. `File watcher` (`notify` crate): `FileWatcherProvider` watches via `notify`
   and `watch`/`unwatch` relay through
   `Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/FileWatcher.rs`;
   `$fileWatcher:event` maps into `ExtHostFileSystemEventService.$onFileEvent`
   in `Element/Cocoon/Source/Protocol/Reverse.ts` (limits: handles outside
   `fs-event-<numeric>` are delivered without a session; malformed handles
   answer `InvalidFileEventHandle`).
2. `Debug adapter spawn`: `DebugProvider::StartDebugging` spawns/connects
   `executable`, `server` and `pipeServer` adapters and emits `sky://debug/*`;
   `Element/Cocoon/Source/Protocol/Reverse.ts` maps
   `$resolveDebugConfiguration`, `$createDebugAdapterDescriptor` ->
   `$provideDebugAdapter`,
   `$onDidStartDebugSession`/`$onDidTerminateDebugSession` ->
   `$acceptDebugSessionStarted`/`$acceptDebugSessionTerminated`,
   `$startDASession`/`$stopDASession`/`$sendDAMessage` and
   `$acceptStackFrameFocus` (limits: `MissingHandle`/`MissingSessionID` when a
   sender omits a provider/factory/adapter handle or session id).
3. `Task execution`: `Task.Execute` spawns `shell` / `process` tasks via
   `tokio::process`, streams `stdout`/`stderr` to an output channel and notifies
   [`Cocoon`][Cocoon] 🦋 of start/end; extension-provided and custom tasks fall
   back to the [`Cocoon`][Cocoon] 🦋 proxy.
4. `Git subprocess`: every `$gitExec` round-trip routes to
   [`Mountain`][Mountain] ⛰️'s `localGit:exec` handler (`HandleExec.rs`) or the
   curated handler for clone/pull/checkout/revParse/fetch.
5. `Ripgrep-backed text search`: [`Mountain`][Mountain] ⛰️ uses a `globset` walk
   for `findFiles`/`findTextInFiles`; swapping in the `ripgrep` crate's
   `grep_searcher` is the next perf tier.

---

## 5. Verification ✅

After each namespace changes:

- `Trace=dual-track` line confirms the route decision per op.
- `OTLP` spans record traffic by tier when telemetry is enabled (`Capture=true`,
  `Emit=true`, non-production).
- Integration test: launch with `Trace=short,provider-register`, exercise the
  feature from the UI, grep for `Activation failed` (must be 0) and
  `$<method> (no handler)` (must be 0).

---

## 6. Gap register 📋

The table is derived by `Maintain.Tools.CoverageMatrix` from the Rest
`Store::Upstream::VSCodeAPI` fact and the Maintain derived `Surface`, `Protocol`
and `ReactorConformanceCertificate` rows in `Target/Knowledge.redb`; `--Fix`
rewrites it and the `coverage-matrix` validator refuses a stale row. No
hand-maintained parity list is kept here.

| Status  | Item                                              | Detail                                                                                                                                                                                 |
| ------- | ------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Partial | `RPC/ExtHostRPC/MainThreadInteractiveShape`       | protocol gap `EmptyShapeMethods` for shape `MainThreadInteractiveShape` on surface `ExtHostRPC/MainThreadInteractiveShape`; evidence: `Derived.Protocol`                               |
| Partial | `RPC/ExtHostRPC/MainThreadMeteredConnectionShape` | protocol gap `EmptyShapeMethods` for shape `MainThreadMeteredConnectionShape` on surface `ExtHostRPC/MainThreadMeteredConnectionShape`; evidence: `Derived.Protocol`                   |
| Partial | `RPC/ExtHostRPC/MainThreadThemingShape`           | protocol gap `EmptyShapeMethods` for shape `MainThreadThemingShape` on surface `ExtHostRPC/MainThreadThemingShape`; evidence: `Derived.Protocol`                                       |
| Partial | `vscode.env.openExternal`                         | upstream VSCodeAPI fact `env.openExternal` maps to surface `VSCodeAPI/env/openExternal`, whose effective provider is `Passthrough`; evidence: `Upstream.VSCodeAPI` + `Derived.Surface` |

---

## Related Documentation 📖

- [Building][DocBuilding] - build entry points and profile usage
- [BuildMatrix][DocBuildMatrix] - build variant matrix
- [BuildPipeline][DocBuildPipeline] - build stages and env propagation
- [EnvironmentVariables][DocEnvironmentVariables] - complete env var reference
- [Shim][DocShim] - shim boot sequence and interception layers
- [Polyfills][DocPolyfills] - preload shims and transform pipeline
- [Workflow][DocWorkflow] - component interaction workflows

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
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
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
[Land]: https://github.com/CodeEditorLand/Land
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Water]: https://github.com/CodeEditorLand/Water
[DocBuilding]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Building.md
[DocBuildMatrix]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildMatrix.md
[DocBuildPipeline]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[DocEnvironmentVariables]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EnvironmentVariables.md
[DocShim]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Shim.md
[DocPolyfills]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Polyfills.md
[DocWorkflow]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow.md

# VS Code API Coverage Matrix

> [!IMPORTANT] **Current architecture (supersedes the details below).** Where
> this document and the source disagree, the source wins.
>
> - **16 Elements**: `Air`, `Cache`, `Cocoon`, `Common`, `Echo`, `Grove`,
>   `Maintain`, `Mist`, `Mountain`, `Rest`, `SideCar`, `Sky`, `Vine`, `Water`,
>   `Wind`, `Worker`. There is no `Output` Element - `Rest` owns the compiled VS
>   Code tree.
> - **Cocoon**: single-process `Node.js` host of the vanilla VS Code
>   `extensionHostProcess.js` from `Rest` (`RPCProtocol` / `MainContext` /
>   `ExtHostContext`). No Effect-TS `vscode` shim and no child-process spawn
>   (`LAND_EXTHOST_CHILD` is gone). `MainContext` has 565 methods: all `Relay`
>   (`RELAY_COUNT` 565, `UPSTREAM_COUNT` 0; six authored `Native` bootstrap
>   overrides), with Mountain `-32601`/`Unimplemented` recorded as `Passthrough`
>   and resolved `undefined`. Reverse calls (`webview.*`, `progress.cancel`,
>   `configuration.changed`/`configuration.change`, `$deltaWorkSpaceFolders`,
>   `$activateByEvent`, `$deltaExtensions`, `tree.handleDrag`/`handleDrop`/
>   `releaseDragOperation`, `scm.provideOriginalResource`/`provideHistoryItems`/
>   `provideArtifactGroups`/`provideArtifacts`/`validateInput`,
>   `webview.deserialize`, `ExtHostCustomEditors$onSaveCustomDocument`/
>   `resolveCustomEditor` and `debug.focusStackFrame`) dispatch through
>   `Protocol/Reverse.ts`; `InitData` is read from `LAND_INIT_DATA_FILE` when
>   Mountain supplies it, and the init payload propagates `landConfiguration`
>   (configuration data/keys), workspace folders and extension deltas. The boot
>   handshake has a 30 s timeout and explicit transport error handling.
> - **Grove**: `Rust`/`WASM` extension host (`Wasmtime` sandbox) providing the
>   `extension-host` capability; not a store.
> - **Wind**: `Electron`→`Tauri` compatibility layer; sole owner of
>   `SurfaceTable.ts` / `Module.ts` (`Sky` imports
>   `@codeeditorland/wind/SurfaceTable.js`).
> - **Sky**: 10 shells, one shared `CSP.ts`, `SkyBridge` with 149 `sky://`
>   channels (excluded from CI for now), duplicate-bridge pruning plus a
>   `RegisteredChannels` guard, the full `Services.d.ts` bag with `GetServices`
>   aliases, output-registry wiring, a tree drag/drop controller,
>   `Workbench/Boot.ts` lifecycle and bundled `RouteShell` variants.
> - **Water**: emits Mountain `Configuration/Generated` and the Wind
>   `SurfaceTable`.
> - **Mountain `Track` and `EffectClaims`**: 29 effect domains (`MainThread`
>   at index 28, `SCM` at 19, `Authentication` at 27). The generated
>   `Generated/EffectClaims.rs` table has 649 rows: 635 `Exact` plus 14
>   `Prefix`/`Suffix`/`Gate` rows. `MainThread` owns 380 claims; all 565
>   `MainThread` methods are covered (39 explicit `GenericRequest` routes plus
>   526 `Track`-claimed). `LanguageFeatures::REGISTRATION` has 37 rows and
>   `MAIN_REGISTRATION` 35 rows. `FeatureSurface` maps 32 provider variants
>   (including the added `DocumentRangeSemanticTokens`, `NewSymbolNames` and
>   `StructuralDiff`); `Environment/LanguageFeatureProvider` has 7 new provider
>   dispatch paths and 9 new modules.
> - **Overrides**: `Element/Water/Override/Water/Overrides.rs` has 116 rows
>   (108 `Discard` / 8 `Passthrough`), mirrored in
>   `Element/Mountain/Configuration/Override/Surfaces.rs`. Override rows win
>   over generated rows. `Configuration/Source/Tile.rs` has 10 manual tiles
>   (5 new: `commands/getCommands`, `window/showWarningMessage`,
>   `window/showErrorMessage`, `workspace/applyEdit`, `workspace/saveAll`).
>   `Configuration/Generated/Surfaces.rs` remains 402 rows (28 `Native` / 374
>   `Passthrough`) until `Water Emit` regenerates it; after the override table
>   is applied, 79 `VSCodeAPI` surfaces remain `Passthrough`.
> - **Maintain**: `Rust` CLI verbs; no `.sh` scripts except each Element's
>   `prepublishOnly.sh`.
> - **Telemetry**: `OTLP`-only, dev opt-in. `PostHog` is decommissioned - any
>   `PostHog*` variables or mentions below are historical and inert.
> - **Vine** gRPC: loopback + token + optional TLS. **Builds**: single-Variant,
>   `Maintain Build --Variant <name>`.
>
> **Fidelity:** Water is the accurate generation pipeline (probes -> Tiles ->
> exported representations). The manual method currently used - reading VS Code
> source and porting it by hand while implementing Land - is the faithful
> method; it is not less faithful than Water.

Authoritative map of every top-level `vscode.*` API surface and its
implementation split across `Sky` (workbench renderer), `Cocoon` (extension-host
`Node.js` sidecar), and `Mountain` (`Rust` backend). Drives the `dual-track`
strategy:

- `Track A - Stock-Node`:
    - `Cocoon` loads stock `VS Code` `extHost*.ts` sources unchanged.
    - The workbench's `mainThread*.ts` runs inside `Sky` (already the case -
      `Sky` ships the patched `vs/workbench` bundle).
    - `ExtHostContext` / `MainContext` `RPC` glue is provided by `Cocoon`'s shim
      alongside stock `extHost` code.
    - Yields **maximum compatibility** from day one for any API the stock
      implementation handles in-process.
- `Track B - Rust-native`:
    - `Mountain` owns the backend.
    - `Cocoon`'s `vscode` shim sends `gRPC` to `Mountain`, which does the work
      natively: filesystem, process, terminal, search, `git`.
    - Faster and safer than bouncing through `Node.js` for I/O-heavy APIs.

The two tracks are **not mutually exclusive**. Key points:

- Most APIs live on `Track A` by default (stock compat guaranteed).
- Individual operations are promoted to `Track B` when a measured benefit
  exists.
- The historical per-namespace `<Namespace>Route.ts` tier router and
  `ROUTING.md` are gone; routing is now the generated `MainContext` table plus
  `Relay.ts` shape-aware normalization and Mountain's `Track`/`GenericRequest`
  dispatch.

## Dual-track routing 🗺️

```mermaid
sequenceDiagram
    participant Ext as Extension
    participant Ck as Cocoon shim
    participant Rt as Tier router
    participant Mt as Mountain
    participant Sk as Sky
    participant Wb as Workbench services

    Ext->>Ck: vscode API call
    Ck->>Rt: resolve route per operation
    alt Track A - stock-Node
        Rt->>Ck: lift stock extHost*.ts unchanged
        Ck->>Sk: RPCProtocol proxy via Mountain relay
        Sk->>Wb: mainThread handler
        Wb-->>Sk: result
        Sk-->>Ck: RPC result
    else Track B - Rust-native
        Rt->>Mt: gRPC request via Vine.proto
        Mt->>Mt: native filesystem / process / terminal / search / git
        Mt-->>Ck: gRPC response
    else Track C - Cocoon-bespoke
        Rt->>Ck: hand-rolled shim
        Ck-->>Ext: result
    else Track S - Sky-direct
        Rt->>Sk: accessor via __CEL_SERVICES__
        Sk->>Wb: native workbench service
        Wb-->>Sk: result
        Sk-->>Ext: result
    end
    Ck-->>Ext: resolved result
```

---

## Legend 📋

| Track | Meaning                                                             |
| ----- | ------------------------------------------------------------------- |
| `A`   | `Stock-Node` - lift unchanged `extHost*.ts` into `Cocoon`           |
| `B`   | `Rust-native` - `Mountain` owns backend, `gRPC` from `Cocoon`       |
| `C`   | `Cocoon-bespoke` - hand-rolled `TypeScript` in `Land` (last resort) |
| `S`   | `Sky-direct` - call via `__CEL_SERVICES__.*` workbench accessor     |

Status symbols:

| Status        | Meaning                                                                                 |
| ------------- | --------------------------------------------------------------------------------------- |
| Working       | Working end-to-end (activation + feature render path confirmed)                         |
| Partial       | Partial - `RPC` wired but UI render gap, or missing sub-method                          |
| Stubbed       | Stubbed / dropped-on-floor - registration accepted, no effect                           |
| Not attempted | Not yet attempted                                                                       |
| Stock lift    | Historical pure-function lift; no bespoke `StockLift.ts` step remains in `Cocoon`      |

---

## Coverage summary (2026-06) 📊

| Namespace group   | Coverage | Low-Level | Coverage |
| ----------------- | -------- | --------- | -------- |
| Overall weighted  | ~88%     | Working   | Working  |
| `TextEditor`      | ~95%     | Working   | Working  |
| `Workspace`       | ~96%     | Working   | Working  |
| `Window` + `SCM`  | ~95%     | Working   | Working  |
| `LSP` / Language  | ~95%     | Working   | Working  |
| `Debug` + `Tasks` | ~25%     | Working   | Working  |

> The percentages above are historical estimates from 2026-06; the per-operation
> status in section 1 and the gap register in section 6 are authoritative.

---

## 1. Top-level namespaces 🗺️

### `vscode.commands` 💻

| Operation                   | Primary | Status  | Stock file           | `Mountain`         | `Sky`                                              |
| --------------------------- | ------- | ------- | -------------------- | ------------------ | -------------------------------------------------- |
| `registerCommand`           | `A+S`   | Working | `extHostCommands.ts` | `commands` channel | `__CEL_SERVICES__.CommandRegistry.registerCommand` |
| `registerTextEditorCommand` | `A`     | Working | `extHostCommands.ts` | -                  | -                                                  |
| `executeCommand`            | `A+S`   | Working | `extHostCommands.ts` | `commands:execute` | `__CEL_SERVICES__.Commands.executeCommand`         |
| `getCommands`               | `A`     | Working | `extHostCommands.ts` | -                  | -                                                  |

### `vscode.window` - Editors 🧩

| Operation                     | Primary | Status  | Stock file                                               | `Mountain`                           | `Sky`                                    |
| ----------------------------- | ------- | ------- | -------------------------------------------------------- | ------------------------------------ | ---------------------------------------- |
| `activeTextEditor`            | `A`     | Working | `extHostTextEditor.ts`                                   | -                                    | `IEditorService.activeTextEditorControl` |
| `visibleTextEditors`          | `A`     | Working | `extHostTextEditors.ts`                                  | -                                    | -                                        |
| `showTextDocument`            | `A`     | Working | `extHostDocuments.ts` -> `sky://window/showTextDocument` | `sky://window/showTextDocument` emit | `vscode.open` command dispatch           |
| `onDidChangeActiveTextEditor` | `A`     | Working | event from `mainThread`                                  | -                                    | -                                        |

### `vscode.window` - Surfaces (TreeView, StatusBar, Webview, Terminal) 🧩

| Operation                                                            | Primary      | Status  | Stock file                    | `Mountain`                                                                                                                                                          | `Sky`                                                                                                                                                                                         |
| -------------------------------------------------------------------- | ------------ | ------- | ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `createStatusBarItem`                                                | `S` (native) | Working | `extHostStatusBar.ts`         | `sky://statusbar/{update,dispose,set-entry}`                                                                                                                        | `__CEL_SERVICES__.Statusbar.addEntry`                                                                                                                                                         |
| `setStatusBarMessage`                                                | `S`          | Working | `extHostStatusBar.ts`         | `sky://statusbar/set-message`                                                                                                                                       | `CustomEvent` fan-out                                                                                                                                                                         |
| `createTreeView`                                                     | `A+S`        | Working | `extHostTreeViews.ts`         | `tree.register` + `tree:getChildren` + `sky://tree-view/{create,dispose,refresh}`                                                                                   | `__CEL_SERVICES__.TreeViewByViewId(id).dataProvider` attach from `cel:tree-view:create`                                                                                                       |
| `registerTreeDataProvider`                                           | `A+S`        | Working | `extHostTreeViews.ts`         | `$provideTreeChildren` `gRPC` -> `Cocoon`                                                                                                                           | `dataProvider` attached to native `ITreeView`                                                                                                                                                 |
| `createWebviewPanel`                                                 | `A`          | Working | `extHostWebviewPanels.ts`     | `$webview:create` -> `createWebviewPanel` (`Track/Webview`); `webview.setHtml` / `setOptions` / `postMessage`; `webview:findInFrame` (`Webview.rs`)                 | `InstallWebView` opens a workbench webview via `WebviewPanels.openWebview` (placeholder fallback); reverse `webview.message` / `webview.dispose` / `webview.viewState`                        |
| `registerWebviewViewProvider`                                        | `A`          | Working | `extHostWebviewView.ts`       | `webview.registerView` / `unregisterView` / `updateView`; `$resolveWebviewView` reverse request (`cocoon:request`)                                                  | `InstallWebView` registers a `WebviewViews.register` resolver; `webview.resolveView`, `webview.viewState`, `webview.setHtml`                                                                  |
| `registerCustomEditorProvider`                                       | `A`          | Partial | `extHostCustomEditors.ts`     | `registerCustomEditorProvider` / `$resolveCustomEditor` (`Track/Webview`, `Environment/CustomEditorProvider`); `$onSaveCustomDocument` save notification            | `InstallWebView` registers capabilities via `CustomEditor.registerCustomEditorCapabilities` and `EditorResolver.registerEditor`; content rendering still depends on the ext-host resolve path |
| `createTerminal`                                                     | `B`          | Working | -                             | `terminal:create` / `PTY` via `portable-pty`; `$acceptTerminalOpened` `gRPC`                                                                                        | workbench terminal panel                                                                                                                                                                      |
| `onDidOpen/CloseTerminal`                                            | `B`          | Working | -                             | `$acceptTerminalOpened` / `$acceptTerminalClosed` `gRPC` -> `window.didOpenTerminal` / `window.didCloseTerminal` Emitter                                            | -                                                                                                                                                                                             |
| `onDidStartTerminalShellExecution`                                   | `B`          | Working | -                             | `localPty:shellExecutionStart` (OSC 633 C) -> `$acceptTerminalShellExecutionStart` `gRPC`                                                                           | workbench terminal                                                                                                                                                                            |
| `onDidEndTerminalShellExecution`                                     | `B`          | Working | -                             | `localPty:shellExecutionEnd` (OSC 633 D) -> `$acceptTerminalShellExecutionEnd` `gRPC`                                                                               | -                                                                                                                                                                                             |
| `onDidExecuteTerminalCommand`                                        | `B`          | Working | -                             | `localPty:shellExecutionEnd` also fans to `$acceptExecutedTerminalCommand` `gRPC`                                                                                   | -                                                                                                                                                                                             |
| `createOutputChannel`                                                | `S`          | Working | `extHostOutput.ts`            | `sky://output/{create,append,clear,dispose}`                                                                                                                        | local mirror + workbench output panel                                                                                                                                                         |
| `showInformationMessage` / `showWarningMessage` / `showErrorMessage` | `A`          | Working | `extHostMessageService.ts`    | `sky://ui/show-message-request` + `ResolveUIRequest`                                                                                                                | `DOM` toast fallback                                                                                                                                                                          |
| `showQuickPick` / `createQuickPick`                                  | `A`          | Working | `extHostQuickOpen.ts`         | `UserInterface.ShowQuickPick` / `showQuickPick` -> `sky://quickpick/show` + `ResolveUIRequest`; `quickInput:showQuickPick`                                          | `InstallUIRequests` answers via `__CEL_SERVICES__.QuickInput.createQuickPick` (DOM fallback); Wind shim answers `quickInput:*`                                                                |
| `showInputBox`                                                       | `A`          | Working | `extHostQuickOpen.ts`         | `UserInterface.ShowInputBox` / `showInputBox` -> `sky://input-box/show` + `ResolveUIRequest`; `quickInput:showInputBox`                                             | `InstallUIRequests` answers via `__CEL_SERVICES__.QuickInput.createInputBox` (`window.prompt` fallback)                                                                                       |
| `showOpenDialog` / `showSaveDialog`                                  | `B`          | Working | `extHostDialogs.ts`           | `nativeHost:showOpenDialog` / `showSaveDialog` (`Tauri`)                                                                                                            | -                                                                                                                                                                                             |
| `showWorkspaceFolderPick`                                            | `A`          | Working | `extHostDialogs.ts`           | native `_workbench.pickWorkspaceFolder` in `Command/Bootstrap.rs` (reads workspace folders, `sky://quickpick/show`, returns `{ uri, name, index }`)                 | workbench quick-pick through `ResolveUIRequest`                                                                                                                                               |
| `withProgress`                                                       | `A+S`        | Working | `extHostProgress.ts`          | `startProgress` / `progressReport` / `progressEnd` and `withProgress` -> `sky://progress/*`; reverse `progress.cancel` -> `ExtHostProgress.$acceptProgressCanceled` | `__CEL_SERVICES__.Progress` / `Bridge/Progress` (cancellable)                                                                                                                                 |
| `registerFileDecorationProvider`                                     | `A`          | Partial | `extHostDecorations.ts`       | `registerDecorationProvider` acknowledged (`Providers::Acknowledge`); `$onDidChange` acknowledged (`DecorationsChanged`); `decorations:*` UI handlers exist         | `$provideFileDecoration` reverse path into `ExtHostDecorations` is not mapped in `Protocol/Reverse.ts`; `IDecorationsService` exposure is dormant in `SkyBridge`                              |
| `registerUriHandler`                                                 | `A`          | Partial | `extHostUrls.ts`              | `registerUriHandler` / `unregisterUriHandler` acknowledged (`Providers::Acknowledge`); `$createAppUri` relayed                                                      | `$handleUri` dispatch into `ExtHostUrls` is not mapped in `Protocol/Reverse.ts`                                                                                                               |
| `onDidChangeWindowState`                                             | `A`          | Working | `extHostWindow.ts`            | -                                                                                                                                                                   | -                                                                                                                                                                                             |
| `showNotebookDocument`                                               | `A`          | Partial | `extHostNotebookDocuments.ts` | `tryShowNotebookDocument` emits `sky://editor/openDocument`; `tryCreateNotebook` / `tryOpenNotebook` / `trySaveNotebook` handled (`Track/MainThread`)               | notebook editor/kernel state has no backend; `MainThreadNotebookKernelsShape.postMessage` answers `false`                                                                                     |

### `vscode.workspace` 🧩

| Operation                                                                                                 | Primary | Status  | Stock file                           | `Mountain`                                                                                                                                                                               | `Sky`                                        |
| --------------------------------------------------------------------------------------------------------- | ------- | ------- | ------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------- |
| `workspaceFolders`                                                                                        | `A`     | Working | `extHostWorkspace.ts`                | seeded via `InitializationData.FoldersWire`                                                                                                                                              | -                                            |
| `onDidChangeWorkspaceFolders`                                                                             | `A`     | Working | `extHostWorkspace.ts`                | `sky://workspace/foldersChanged`                                                                                                                                                         | -                                            |
| `getWorkspaceFolder`                                                                                      | `A+B`   | Working | `extHostWorkspace.ts`                | -                                                                                                                                                                                        | -                                            |
| `textDocuments`                                                                                           | `A`     | Working | `extHostDocuments.ts`                | `sky://lifecycle/synchronizeDocuments`                                                                                                                                                   | -                                            |
| `openTextDocument`                                                                                        | `A+B`   | Working | `extHostDocuments.ts`                | `file:read` `gRPC`                                                                                                                                                                       | -                                            |
| `onDidOpen/Close/SaveTextDocument`                                                                        | `A`     | Working | `extHostDocuments.ts`                | -                                                                                                                                                                                        | -                                            |
| `onWillSaveTextDocument`                                                                                  | `A`     | Partial | `extHostDocumentSaveParticipant.ts`  | `$participateInSave` `gRPC`                                                                                                                                                              | -                                            |
| `applyEdit`                                                                                               | `A+S`   | Partial | `extHostBulkEdits.ts`                | `sky://workspace/applyEdit` + `ResolveUIRequest`                                                                                                                                         | `workbench.action.applyThemeFromFile` (stub) |
| `save` / `saveAs`                                                                                         | `A+B`   | Working | `extHostDocuments.ts`                | `Workspace.Save` -> `sky://workspace/save` (fires `document.willSave`, then `$acceptModelSaved`); `Workspace.SaveAs` -> `sky://workspace/saveAs`; `saveAll` -> `sky://workspace/saveAll` | Sky workbench save handlers                  |
| `fs.readFile` / `writeFile` / `stat` / `readDirectory` / `createDirectory` / `delete` / `rename` / `copy` | `B`     | Working | `extHostFileSystemConsumer.ts`       | `file:*` `gRPC`                                                                                                                                                                          | -                                            |
| `fs.isWritableFileSystem`                                                                                 | `A`     | Working | -                                    | -                                                                                                                                                                                        | -                                            |
| `registerFileSystemProvider`                                                                              | `A`     | Partial | `extHostFileSystem.ts`               | `registerFileSystemProvider` / `unregisterProvider` acknowledged (`Providers::Acknowledge`); provider registry lives in the ext host; `fs.*` relayed to Mountain                         | -                                            |
| `createFileSystemWatcher`                                                                                 | `B`     | Partial | `extHostFileSystemEventService.ts`   | `notify` watcher in `Environment/FileWatcherProvider.rs`; `watch` / `unwatch` relayed to `Track/FileWatcher`; `$fileWatcher:event` emitted to Cocoon                                     | -                                            |
| `findFiles`                                                                                               | `B`     | Working | `extHostSearch.ts`                   | `search:findFiles` (`globset`)                                                                                                                                                           | new `ISearchResultProvider`                  |
| `findTextInFiles`                                                                                         | `B`     | Working | `extHostSearch.ts`                   | `search:findInFiles`                                                                                                                                                                     | new provider                                 |
| `registerTextDocumentContentProvider`                                                                     | `A`     | Partial | `extHostDocumentContentProviders.ts` | `register_text_document_content_provider` notif-drop covered                                                                                                                             | -                                            |
| `getConfiguration` / `onDidChangeConfiguration`                                                           | `A+B`   | Working | `extHostConfiguration.ts`            | `Configuration` cache                                                                                                                                                                    | `IConfigurationService`                      |
| `registerTaskProvider`                                                                                    | `A`     | Partial | `extHostTask.ts`                     | `registerTaskProvider` / `unregisterTaskProvider` acknowledged (`Providers::Acknowledge`)                                                                                                | -                                            |

### `vscode.languages` 🧩

| Operation                                | Primary         | Status  | Stock file                   | `Mountain`                                                                                                                      | `Sky`                                                            |
| ---------------------------------------- | --------------- | ------- | ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| `registerCompletionItemProvider`         | `A`             | Partial | `extHostLanguageFeatures.ts` | `register_completion_item_provider` + `GetCompletions` `gRPC`                                                                   | -                                                                |
| `registerHoverProvider`                  | `A`             | Partial | same                         | `register_hover_provider` + `GetHoverAtPosition` `gRPC`                                                                         | -                                                                |
| `registerDefinitionProvider`             | `A`             | Partial | same                         | `register_definition_provider` + `GetDefinition` `gRPC`                                                                         | -                                                                |
| `registerReferenceProvider`              | `A`             | Partial | same                         | `register_reference_provider` + `GetReferences` `gRPC`                                                                          | -                                                                |
| `registerDocumentSymbolProvider`         | `A`             | Partial | same                         | `GetDocumentSymbols` `gRPC`                                                                                                     | -                                                                |
| `registerCodeActionsProvider`            | `A`             | Partial | same                         | `register_code_actions_provider`                                                                                                | -                                                                |
| `registerCodeLensProvider`               | `A`             | Partial | same                         | `register_code_lens_provider`                                                                                                   | -                                                                |
| `registerDocumentFormattingEditProvider` | `A`             | Partial | same                         | `register_document_formatting_provider`                                                                                         | -                                                                |
| `registerRenameProvider`                 | `A`             | Partial | same                         | `register_rename_provider`                                                                                                      | -                                                                |
| `registerInlayHintsProvider`             | `A`             | Partial | same                         | `register_inlay_hints_provider`                                                                                                 | -                                                                |
| `registerFoldingRangeProvider`           | `A`             | Partial | same                         | `register_folding_range_provider`                                                                                               | -                                                                |
| `registerSemanticTokensProvider`         | `A`             | Partial | same                         | `register_semantic_tokens_provider`                                                                                             | -                                                                |
| `registerSignatureHelpProvider`          | `A`             | Partial | same                         | `register_signature_help_provider`                                                                                              | -                                                                |
| `registerInlineCompletionItemProvider`   | `A+B`           | Partial | same                         | `register_inline_completion_item_provider` + `language:provideInlineCompletions` `IPC` -> `ProvideInlineCompletionItems` `gRPC` | `ILanguageFeaturesService.inlineCompletionsProvider.register(*)` |
| `setTextDocumentLanguage`                | `A+S`           | Working | `extHostLanguages.ts`        | `sky://languages/setDocumentLanguage`                                                                                           | `Monaco` language setter                                         |
| `setLanguageConfiguration`               | `A+S`           | Working | `extHostLanguages.ts`        | `sky://language/configure`                                                                                                      | -                                                                |
| `createDiagnosticCollection`             | `A+S`           | Working | `extHostDiagnostics.ts`      | `sky://diagnostics/changed`                                                                                                     | workbench diagnostics                                            |
| `match`                                  | Stock lift pure | Working | `StockLift`                  | -                                                                                                                               | -                                                                |

### `vscode.debug` 🐛

| Operation                                         | Primary | Status        | Stock file               | `Mountain`                                                                                                                                                                                                                                                                                                                                                            | `Sky`                                                            |
| ------------------------------------------------- | ------- | ------------- | ------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------- |
| `registerDebugConfigurationProvider`              | `A`     | Partial       | `extHostDebugService.ts` | `registerDebugConfigurationProvider` / `unregisterDebugConfigurationProvider` acknowledged by the `MainThread` fallback; `DebugProvider::StartDebugging` calls `$resolveDebugConfiguration` reverse-RPC                                                                                                                                                               | -                                                                |
| `registerDebugAdapterDescriptorFactory`           | `A`     | Partial       | same                     | `registerDebugAdapterDescriptorFactory` acknowledged; `StartDebugging` calls `$createDebugAdapterDescriptor` reverse-RPC                                                                                                                                                                                                                                              | -                                                                |
| `registerDebugAdapterTrackerFactory`              | `A`     | Partial       | same                     | acknowledged by the `MainThread` fallback                                                                                                                                                                                                                                                                                                                             | -                                                                |
| `startDebugging`                                  | `A+B`   | Partial       | same                     | `Debug.Start` -> `DebugProvider::StartDebugging` spawns/connects `executable`, `server`, `pipeServer` adapters (`SpawnExecutableAdapter.rs`, `ConnectServerAdapter.rs`) and emits `sky://debug/sessionStart`; reverse-RPC `$resolveDebugConfiguration` / `$createDebugAdapterDescriptor` and `$onDidStartDebugSession` are not mapped in Cocoon `Protocol/Reverse.ts` | `Bridge/InstallDebug` relays `sky://debug/*`                     |
| `activeDebugSession` / `onDidStart/ChangeSession` | `A`     | Partial       | same                     | live getter `__activeDebugSession`; `debug.didStartSession` / `debug.didChangeActiveSession` Emitter events; `debug:getSessions` forwards to Cocoon                                                                                                                                                                                                                   | -                                                                |
| `addBreakpoints` / `removeBreakpoints`            | `A+S`   | Partial       | same                     | `debug:addBreakpoints` / `debug:removeBreakpoints` (`WindServiceHandlers/Debug.rs`) update state and emit `sky://debug/breakpointsChanged`, then forward to Cocoon                                                                                                                                                                                                    | `sky://debug/addBreakpoints` -> `IDebugService.addBreakpoints()` |
| `activeStackItem`                                 | `A`     | Not attempted | same                     | requires Mountain debug focus -> Cocoon `$acceptStackFrameFocus` (ExtHostDebugServiceShape)                                                                                                                                                                                                                                                                           | -                                                                |

### `vscode.tasks` 🧩

| Operation                                            | Primary | Status  | Stock file       | `Mountain`                                                                                                                                                                                                                                                                                                                                                                            | `Sky` |
| ---------------------------------------------------- | ------- | ------- | ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----- |
| `registerTaskProvider`                               | `A`     | Partial | `extHostTask.ts` | `registerTaskProvider` / `unregisterTaskProvider` acknowledged (`Providers::Acknowledge`)                                                                                                                                                                                                                                                                                             | -     |
| `fetchTasks`                                         | `A`     | Partial | same             | `Task.Fetch` -> `Mountain` round-trip to `ExtHostTaskService.fetchTasks` (no native task catalogue)                                                                                                                                                                                                                                                                                   | -     |
| `executeTask`                                        | `A+B`   | Working | same             | `Task.Execute` runs `shell` / `process` tasks locally in Mountain (`tokio::process::Command`), streams stdout/stderr to an output channel, notifies Cocoon `$onDidStartTask` / `$onDidStartTaskProcess` / `$onDidEndTaskProcess` / `$onDidEndTask`, emits `sky://task/completed`; extension-provided/custom tasks fall back to the Cocoon proxy; `Task.Terminate` kills the local pid | -     |
| `taskExecutions` / `onDidStartTask` / `onDidEndTask` | `A`     | Partial | same             | live `Executions` Map; `task.didStart` / `task.didEnd` / `task.didStartProcess` / `task.didEndProcess` Emitter events                                                                                                                                                                                                                                                                 | -     |

### `vscode.scm` 🌿

| Operation                       | Primary | Status  | Stock file                               | `Mountain`                                                                                                                                                                                       | `Sky`                                                                                                                                                                                                                  |
| ------------------------------- | ------- | ------- | ---------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `createSourceControl`           | `A+S`   | Working | `extHostSCM.ts`                          | `$scm:*` relayed to `Track/SCM`; `register_scm_provider` + `sky://scm/register`, `registerGroup`, `unregister`, `updateGroup`, `provider/changed` and the round-trip `sky://scm/command` channel | `SkyBridge` `InstallSCM` registers a shim `ISCMProvider` with the live `ISCMService` (`SCM.registerSCMProvider`) when `__CEL_SERVICES__.SCM` is exposed; keeps groups/resources in sync and answers `ResolveUIRequest` |
| `inputBox.value` read/write     | `A`     | Partial | `extHostSCM.ts`                          | round-trip via `ResolveUIRequest`; `sky://scm/command` `setInputBoxValue` / `setInputBoxPlaceholder` handled by the shim                                                                         | -                                                                                                                                                                                                                      |
| `$gitExec` (built-in `git` ext) | `B`     | Working | `git/out/model.js` -> `localGit` channel | `localGit:exec` via `HandleExec.rs`; `git:clone/pull/checkout/revParse/fetch/revListCount/cancel/isAvailable` in `Git/` handlers                                                                 | -                                                                                                                                                                                                                      |

### `vscode.env` ⚙️

| Operation                                                                    | Primary | Status                     | Stock file            | `Mountain`                                                                                                                                                                                                                    | `Sky` |
| ---------------------------------------------------------------------------- | ------- | -------------------------- | --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----- |
| `appName` / `appRoot` / `uriScheme` / `language` / `machineId` / `sessionId` | `A`     | Working                    | `extHost.api.impl.ts` | `appName` / `appRoot` / `appUriScheme` / `appLanguage` seeded in `InitData.environment`; `machineId` / `sessionId` in `InitData.telemetryInfo`                                                                                | -     |
| `shell` / `isNewAppInstall`                                                  | `A`     | Not attempted              | same                  | `InitData.environment` does not seed `shell` or `isNewAppInstall` (synthesized defaults; `LAND_INIT_DATA_FILE` may supply them)                                                                                               | -     |
| `isAppPortable`                                                              | `A`     | Not attempted              | same                  | requires `initData.environment.isPortable` in Cocoon `Protocol/InitData.ts` (currently unset)                                                                                                                                 | -     |
| `clipboard.readText` / `writeText`                                           | `B`     | Working                    | `extHostClipboard.ts` | `nativeHost:readClipboard` / `writeClipboard` via `Tauri`                                                                                                                                                                     | -     |
| `openExternal`                                                               | `B`     | Working                    | `extHostWindow.ts`    | `native:openExternal` via `Tauri` `shell.open`                                                                                                                                                                                | -     |
| `asExternalUri`                                                              | `A`     | Working                    | same                  | `asExternalUri` / `MainThreadWindowShape.asExternalUri` -> `Providers::AsExternalUri` (`RPC/CocoonService/GenericRequest/Providers/AsExternalUri.rs`); `env:asExternalUri` / `env:resolveExternalUri` also in `DispatchMatch` | -     |
| `remoteName` / `remoteAuthority`                                             | `A`     | Working (always undefined) | `extHostWorkspace.ts` | -                                                                                                                                                                                                                             | -     |

> **Extension secrets:**
>
> - `context.secrets.get/store/delete` are backed by `encryption:encrypt` /
>   `encryption:decrypt` `IPC`.
> - Cipher: `AES-256-GCM`.
> - Key: machine-stable, derived as `SHA-256` of the machine `UUID`.
> - Handlers live in
>   `Element/Mountain/Source/IPC/WindServiceHandlers/Encryption/`.

### `vscode.extensions` 🧩

| Operation          | Primary | Status  | Stock file            | `Mountain`                | `Sky` |
| ------------------ | ------- | ------- | --------------------- | ------------------------- | ----- |
| `getExtension(id)` | `A`     | Working | `extHost.api.impl.ts` | `extensions:get`          | -     |
| `all`              | `A`     | Working | same                  | `extensions:getInstalled` | -     |
| `onDidChange`      | `A`     | Working | same                  | `$deltaExtensions` `gRPC` | -     |

### `vscode.authentication` 🔐

| Operation                        | Primary | Status  | Stock file                 | `Mountain`                         | `Sky` |
| -------------------------------- | ------- | ------- | -------------------------- | ---------------------------------- | ----- |
| `registerAuthenticationProvider` | `A`     | Partial | `extHostAuthentication.ts` | `register_authentication_provider` | -     |
| `getSession`                     | `A`     | Partial | same                       | `$getSession` `gRPC`               | -     |
| `getAccounts`                    | `A`     | Partial | same                       | -                                  | -     |

### `vscode.notebooks` 📖

| Operation                                   | Primary | Status  | Stock file                  | `Mountain`                                                                                                                                                                                        | `Sky` |
| ------------------------------------------- | ------- | ------- | --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----- |
| `createNotebookController`                  | `A`     | Partial | `extHostNotebookKernels.ts` | `addKernel` / `removeKernel` / `updateKernel` / `addKernelDetectionTask` and execution methods acknowledged by the `MainThread` fallback; no notebook-kernel backend                              | -     |
| `registerNotebookCellStatusBarItemProvider` | `A`     | Partial | -                           | `registerNotebookCellStatusBarItemProvider` acknowledged by the `MainThread` fallback                                                                                                             | -     |
| `registerNotebookSerializer`                | `A`     | Partial | `extHostNotebook.ts`        | `registerNotebookSerializer` / `unregisterNotebookSerializer` acknowledged; `tryCreateNotebook` / `tryOpenNotebook` / `trySaveNotebook` / `tryShowNotebookDocument` handled in `Track/MainThread` | -     |

### `vscode.tests` 🧪

| Operation                     | Primary | Status  | Stock file          | `Mountain`                                                                                                                                                             | `Sky`                                                                                                                  |
| ----------------------------- | ------- | ------- | ------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `createTestController`        | `A`     | Partial | `extHostTesting.ts` | `sky://tests/registered` emit; `registerTestController` / `updateController` / `unregisterTestController` acknowledged; `runTests` mints a run id (`Track/MainThread`) | `Bridge/InstallTests` registers a display-only `ITestController` adapter with `ITestService`                           |
| `Run profile` / `run request` | `A`     | Partial | same                | test run lifecycle notifications acknowledged / empty typed results; no Mountain test execution backend                                                                | `InstallTests` relays `sky://tests/{controller-created,run-started,run-ended,result}` and `sky://test/*` as DOM events |

### `vscode.chat` / `vscode.lm` 💬

| Operation                           | Primary | Status  | Stock file                 | `Mountain`                                                                                                                                                     | `Sky` |
| ----------------------------------- | ------- | ------- | -------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----- |
| `createChatParticipant`             | `A`     | Partial | `extHostChatAgents2.ts`    | chat registrations/events acknowledged by the `MainThread` fallback; no chat backend                                                                           | -     |
| `registerLanguageModelChatProvider` | `A`     | Partial | `extHostLanguageModels.ts` | `registerLanguageModelProvider` / `onLMProviderChange` / `cancelLanguageModelChatRequest` / `tryStartChatRequest` handled with typed results; no model backend | -     |
| `selectChatModels`                  | `A`     | Partial | same                       | returns `[]` (`Track/MainThread`); no model backend                                                                                                            | -     |

### `vscode.l10n` 🌐

| Operation         | Primary         | Status  | Stock file                                | `Mountain`                       | `Sky` |
| ----------------- | --------------- | ------- | ----------------------------------------- | -------------------------------- | ----- |
| `t(message, ...)` | Stock lift pure | Working | `StockLift`-able `vs/base/common/l10n.ts` | -                                | -     |
| `bundle` / `uri`  | `A`             | Working | `extHostLocalizationService.ts`           | `NLS` bundle loaded at scan time | -     |

### `vscode.comments` 💬

| Operation                 | Primary | Status  | Stock file           | `Mountain`                                                              | `Sky` |
| ------------------------- | ------- | ------- | -------------------- | ----------------------------------------------------------------------- | ----- |
| `createCommentController` | `A`     | Partial | `extHostComments.ts` | in-process thread store in `Comments/Namespace.ts`; no UI rendering yet | -     |

---

## 2. Domain-grouped preferred-primary matrix 🗺️

Grouped to highlight where `Rust` wins vs where `Stock-Node` wins.

### `Rust`-native primary (`Track B` wins) ⚡

High I/O, process, or syscall-bound operations where `Node.js` adds latency and
the stock code ultimately bridges to the same native syscall anyway:

- `File system` - `workspace.fs.*`, scanner reads. `Mountain` owns `File::*` via
  `tokio`; gives zero-copy, sandbox gating, and transparent scheme resolution.
  Stock `extHostFileSystemConsumer.ts` would just marshal `JSON` over `IPC` to
  do the same syscall.
- `Find files / text search` - `workspace.findFiles` / `findTextInFiles`.
  `Mountain`'s `globset` + walk is measured faster than `Node.js`'s `glob`
  package; migrating to the `ripgrep` crate is the next perf tier.
- `Terminal PTY` - already `Mountain`-owned via `portable-pty`. Stock
  `extHostTerminalService.ts` is a shim that forwards to a native `PTY`
  regardless; `Land` cuts out the middle hop.
- `Git subprocess` - the built-in `git` extension's `$gitExec` call pattern.
  `Mountain` spawns `git` as a child process and returns raw stdout. Status:
  landed.
- `File watch` - `createFileSystemWatcher`. `Mountain`'s `FileWatcherProvider`
  uses the `notify` crate and relays `watch`/`unwatch` through `Track/FileWatcher`;
  remaining gap is the `$fileWatcher:event` reverse notification into Cocoon's
  `Protocol/Reverse.ts` table.
- `Native dialogs / clipboard / openExternal` - `Tauri` already covers these. No
  `Node.js` alternative in an `Electron`-less build anyway.
- `Process spawn for debug adapters / task exec` - landed with limits:
  `DebugProvider` spawns/connects `executable`, `server` and `pipeServer`
  adapters, and `Task.Execute` spawns `shell`/`process` tasks via
  `tokio::process`; extension-provided adapters/tasks fall back to the Cocoon
  proxy.

### `Node.js`-stock primary (`Track A` wins) 📋

State-heavy or coordination-heavy APIs where stock `VS Code` already handles
nuance (revision history, undo merge, decoration overlay, language feature
merge, cancellation token propagation) that would need re-implementation.
Lifting the stock file unchanged is cheaper than maintaining an original `Rust`
backend:

- `Command registry` - `extHostCommands.ts` already does arg validation,
  contributed-command routing, cancellation. `Sky` calls the real
  `ICommandService`; `Cocoon` mirrors through stock.
- `Language features` - `extHostLanguageFeatures.ts` manages provider
  registries, merges results from multiple providers, caches. A `Rust` rewrite
  would take months; the `gRPC` path just proxies, which is cheap.
- `Editor / document / selection` - `extHostDocuments.ts`,
  `extHostTextEditor.ts` - source-of-truth for dirty state, encoding, `EOL`,
  versions. Must live in the extension host where edits originate.
- `Configuration` - `extHostConfiguration.ts` with scope resolution, override
  patterns, deprecation chains. Reuse stock.
- `Messages / dialogs / quick-input` - `extHostMessageService.ts`,
  `extHostQuickOpen.ts`. The UI is `Sky`'s, but the request/response
  serialisation is stock.
- `Progress` - `extHostProgress.ts` with cancellation, chained progress
  reporters. Stock.
- `Secrets / storage / memento` - `extHostSecrets.ts`, `extHostStorage.ts` -
  state shapes are `VS Code`-specific; stock lift.
- `Authentication` - complex session lifecycle, provider precedence. Stock.
- `Debug` / `Tasks` - protocol-heavy (`DAP`, task schema). Stock core +
  `Mountain`-owned process spawn for the transport.
- `Webviews` - `extHostWebview.ts` plus `iframe`-in-workbench UI. Stock
  end-to-end; `Sky` hosts the `iframe`.
- `Notebooks` - large surface, tightly coupled to workbench layout manager.
  Stock.
- `Tree views` - `extHostTreeViews.ts` handles visibility, selection, reveal,
  description updates. Stock + `Sky` render.

### Hybrid (per-operation split) 🔀

- `SCM` - `extHostSCM.ts` stock for provider registration and resource-state
  updates, but `git.createSourceControl` needs a round trip to the workbench's
  `ISCMService` (`Sky`-direct) for the viewlet to render; the `git` extension's
  `$gitExec` stays `Mountain`-native.
- `Terminal shell integration` - shell events via `extHost`, `PTY` via
  `Mountain`.
- `FileSystemProvider` - if an extension registers one, `Cocoon` forwards reads
  via `gRPC` to `Mountain` for disk ops; the provider interface itself lives in
  stock.
- `Status bar` - stock `extHostStatusBar.ts` manages entry lifecycle; `Sky`'s
  native `IStatusbarService` renders via `__CEL_SERVICES__.Statusbar` (landed).

---

## 3. `Track A` bring-up plan (full `Stock-Node` compat) 🚀

> **Current state (2026-12):** this plan is historical. `Cocoon` now hosts the
> vanilla `extensionHostProcess.js` in-process with the stock `RPCProtocol`,
> `MainContext` and `ExtHostContext` from `Rest`; the stock `mainThread*`
> classes run inside the `Sky` workbench bundle. Ext-host `MainContext` calls
> are `Relay`ed to `Mountain` (`Vine.CocoonService/ProcessMountainRequest`);
> Mountain/Sky reverse calls reach the ext host through
> `Cocoon/Source/Protocol/Reverse.ts`; `Sky` <-> `Cocoon` `cocoon:notify` /
> `cocoon:request` IPC is dispatched by Mountain's `DispatchMatch`. There is no
> bespoke `<Namespace>.ts` shim or `StockLift.ts` lift step left.

To get a stock `extHost*.ts` file running unchanged inside `Cocoon`, the
following glue must exist (most already does):

1. `ExtHostContext` / `MainContext` `RPC` channels - bidirectional `JSON-RPC`
   between `Cocoon` and `Sky`. Key facts:
    - Today `Cocoon` <-> `Mountain` is `gRPC` (`Vine.proto`).
    - `Sky` <-> `Mountain` is `Tauri` `IPC`.
    - A third lane, `Cocoon` <-> `Sky` direct, would let stock `extHost*.ts`
      talk to `mainThread*.ts` without `Mountain` as a middle hop.
    - Candidates:
        - `Mountain` as relay (works today): `Cocoon` emits `gRPC` notification
          -> `Mountain` re-emits as `sky://` `Tauri` event -> `Sky`'s
          `mainThread` shim receives. Extra hop, but no new transport. Good for
          low-rate registrations; skip for hot paths.
        - `SharedWorker` message port (future): `Sky` creates a
          `MessageChannel`, handshake via `Mountain`, then `Cocoon` <-> `Sky`
          talk directly over the port. Requires `Tauri`'s worker support to
          allow `SharedWorker` in `WKWebView`, which today is blocked by `CSP`;
          tracked as a deferred item.
2. `RPCProtocol` instance in `Cocoon` - stock `extHost.api.impl.ts` calls
   `rpc.getProxy(MainContext.MainThreadX)` to get a proxy. Requirements:
    - `Cocoon` needs to supply a `RPCProtocol` that routes proxy method calls
      down the `Cocoon` <-> `Sky` lane.
    - Bespoke `MountainClientService.ts` in `Cocoon` is the current stand-in.
    - Lifting stock `rpcProtocol.ts` from
      `src/vs/workbench/services/extensions/common/` is the next step.
3. Service identifier registration - stock `MainContext` / `ExtHostContext`
   registries (`src/vs/workbench/api/common/extHost.protocol.ts`) define one
   proxy identifier per `mainThread` and `extHost` class. `Cocoon` can `import`
   this file verbatim once `RPCProtocol` is in place.
4. `IExtHostRpcService` - the `DI` token stock `extHost*.ts` asks for.
   `Cocoon`'s mini-`DI` already exists (`Services/Handler/*Service.ts`); add an
   `extHostRpcService` binding that returns our `RPCProtocol`.
5. `mainThread*.ts` loading in `Sky` - `Sky` already ships the
   `vs/workbench/api/browser/mainThreadX.ts` bundle. What's missing is
   instantiation at workbench startup; stock `VS Code`'s `ExtensionService`
   calls `createExtensionHostManager`, which registers every `mainThread`. `Sky`
   needs to kick off that registration against `Cocoon` as the extension host.

Roadmap (concrete, in dependency order):

1. Lift `rpcProtocol.ts` into `Cocoon` -> export from
   `Cocoon/Source/Services/Handler/VSCodeAPI/StockLift.ts`.
2. Lift `extHost.protocol.ts` unchanged; expose `ExtHostContext` and
   `MainContext` as importable constants.
3. Add `Cocoon` <-> `Sky` `Mountain`-relay lane: pair of `gRPC` notifications
   `cocoonToSky(payload)` + `skyToCocoon(payload)` that `Mountain` just
   forwards. Both sides marshal the stock `MessageType` enum.
4. Instantiate stock `mainThread` classes in `Sky` on `cel:workbench-ready`.
5. Start with low-risk namespaces: `mainThreadCommands.ts` first (command
   registry is the simplest), then `mainThreadStatusBar.ts`, then
   `mainThreadMessageService.ts`. `Sky` renders via the native workbench
   services as before.
6. Once the relay + stock `mainThread` loop is green for commands, migrate the
   remaining namespaces namespace-by-namespace. Each migration is a net removal
   of `Cocoon`'s bespoke `<Namespace>.ts` shim in favour of
   `import { ExtHostX } from '@codeeditorland/output/vs/workbench/api/common/extHostX.js'`.

> **Current status (2026-12):**
>
> - The ext-host protocol is hosted in-process; `MainContext` is all `Relay`
>   (565 methods, 0 `Upstream`) with the six authored `Native` bootstrap
>   replies and `Passthrough` fallback on Mountain `-32601`/`Unimplemented`.
> - The `Mountain`-relay lane (pattern 1) is implemented and in production.
> - `Sky` <-> `Cocoon` calls use `cocoon:notify` / `cocoon:request` IPC,
>   dispatched in `Mountain/.../WindServiceHandlers/DispatchMatch.rs`.
> - `SharedWorker` message port remains deferred pending `Tauri` `WKWebView`
>   `CSP` support.

---

## 4. `Track B` bring-up plan (`Mountain`-native acceleration) 🚀

For each domain where `Rust` is the preferred primary, the pattern is:

1. Add the `gRPC` method to `Mountain/Proto/Vine.proto` (the `Vine` submodule).
2. Implement the `Rust` handler under
   `Mountain/Source/IPC/WindServiceHandlers/<Domain>/<Method>.rs` - one file per
   method (per `PascalCase` naming convention).
3. In `Cocoon`'s `<Namespace>Route.ts`, add a `Layer<N>` tier that picks
   `Mountain` for that operation.
4. In `Cocoon`'s `<Namespace>.ts` shim, call
   `MountainClient.sendRequest(method, args)` behind the tier guard.
5. Update the `Architecture-Tiers.md` manifest at build time so the
   `Trace=dual-track` tag reports which ops moved to `Mountain`.

Priority list (ranked by expected impact):

1. `File watcher` (`notify` crate) - landed: `FileWatcherProvider` watches via
   `notify` and `watch`/`unwatch` relay through `Track/FileWatcher`. Remaining
   gap is mapping `$fileWatcher:event` into the ext host in
   `Cocoon/Source/Protocol/Reverse.ts`.
2. `Debug adapter spawn` - landed with limits: `DebugProvider::StartDebugging`
   spawns/connects `executable`, `server` and `pipeServer` adapters and emits
   `sky://debug/*`; remaining gap is the `$resolveDebugConfiguration` /
   `$createDebugAdapterDescriptor` / `$onDidStartDebugSession` reverse-RPC
   mapping into the ext host.
3. `Task execution` - landed with limits: `Task.Execute` spawns `shell` /
   `process` tasks via `tokio::process`, streams `stdout`/`stderr` to an output
   channel and notifies Cocoon of start/end; extension-provided and custom
   tasks still fall back to the Cocoon proxy.
4. `Git subprocess` - landed. Every `$gitExec` round-trip now routes to
   `Mountain`'s `localGit:exec` handler (`HandleExec.rs`) or the curated handler
   for clone/pull/checkout/revParse/fetch.
5. `Ripgrep-backed text search` - swap `globset` walk for the `ripgrep` crate's
   `grep_searcher`. 10-30x speed-up on large repos.

---

## 5. Verification ✅

After each namespace migrates:

- `Trace=dual-track` line confirms the route decision per op.
- `OTLP` spans (the `PostHog` `land:dual-track:*` marks are historical and
  inert) record traffic by tier when telemetry is enabled.
- Integration test: launch with `Trace=short,provider-register`, exercise the
  feature from the UI, grep for `Activation failed` (must be 0) and
  `$<method> (no handler)` (must be 0).

---

## 6. Gap register (highest-priority next items) 📋

| Status           | Item                                           | Detail                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| ---------------- | ---------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Partial          | `vscode.debug.*` end-to-end                    | `DebugProvider::StartDebugging` spawns/connects `executable`, `server`, `pipeServer` adapters and emits `sky://debug/sessionStart`; `Bridge/InstallDebug` relays the debug channels, and `debug.focusStackFrame` is mapped in `Cocoon/Source/Protocol/Reverse.ts` (`$acceptStackFrameFocus`). Remaining gap: `$resolveDebugConfiguration`, `$createDebugAdapterDescriptor`, `$onDidStartDebugSession` and related notifications are still not mapped in `Reverse.ts`, so ext-host adapter resolution/notification delivery is incomplete; `activeStackItem` remains partial. |
| Working (limits) | `vscode.tasks.executeTask`                     | `Task.Execute` runs `shell`/`process` tasks locally in Mountain (`tokio::process::Command`), streams stdout/stderr to an output channel, notifies Cocoon `$onDidStartTask` / `$onDidStartTaskProcess` / `$onDidEndTaskProcess` / `$onDidEndTask`, emits `sky://task/completed`, and `Task.Terminate` kills the local pid. Remaining gaps: extension-provided/custom tasks fall back to the Cocoon proxy; shell quoting/escaping limits and no payload validation.                       |
| Working (limits) | `vscode.window.createWebviewPanel`             | `$webview:create` relays through `Track/Webview`; `InstallWebView` opens a real workbench webview via `WebviewPanels.openWebview` (placeholder fallback when unavailable); reverse `webview.message` / `webview.dispose` / `webview.viewState` are mapped. Limits: webview messages are JSON-serialized with an empty buffer list (no ArrayBuffer), and `webview.resolveView` cancellation is not forwarded.                                                                            |
| Partial          | `vscode.scm` viewlet route into `ISCMService`  | `SkyBridge` `InstallSCM` registers a shim `ISCMProvider` with the live `ISCMService` when `__CEL_SERVICES__.SCM` is exposed and keeps groups/resources in sync with `sky://scm/*`; the `SCM` Track domain (index 19) and the new `scm.provideOriginalResource` / `provideHistoryItems` / `provideArtifactGroups` / `provideArtifacts` / `validateInput` reverse routes now cover the provider callbacks. Limits: the shim is minimal (observables are static/derived), and SCM quick-diff still lacks an end-to-end path from the workbench into the ext host. |
| Partial          | `vscode.window.registerFileDecorationProvider` | Registration and `$onDidChange` are acknowledged (`Providers::Acknowledge` / `DecorationsChanged`) and `decorations:*` UI handlers exist; `Environment/LanguageFeatureProvider` now has a `ProvideFileDecoration` dispatch path, but the `$provideFileDecoration` reverse call into `ExtHostDecorations` is not mapped in `Protocol/Reverse.ts`; `IDecorationsService` exposure in `SkyBridge` is dormant.                                                                                                                                                                     |
| Partial          | `vscode.window.registerUriHandler`             | `registerUriHandler` / `unregisterUriHandler` are acknowledged by Mountain (`Providers::Acknowledge`) and `$createAppUri` is relayed, but `$handleUri` dispatch into `ExtHostUrls` is not mapped in `Protocol/Reverse.ts`.                                                                                                                                                                                                                                                              |
| Partial          | File-watcher events into the ext host          | `FileWatcherProvider` watches via the real `notify` provider and emits `$fileWatcher:event` to Cocoon; Cocoon's `Protocol/Reverse.ts` still has no mapping for that notification, so `createFileSystemWatcher` listeners may not receive events.                                                                                                                                                                                                                                       |
| Partial          | Tree drag/drop drop-file resolution            | `tree.handleDrag`, `tree.handleDrop` and `tree.releaseDragOperation` are mapped in `Protocol/Reverse.ts`; `Relay.ts` maps `MainThreadTreeViewsShape/$resolveDropFileData` to `$tree:resolveDropFileData`, Mountain forwards it to Sky's `sky://tree-view/resolveDropFileData` request-id cache, and Sky retains each `asFile()` entry until the drop settles. Limits: when Sky is unavailable or has no matching request/view/file, Mountain answers `null` and Cocoon surfaces an ext-host `.buffer` failure rather than bytes. |
| Partial          | Custom-editor UI render path                   | `ExtHostCustomEditors$onSaveCustomDocument` and `ExtHostCustomEditors$resolveCustomEditor` are mapped; the resolve notification synthesizes minimal `initData`/position and the workbench still depends on the ext-host resolve path for actual content rendering. |
| Partial          | Notebook / chat / testing backends             | Registrations and notifications are acknowledged and queries return empty typed results, but there is no chat, notebook-kernel/serializer or test-execution backend in Mountain; serializer channels remain unforwarded. |
| Partial          | Remote file providers                          | `registerFileSystemProvider` is acknowledged and the provider registry lives in the ext host, but remote schemes have no Mountain file-provider bridge; `fs.*` remains local/`file:`-oriented. |
| Partial          | Missing plugin crates                          | Optional capability crates that some extensions expect are not all present; unsupported extension APIs fall back to acknowledgements/empty results rather than native implementations. |
| Working          | Tree-view renderer wiring (`F1.1`)             | Landed: extension-registered tree views now render via `__CEL_SERVICES__.TreeViewByViewId(id).dataProvider` attached on `cel:tree-view:create`. Supports `refresh` + `dispose` via the matching `sky://tree-view/*` channels, and full `ITreeItem` field fidelity (description / tooltip / resourceUri / contextValue / command).                                                                                                                                                       |
| Working          | `localGit` channel                             | Landed.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| Working          | Terminal shell integration (`OSC 633`)         | `onDidStartTerminalShellExecution`, `onDidEndTerminalShellExecution`, and `onDidExecuteTerminalCommand` are fully wired end-to-end: `Sky` `OSC 633` parser -> `localPty:shellExecution{Start,End}` -> `Mountain` fan-out -> `Cocoon` `$acceptTerminalShellExecution{Start,End}` + `$acceptExecutedTerminalCommand` `gRPC` -> Emitter events in `Window` namespace.                                                                                                                      |

---

## Related Documentation 📖

- [Building](Building.md) - build entry points and profile usage
- [BuildMatrix](BuildMatrix.md) - build variant matrix
- [BuildPipeline](BuildPipeline.md) - build stages and env propagation
- [EnvironmentVariables](EnvironmentVariables.md) - complete env var reference
- [Shim](Shim.md) - shim boot sequence and interception layers
- [Polyfills](Polyfills.md) - preload shims and transform pipeline
- [Workflow](Workflow.md) - component interaction workflows

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)

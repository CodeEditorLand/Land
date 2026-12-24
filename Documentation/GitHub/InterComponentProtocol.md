# Inter-Component Protocol

> [!IMPORTANT] **Current architecture (supersedes the details below).** Where
> this document and the source disagree, the source wins.
>
> - **17 Elements**: `Air`, `Cache`, `Cocoon`, `Common`, `Echo`, `Exchange`,
>   `Grove`, `Maintain`, `Mist`, `Mountain`, `Rest`, `SideCar`, `Sky`, `Vine`,
>   `Water`, `Wind`, `Worker`. There is no `Output` Element - `Rest` owns the
>   compiled VS Code tree.
> - **Cocoon**: single-process `Node.js` host of the vanilla VS Code
>   `extensionHostProcess.js` from `Rest` (`RPCProtocol` / `MainContext` /
>   `ExtHostContext`). No Effect-TS `vscode` shim and no child-process spawn
>   (`LAND_EXTHOST_CHILD` is gone).
> - **Grove**: `Rust`/`WASM` extension host (`Wasmtime` sandbox) providing the
>   `extension-host` capability; not a store.
> - **Wind**: `Electron`→`Tauri` compatibility layer; dropped its generated
>   `SurfaceTable.ts` / `Module.ts` tree (`Sky` resolves its workbench surface
>   locally).
> - **Sky**: 10 shells, one shared `CSP.ts`, `SkyBridge` with 182 `sky://`
>   channels (excluded from CI for now).
> - **Water**: emits Mountain's `Configuration/Generated/Water/` tree and the
>   Vine and Cocoon `Configuration/Generated` trees; `SurfaceTree::Elements()`
>   is empty at HEAD.
> - **Maintain**: `Rust` CLI verbs; no `.sh` scripts except each Element's
>   `prepublishOnly.sh`.
> - **Telemetry**: `OTLP`-only, dev opt-in. `PostHog` is decommissioned - any
>   `PostHog*` variables or mentions below are historical and inert.
> - **Vine** gRPC: loopback + token + optional TLS. **Builds**: single-Variant,
>   `Maintain Build --Variant <name>`.

This document specifies the communication protocols used between **Land**
components. It covers the `gRPC` service definitions (`Vine` protocol), the
`Tauri` IPC mechanism, the `Spine` extension coordination protocol, and the
connection lifecycle management.

---

**Table of Contents**

1. [Protocol Overview](#protocol-overview)
2. [Tauri IPC](#tauri-ipc)
3. [Vine gRPC Protocol](#vine-grpc-protocol)
4. [Spine Extension Protocol](#spine-extension-protocol)
5. [Connection Lifecycle](#connection-lifecycle)
6. [Health Monitoring](#health-monitoring)
7. [Protocol Buffer Definitions](#protocol-buffer-definitions)
8. [Security](#security)
9. [Related Documentation](#related-documentation)

---

## Protocol Overview 🔌

**Land** uses three communication protocols operating at different abstraction
levels:

| Protocol        | Transport               | Layer       | Components                                    | Purpose                     |
| --------------- | ----------------------- | ----------- | --------------------------------------------- | --------------------------- |
| `Tauri` IPC     | In-process IPC          | Application | `Wind`/`Sky` <-> `Mountain`                   | UI-backend communication    |
| `gRPC` (`Vine`) | TCP localhost           | Service     | `Cocoon` <-> `Mountain`, `Air` <-> `Mountain` | Inter-service RPC           |
| `Spine`         | `gRPC` + `ActionEffect` | Extension   | `Cocoon` -> `Mountain`                        | Extension host coordination |

### Protocol Stack 🗺️

```mermaid
graph BT
    subgraph Transport[Transport Layer]
        TCP[TCP localhost]
        IPC[IPC pipes]
    end

    subgraph TauriIPC[Tauri IPC]
        Commands[In-process command/event transport]
    end

    subgraph VinegRPC[Vine gRPC Protocol]
        Proto[Service contracts defined in .proto files]
    end

    subgraph SpineProto[Spine Protocol]
        ActionResp[Extension action/response pattern]
    end

    TCP --> Commands
    IPC --> Commands
    TCP --> Proto
    IPC --> Proto
    Commands --> ActionResp
    Proto --> ActionResp

    style Transport fill:#f0f0f0,stroke:#333
    style SpineProto fill:#e8f8e8,stroke:#363
```

---

## Tauri IPC 🎮

### TierIPC Runtime Routing ⚙️

The `TierIPC` environment variable controls how `Wind` (and `Sky` through it)
routes Tauri IPC calls at runtime. No rebuild is required to switch tiers.

| Value          | Behaviour                                                                                       |
| -------------- | ----------------------------------------------------------------------------------------------- |
| `Mountain`     | All calls route to Mountain (default)                                                           |
| `NodeDeferred` | Mountain first; on miss or `undefined` result, falls back to Cocoon via `cocoon:request` bridge |
| `Node`         | All calls bypass Mountain and route directly to Cocoon via `cocoon:request`                     |

Both Cocoon bridges are dispatched by Mountain's `MountainIPCInvoke` handler
(`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs`):

- `cocoon:notify` (`Cocoon/Notify.rs`) sends a one-way `SendNotification` to
  `cocoon-main` (method in slot 0, payload in slot 1) and answers `null`;
- `cocoon:request` (`Cocoon/Request.rs`) waits up to 5 s for `cocoon-main` to
  connect, sends a request with a 30 s reply timeout and returns the reply.

On the Cocoon side the method name is resolved by
`Element/Cocoon/Source/Protocol/Reverse.ts`, which maps Sky/Mountain calls into
the hosted ext-host `ExtHostContext` proxies (`webview.message`,
`webview.dispose`, `webview.viewState`, `webview.resolveView`,
`webview.deserialize`, `progress.cancel`, `configuration.changed`,
`configuration.change`, `$deltaWorkSpaceFolders`, `$activateByEvent`,
`$deltaExtensions`, `tree.handleDrag`/`handleDrop`/`releaseDragOperation`,
`scm.provideOriginalResource`/`provideHistoryItems`/`provideArtifactGroups`/
`provideArtifacts`/`validateInput`, `ExtHostCustomEditors$onSaveCustomDocument`/
`resolveCustomEditor`, `debug.focusStackFrame`, `$fileWatcher:event`,
`decorations.provide`, `uri.handle`, the debug configuration/adapter/session
routes, `test.*`, `quickInput.*`, `fs.*` and the language-feature
`$provide*`/`$prepare*` set, plus the auth-provider/MCP transport routes, the
notebook serializer/status-bar routes (`ExtHostNotebook$dataToNotebook`,
`notebookToData`, `provideNotebookCellStatusBarItems`,
`releaseNotebookCellStatusBarItems` and their `notebook.*` aliases), binary chat
data-part revival and the dual-shape paste/drop, hierarchy and
semantic-token-release language-feature routes, the grouped low-frequency
callbacks: status-bar static entries, output `$setVisibleChannel`,
share/canonical-URI providers, webview `$onMissingCsp`, native window-handle
changes, workspace folder locations and text-search results, and task
`$resolveTask`/`$resolveVariables`/`$findExecutable`/`$jsonTasksSupported` plus
problem-matcher start/end notifications, each with its
`ExtHost*$*`/`ExtHostTaskService$*` alias. Mountain senders exist for status-bar
static entries (startup replay), output visibility (reveal/close/dispose report
the remaining visible channel), webview `$onMissingCsp` (HTML scan),
`$onDidChangeActiveNativeWindowHandle` (window focus events),
`$acceptWorkspaceFolderLocations` (folder locations request and folder updates)
and local-task problem-matcher start/end; share, text-search-result and ext-host
task-resolver helpers have no Mountain sender and document that limit, while
canonical-URI has a sender (`WorkspaceProvider.ProvideCanonicalUri`) and the
edit-session-identity callbacks are sent from `AnnounceWorkspaceFolderIdentity`
on folder additions. Main-window focus/active state is tracked:
`WorkspaceState::SetWindowFocused` records Tauri `WindowEvent::Focused` events,
`Binary/Main/AppLifecycle/Close.rs` sends `ExtHostWindow$onDidChangeWindowFocus`
/ `ExtHostWindow$onDidChangeWindowActive`, and `$getInitialState`
(`Protocol/MainContext` -> `WindowUI.rs`) reads the recorded state. The
editor-inset callbacks (`ExtHostEditorInsets$*`/`editorInsets.*`), the bare
`$acceptEditorTabModel`/`$acceptTabGroupUpdate`/`$acceptTabOperation` aliases
and the extension test-runner requests
(`$extensionTestsExecute`/`$test_latency`/`$test_up`/`$test_down`) are mapped;
the reverse tables hold 347 notifications and 341 requests (684 distinct keys).
The canonical-URI/edit-session-identity senders, comments viewlet, terminal
shell-integration nonce, editor-inset paint and quick-input hide bridge depth
are present. The `sky://editor/tab-close` / `sky://editor/tab-group-close` close
intent is handled by Sky through `EditorGroups`; tab `AnyInputDto` descriptors
map to `TabInputKind` by `EditorFlow`; `WorkspaceSymbolProviderRegistry` is
exposed for quick open; comments snapshot replay works (`sky:comments:snapshot`
-> `CommentsProvider::CommentsSnapshot`); notebook editor-properties/document
change forwarding works; `{ light, dark }` tree icon preservation works
(`iconDark`); and the Air Ed25519 update verifier fails closed. The reverse
route tables hold 347 notifications, 341 requests and 684 distinct keys. The
committed Phase 1a derived parity manifest
`Cocoon/Source/Protocol/Generated/ReverseRoutes.ts` (688 rows, 684 distinct
keys) is rendered by `Maintain Codegen Reverse` from the policy's authored
tables plus Rest proxies/schemas and a sender scan; `Generated/ReversePolicy.ts`
holds the generated `RouteFacts` output alongside `RouteKeyGroups` (407),
`RouteBindings` (207) and `RouteKindOverrides` (49); `ReverseRoutes.test.ts`
checks parity with the live tables. `env.openExternal` routes external schemes
(`http`/`https`/`mailto`/…) straight to Mountain's `NativeHost/OpenExternal`
without a Sky UI request, while `file`/`untitled` open through
`sky://editor/openDocument` and Sky's `_workbench.open`; `showTextDocument`
normalizes `[uri, options]`/object payloads (0-based `position` to 1-based
`viewColumn`), replies with the workbench `editorId` and the URI/view
column/preserve focus, and Cocoon's `Relay` maps the URI reply to the ext-host
`land-editor-<n>` id; message actions keep their order and return the numeric
`handle`/index or `null` on dismissal; `debug.removeBreakpoints` matches by
preserved id, then URI + line

- column (or function/data identity); and notebook cell status-bar `cacheId`s
  are released through `ExtHostNotebook$releaseNotebookCellStatusBarItems`. The
  `sky://` catalog holds 182 wires, including the four
  `sky://notebook/kernel-registered|updated|removed|affinity` channels and Sky's
  `INotebookKernelService` registration plus
  `ExtHostNotebookKernels$executeCells`/`$cancelCells` execution bridge;
  workbench notebook cell edits are forwarded through
  `ExtHostNotebookDocuments$acceptModelChanged` and kind-1 `ModelChange`
  cell-output `valueBytes` is revived in the Cocoon override;
  `ExtHostComments$provideCommentingRanges` ranges are cached per
  controller/document with notebook-cell handling; dialog options are mapped
  end-to-end for `open`/`save`/`input`/`message` (filters/`filterList` and
  `properties` aliases, `UriComponents` replies, modal prompt); init-data
  `appLanguage`/`appUriScheme` resolve through
  `ResolveLanguage`/`ResolveUriScheme`; the terminal default profile is sent at
  init (`SendDefaultProfileAtInit`, `land.default`, `DefaultProfilePhase`);
  `UriComponents` replies include on-demand tunnel resolution for
  `asExternalUri`; unknown SCM handles are refused in
  `UpdateSourceControl`/`RegisterInputBox`; Linux `notify-send` runs for
  `nativeHost:showToast`; Maintain updater `.sig` minisign key ids,
  certificate-store thumbprints and API-key notarization are verified; Cocoon
  Relay state is reset on port close; and the stub `vsda` is omitted from the
  Rest runtime. Unmapped methods answer explicit
  `Cocoon:Reverse:UnmappedRequest/Notification:<method>` errors.

Limits: kernel selection/execution stay workbench-owned in Sky; the Cocoon
override revives only kind-1 `ModelChange` and kinds 8/9 output items; the
notebook execution projection handles `updateExecution` outputs (`editType` 1/2)
and execution state (`editType` 3) into stored cells, writes the merged state to
the cell's `executionSummary`, emits kind 8/9/12 raw events, mirrors
`completeExecution` completion fields, and registers a minimal synthetic
document for an unknown `createExecution` URI (see
`VSCode-API-Coverage-Matrix.md`); the commenting-range cache is cleared by
model-content changes, `updateCommentingRanges` and snapshot refreshes;
`asExternalUri` tunnel resolution rewrites only the URI authority and ignores
`allowTunneling: false`; native dialog handlers ignore `buttonLabel`; and Linux
`notify-send` needs libnotify plus a notification daemon/DBus session.

Provider and bridge limits are explicit and intentional.
`Common::IPC::Provider::Trait` exposes notification and request/reply only, so
Mountain's `IPCProvider` does not expose payload-chunk streaming or
sidecar-to-main requests (Vine's multiplexer provides transport-level streaming
and `Vine::Server` handles sidecar-to-main requests; provider-level streaming
needs a proto/trait extension). Webview custom protocols are navigation-policy
state, Tauri 2.13 exposes no screenshot/thumbnail API, and offline mode is
provider state plus a content-script event. Air runs native-executable plugin
entries only; JavaScript/TypeScript/WASM and other non-executable entries are
manifest-only and their lifecycle hooks refuse explicitly. Cocoon's reverse
limits: `test.startContinuousRun` is capped by the 30 s `cocoon:request` timeout
(the per-request token cancels the ext-host run), a token in a non-final
argument position (e.g. `tree.handleDrop`) serializes as a plain cancellation
object, a keys-only `configuration.change` is acknowledged without firing
`onDidChangeConfiguration`, and `$deltaWorkSpaceFolders` without a `workspace`
field needs a workspace seeded from `LAND_INIT_DATA_FILE`. Chat and
language-model state is intentionally not forwarded to Sky: no `sky://chat/*` or
`sky://languageModel/*` channel exists because Sky has no chat/LM UI bridge; the
workbench reads its own services and the ext-host callbacks travel through
Cocoon reverse routes.

Individual subsystems have their own tier constants (e.g. `TierTerminal`,
`TierStorage`, `TierSearch`) baked at compile time from `.env.Land`. A runtime
shell export (e.g. `export TierStorage=Node`) overrides the baked value without
a rebuild. The active tier for each subsystem is logged at boot by
`Mountain/Source/LandFixTier.rs`.

### Commands (Request-Response) 💻

`Wind` invokes `Mountain` handlers through `@tauri-apps/api` `invoke()`. Each
command maps to a registered `Rust` handler in `Mountain`.

**Wind-side invocation:**

```typescript
import { invoke } from "@tauri-apps/api/core";

const content: Uint8Array = await invoke("read_file", {
	path: "/Users/user/Documents/example.ts",
});
```

**Mountain-side handler:**

```rust
use tauri;

#[tauri::command]
async fn read_file(
    path: String,
    state: State<'_, AppState>
) -> Result<Vec<u8>, String> {
    let fs = state.file_system();
    fs.read_file(std::path::Path::new(&path))
        .await
        .map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![read_file])
        .run(tauri::generate_context!());
}
```

### Command Catalog 💻

All commands are dispatched through the single Tauri command `MountainIPCInvoke`
with `{ method: string, params: any[] }`. The method string corresponds to the
channel wire name defined in `Common/Source/IPC/Channel.rs`.

Tauri v2's IPC authority gates app commands through
`Element/Mountain/permissions/default.toml`, which allows **110 app commands**
(source of truth: the `invoke_handler` block in
`Configuration/Source/Binary/Main/Entry/Window.rs`). `tauri.conf.json` aligns
its CSP with Sky's shared `CSP.ts`; the production bundle keeps
`externalBin: ["Binary/node"]`, sets `createUpdaterArtifacts: false`, and uses
the Cargo/Tauri defaults for command manifests.

#### Encryption

| Command              | Parameters             | Returns  | Purpose                                                                    |
| -------------------- | ---------------------- | -------- | -------------------------------------------------------------------------- |
| `encryption:encrypt` | `[plaintext: string]`  | `string` | AES-256-GCM encryption; key is SHA-256 of machine UUID, cached per-process |
| `encryption:decrypt` | `[ciphertext: string]` | `string` | Symmetric decryption; used by extension context `secrets` API              |

The encryption key is derived once per process in `Encryption/Key.rs` using
`SHA-256("Land-Encryption-v1" + machine_id)`. Returns an empty string on failure
rather than throwing, so callers treat a corrupt blob as "no stored secret".

#### File System

| Command          | Parameters                            | Returns      | Purpose                                                             |
| ---------------- | ------------------------------------- | ------------ | ------------------------------------------------------------------- |
| `file:watch`     | `[path: string, options?]`            | `void`       | Register a file watcher via `FileWatcherProvider`                   |
| `file:unwatch`   | `[path: string]`                      | `void`       | Deregister a file watcher                                           |
| `file:open`      | `[path: string, opts?]`               | `number`     | Open a file descriptor; fd is tracked in Mountain's fd table        |
| `file:close`     | `[fd: number]`                        | `void`       | Close a tracked file descriptor                                     |
| `file:stat`      | `[path: string]`                      | `FileStat`   | Stat a path                                                         |
| `file:readFile`  | `[path: string]`                      | `Uint8Array` | Read file (VS Code native path)                                     |
| `file:readdir`   | `[path: string]`                      | `DirEntry[]` | List directory entries                                              |
| `file:writeFile` | `[path: string, content: Uint8Array]` | `void`       | Write file                                                          |
| `file:delete`    | `[path: string, opts?]`               | `void`       | Delete file or directory; fires `$acceptDidDeleteFiles`             |
| `file:rename`    | `[from: string, to: string]`          | `void`       | Rename/move file; fires `$acceptDidRenameFiles`                     |
| `file:mkdir`     | `[path: string]`                      | `void`       | Create directory; fires `$acceptDidCreateFiles`                     |
| `file:copy`      | `[from: string, to: string]`          | `void`       | Copy file                                                           |
| `file:cloneFile` | `[from: string, to: string]`          | `void`       | Clone file (reflink where supported); fires `$acceptDidCreateFiles` |
| `file:realpath`  | `[path: string]`                      | `string`     | Resolve symlinks                                                    |
| `file:exists`    | `[path: string]`                      | `boolean`    | Check existence                                                     |

`file:open` / `file:close` are classified as high-frequency and short-circuit
the Echo scheduler.

#### Terminal

| Command                            | Parameters                             | Returns       | Purpose                                                                                                                                   |
| ---------------------------------- | -------------------------------------- | ------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| `localPty:createProcess`           | `[shellLaunchConfig, cols, rows, ...]` | `{ id, pid }` | Spawn a PTY process; returns its internal id and OS PID                                                                                   |
| `localPty:resize`                  | `[id, cols, rows]`                     | `void`        | Resize PTY via SIGWINCH                                                                                                                   |
| `localPty:attachToProcess`         | `[id: number]`                         | `{ id, pid }` | Reconnect workbench to an existing live PTY after window reload                                                                           |
| `localPty:detachFromProcess`       | `[id: number]`                         | `void`        | Detach the workbench from a PTY without killing the process                                                                               |
| `localPty:reviveTerminalProcesses` | `[states: TerminalState[]]`            | `void`        | Re-spawn terminals from serialised state after reload; populates id-remap table                                                           |
| `localPty:shellExecutionStart`     | `[{ id, commandLine, cwd }]`           | `void`        | Fired by Sky on OSC 633 ;C (command output begins); forwards `$acceptTerminalShellExecutionStart` to Cocoon                               |
| `localPty:shellExecutionEnd`       | `[{ id, commandLine, cwd, exitCode }]` | `void`        | Fired by Sky on OSC 633 ;D (command finished); fans out `$acceptTerminalShellExecutionEnd` and `$acceptExecutedTerminalCommand` to Cocoon |
| `localPty:freePortKillProcess`     | `[port: number]`                       | `void`        | Find process owning a port (lsof) and SIGKILL it                                                                                          |
| `localPty:getDefaultShell`         | `[]`                                   | `string`      | Return the user's default login shell path                                                                                                |
| `localPty:getEnvironment`          | `[]`                                   | `object`      | Return the login-shell environment variables                                                                                              |
| `localPty:getProfiles`             | `[includeDetected?]`                   | `Profile[]`   | List available shell profiles                                                                                                             |
| `terminal:create`                  | `[options]`                            | `{ id }`      | Create a terminal tab (calls `TerminalProvider`)                                                                                          |
| `terminal:sendText`                | `[id, text]`                           | `void`        | Write text to terminal PTY                                                                                                                |
| `terminal:show`                    | `[id]`                                 | `void`        | Reveal terminal tab in UI                                                                                                                 |
| `terminal:hide`                    | `[id]`                                 | `void`        | Hide terminal tab                                                                                                                         |
| `terminal:dispose`                 | `[id]`                                 | `void`        | Destroy terminal and PTY                                                                                                                  |

#### NativeHost

| Command                                     | Purpose                                                               |
| ------------------------------------------- | --------------------------------------------------------------------- |
| `nativeHost:quit`                           | Request graceful application quit                                     |
| `nativeHost:exit`                           | Exit with process code                                                |
| `nativeHost:relaunch`                       | Restart the application                                               |
| `nativeHost:reload`                         | Reload the webview                                                    |
| `nativeHost:openDevTools`                   | Open Tauri/WebView developer tools                                    |
| `nativeHost:toggleDevTools`                 | Toggle developer tools visibility                                     |
| `nativeHost:killProcess`                    | Kill a process by PID                                                 |
| `nativeHost:installShellCommand`            | Install `fiddee` CLI symlink in `/usr/local/bin`                      |
| `nativeHost:uninstallShellCommand`          | Remove `fiddee` CLI symlink                                           |
| `nativeHost:findFreePort`                   | Find an available TCP port                                            |
| `nativeHost:isPortFree`                     | Check whether a specific port is free (real TCP bind check)           |
| `nativeHost:resolveProxy`                   | Read `HTTPS_PROXY` / `HTTP_PROXY` environment variables               |
| `nativeHost:getEnvironmentPaths`            | Return `home`, `appRoot`, `userData`, `temp` and related paths        |
| `nativeHost:isRunningUnderARM64Translation` | Detect Rosetta 2 translation on macOS                                 |
| `nativeHost:moveItemToTrash`                | Move a file to the OS trash                                           |
| `nativeHost:showMessageBox`                 | Show a native OS alert/confirm dialog                                 |
| `nativeHost:showSaveDialog`                 | Show a native save-file dialog                                        |
| `nativeHost:showOpenDialog`                 | Show a native open-file/folder dialog                                 |
| `nativeHost:readClipboardText`              | Read text from clipboard                                              |
| `nativeHost:writeClipboardText`             | Write text to clipboard                                               |
| `nativeHost:readClipboardFindText`          | Read macOS find-pasteboard text                                       |
| `nativeHost:writeClipboardFindText`         | Write macOS find-pasteboard text                                      |
| `nativeHost:readClipboardBuffer`            | Read clipboard in a specific format (e.g. `text/html`)                |
| `nativeHost:writeClipboardBuffer`           | Write clipboard in a specific format                                  |
| `nativeHost:hasClipboard`                   | Test whether clipboard contains data in a given format                |
| `nativeHost:readImage`                      | Read an image from clipboard as PNG bytes                             |
| `nativeHost:triggerPaste`                   | Programmatically trigger a paste action in the focused element        |
| `nativeHost:setMinimumSize`                 | Set the window minimum size constraints                               |
| `nativeHost:positionWindow`                 | Reposition or resize the window                                       |
| `nativeHost:setRepresentedFilename`         | Set the macOS proxy-icon path in the window title bar                 |
| `nativeHost:getWindows`                     | Return the list of open windows with product name and active document |
| `nativeHost:getOSColorScheme`               | Return the current OS light/dark/high-contrast scheme                 |
| `nativeHost:getOSProperties`                | Return OS name, version, architecture                                 |
| `nativeHost:getOSStatistics`                | Return memory and CPU usage snapshot                                  |

> Platform limits for the remaining `nativeHost` atoms
> (`IPC/WindServiceHandlers/NativeHost/HostMisc.rs`): `showToast` uses
> `osascript` on macOS, a WinRT toast through PowerShell on Windows and
> `notify-send` (libnotify) on Linux; it reports `supported: false` when the
> platform helper is missing or fails, and `clicked` is always `false`.
> `syncSystemWideKeybindings` registers no global shortcuts and reports every
> requested binding as failed. `startTracing` and `profileRenderer` are explicit
> unsupported refusals (no renderer trace or V8 CPU-profiling backend).
> `readProxyConfigWithPackage`/`resolveProxyWithPackage` are macOS-only and
> `windowsGetStringRegKey` is Windows-only; other hosts return an explicit
> error. Deep-link OS protocol registration (`Binary/DeepLink/Register.rs`,
> opt-in `RegisterProtocol`) writes `HKCU\Software\Classes` through `reg.exe` on
> Windows only; macOS `CFBundleURLTypes` and Linux `.desktop` MIME registration
> are reported as not implemented.

#### Language

| Command                             | Parameters                 | Returns              | Purpose                                                                                                                 |
| ----------------------------------- | -------------------------- | -------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| `language:provideInlineCompletions` | `[uri, position, context]` | `InlineCompletion[]` | Request inline completion items via `LanguageFeatureProviderRegistry`; used by Sky's Monaco `InlineCompletionsProvider` |
| `language:getLanguages`             | `[]`                       | `string[]`           | Return all registered Monaco language IDs                                                                               |

#### Other Core Commands

| Command                                                                                                                                                                                    | Purpose                                                                                                                                                                                                                                                                                                                            |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `commands:execute`                                                                                                                                                                         | Execute a registered VS Code command by ID                                                                                                                                                                                                                                                                                         |
| `configuration:get`                                                                                                                                                                        | Read a configuration value                                                                                                                                                                                                                                                                                                         |
| `configuration:update`                                                                                                                                                                     | Write a configuration value                                                                                                                                                                                                                                                                                                        |
| `storage:get` / `storage:set` / `storage:delete`                                                                                                                                           | Key-value storage backed by Mountain's `StorageProvider`                                                                                                                                                                                                                                                                           |
| `textFile:read` / `textFile:write` / `textFile:save`                                                                                                                                       | Editor working-copy surface                                                                                                                                                                                                                                                                                                        |
| `output:create` / `output:append` / `output:appendLine`                                                                                                                                    | Output channel management                                                                                                                                                                                                                                                                                                          |
| `notification:show` / `notification:showProgress`                                                                                                                                          | User-facing notifications                                                                                                                                                                                                                                                                                                          |
| `quickInput:showQuickPick` / `quickInput:showInputBox`                                                                                                                                     | Quick-pick and input-box UI round-trips                                                                                                                                                                                                                                                                                            |
| `themes:getActive` / `themes:list` / `themes:set`                                                                                                                                          | Theme management                                                                                                                                                                                                                                                                                                                   |
| `workspaces:getFolders` / `workspaces:addFolder` / `workspaces:removeFolder`                                                                                                               | Workspace folder management                                                                                                                                                                                                                                                                                                        |
| `decorations:get` / `decorations:set` / `decorations:clear`                                                                                                                                | File decoration provider                                                                                                                                                                                                                                                                                                           |
| `keybinding:add` / `keybinding:remove` / `keybinding:lookup`                                                                                                                               | Keybinding registry                                                                                                                                                                                                                                                                                                                |
| `lifecycle:getPhase` / `lifecycle:whenPhase`                                                                                                                                               | Workbench lifecycle phase queries                                                                                                                                                                                                                                                                                                  |
| `model:open` / `model:get` / `model:updateContent` / `model:close` / `model:revert` / `model:setEncoding` / `model:setReadonly`                                                            | Text model management (revert, encoding and readonly routes)                                                                                                                                                                                                                                                                       |
| `search:findFiles` / `search:findInFiles`                                                                                                                                                  | File search (routes to Cocoon when `TierSearch=Node`)                                                                                                                                                                                                                                                                              |
| `update:checkForUpdates` / `update:downloadUpdate` / `update:applyUpdate` / `update:quitAndInstall` / `update:_applySpecificUpdate` / `update:_getInitialState` / `update:isLatestVersion` | Update service backed by the GitHub release feed; apply/quit select the highest-version cached installer (refusing one not newer than the running build), `_applySpecificUpdate` stages and opens the chosen package, all three verify cache containment and an optional `.sha256` sidecar, and `quitAndInstall` requests app exit |
| `auth:getSessions` / `auth:createSession` / `auth:removeSession`                                                                                                                           | Authentication (routes to Cocoon)                                                                                                                                                                                                                                                                                                  |
| `tasks:executeTask` / `tasks:getTasks`                                                                                                                                                     | Task execution (routes to Cocoon)                                                                                                                                                                                                                                                                                                  |
| `scm:createSourceControl` / `scm:getSourceControls`                                                                                                                                        | Source control management                                                                                                                                                                                                                                                                                                          |
| `debug:startDebugging` / `debug:getSessions` / `debug:addBreakpoints`                                                                                                                      | Debug session management                                                                                                                                                                                                                                                                                                           |

> The full channel enum is defined in `Common/Source/IPC/Channel.rs` (Rust) and
> mirrored in `Wind/Source/IPC/Channel.ts` (TypeScript). Both must be kept in
> lockstep - adding a channel to one requires adding it to the other.

### Events (Push from Mountain) 📢

`Mountain` emits events that `Wind`/`Sky` listen to via `@tauri-apps/api/event`:

```typescript
import { listen } from "@tauri-apps/api/event";

const unlisten = await listen("configuration-changed", (event) => {
	// event.payload contains the changed configuration keys
	updateLocalConfiguration(event.payload);
});
```

### Event Catalog 📢

| Event                   | Payload                          | Direction            | Purpose                             |
| ----------------------- | -------------------------------- | -------------------- | ----------------------------------- |
| `configuration-changed` | `{ keys: string[] }`             | `Mountain` -> `Wind` | Configuration updates               |
| `extension-activated`   | `{ id: string }`                 | `Mountain` -> `Wind` | Extension activation notification   |
| `terminal-data`         | `{ id: number, data: string }`   | `Mountain` -> `Wind` | Terminal output streaming           |
| `file-changed`          | `{ path: string, type: string }` | `Mountain` -> `Wind` | File system watcher notification    |
| `theme-changed`         | `{ theme: string }`              | `Mountain` -> `Wind` | Color theme change                  |
| `window-state-changed`  | `{ state: string }`              | `Mountain` -> `Wind` | Window maximize/minimize/fullscreen |

### Serialization 🔬

`Tauri` IPC uses JSON serialization with the following conventions:

- **Strings** are UTF-8 encoded
- **Numbers** are JSON numbers (f64), deserialized to appropriate `Rust` types
- **Binary data** is `Vec<u8>` / `Uint8Array`, serialized as JSON number arrays
  for small payloads, or via custom serializer for large files
- **Complex types** are serialized through serde `Serialize`/`Deserialize`
  traits

---

## Vine gRPC Protocol 🔌

`Vine` defines the `gRPC` service contracts for `Mountain`-`Cocoon` and
`Mountain`-`Air` communication. The canonical definition lives at
`Element/Vine/Proto/Vine.proto`. `Mountain` keeps a local sync'd copy at
`Element/Mountain/Proto/Vine.proto` which its `build.rs` compiles directly.

### Service Definitions 🌐

```protobuf
syntax = "proto3";

package Vine;

// Service running on the Mountain host, listening for requests from Cocoon.
service MountainService {
  // Generic request-response: Cocoon -> Mountain.
  rpc ProcessCocoonRequest(GenericRequest) returns (GenericResponse);
  // Fire-and-forget notification: Cocoon -> Mountain.
  rpc SendCocoonNotification(GenericNotification) returns (Empty);
  // Cancel a long-running operation.
  rpc CancelOperation(CancelOperationRequest) returns (Empty);
  // Bidirectional streaming channel.
  rpc OpenChannelFromCocoon(stream Envelope) returns (stream Envelope);
}

// Service running on the Cocoon sidecar, listening for requests from Mountain.
service CocoonService {
  // A generic request-response method for Mountain to call a function on Cocoon.
  rpc ProcessMountainRequest(GenericRequest) returns (GenericResponse);

  // A generic fire-and-forget method for Mountain to send a notification to Cocoon.
  rpc SendMountainNotification(GenericNotification) returns (Empty);

  // A method for Mountain to request that Cocoon cancel a long-running operation.
  rpc CancelOperation(CancelOperationRequest) returns (Empty);

  // Bidirectional streaming channel (mirror of
  // MountainService::OpenChannelFromCocoon). Mountain opens this
  // stream once per Cocoon connection; all subsequent traffic
  // multiplexes over it.
  rpc OpenChannelFromMountain(stream Envelope) returns (stream Envelope);

  // Typed per-method RPCs (InitialHandshake, InitExtensionHost,
  // RegisterCommand, ProvideHover, ProvideCodeActions, ...) were pruned from
  // this service: MainContext calls travel through ProcessMountainRequest and
  // the OpenChannelFromMountain stream, and the typed handler modules under
  // Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/ are retained as
  // unreachable legacy reference only.
}

// Service running on the Mountain host, listening for requests from the
// renderer (Sky / Wind).
service RendererService {
  // Generic request-response: renderer -> Mountain.
  rpc Call(GenericRequest) returns (GenericResponse);
  // Fire-and-forget notification: renderer -> Mountain.
  rpc Notify(GenericNotification) returns (Empty);
  // Cancel a long-running operation.
  rpc Cancel(CancelOperationRequest) returns (Empty);
  // Bidirectional streaming channel multiplexing Envelope frames.
  rpc OpenStream(stream Envelope) returns (stream Envelope);
  // Server-streaming event subscription (notification Method is the filter).
  rpc Watch(GenericNotification) returns (stream Envelope);
}
```

### Service: MountainService 🌐

Used for `Cocoon` -> `Mountain` communication:

| RPC                      | Direction              | Trigger         | Purpose                                         |
| ------------------------ | ---------------------- | --------------- | ----------------------------------------------- |
| `ProcessCocoonRequest`   | `Cocoon` -> `Mountain` | Per API call    | Generic request-response for commands / queries |
| `SendCocoonNotification` | `Cocoon` -> `Mountain` | State change    | Fire-and-forget event from extension host       |
| `CancelOperation`        | `Cocoon` -> `Mountain` | User cancels    | Cancel an in-flight operation                   |
| `OpenChannelFromCocoon`  | `Cocoon` -> `Mountain` | After handshake | Bidirectional multiplexed stream                |

### Service: CocoonService 🌐

Used for `Mountain` -> `Cocoon` communication. `Vine.proto` declares exactly
four RPCs:

| RPC                        | Direction              | Trigger         | Purpose                                 |
| -------------------------- | ---------------------- | --------------- | --------------------------------------- |
| `ProcessMountainRequest`   | `Mountain` -> `Cocoon` | Per API call    | Generic request-response from backend   |
| `SendMountainNotification` | `Mountain` -> `Cocoon` | Backend event   | Fire-and-forget notification to sidecar |
| `CancelOperation`          | `Mountain` -> `Cocoon` | Backend cancel  | Cancel an in-flight extension operation |
| `OpenChannelFromMountain`  | `Mountain` -> `Cocoon` | After handshake | Bidirectional multiplexed stream        |

> [!NOTE] The typed per-method RPCs that earlier revisions of this document
> listed (`InitialHandshake`, `InitExtensionHost`, `RegisterCommand`,
> `ExecuteContributedCommand`, `RegisterHoverProvider`, `ProvideHover`,
> `ProvideCodeActions`, ...) no longer exist in `Vine.proto`. `MainContext`
> methods are relayed through `ProcessMountainRequest` (and the
> `OpenChannelFromMountain` stream); provider registration and requests use the
> generic `GenericNotification`/`GenericRequest` envelopes. The retained typed
> handler modules under
> `Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/` (`Auth`, `Debug`,
> `FileSystem`, `Output`, `SCM`, `Task`, `Terminal`, `TreeView`, `Window`,
> `Workspace`) are unreachable legacy reference only; the `Command`,
> `Extension`, `Provider`, `Save`, `Secret` families and `Initialization`'s
> `InitExtensionHost`/`InitialHandshake` were removed. The only typed handlers
> with a live caller are `Initialization::CancelOperation` (the
> `cancel_operation` RPC) and `Terminal::ResizeTerminal` (reached from the
> `terminal.resize` notification through `GenericNotification::TerminalResize`).
> The legacy modules carry `//! ## Legacy`, and the `Derive::SkyChannel`
> extractor skips them, so `SkyChannels.ts` `EmittedFrom` no longer lists them;
> the extractor also records live helper callers (`...::<Module>::Fn`) and
> VSCodeAPI tile `EVENT` wires. The dead `sky://task/execute` and
> `sky://task/terminate` channels were removed from the `SkyEvent` table, the
> Sky listeners and the generated catalog; the dead `sky://terminal/closed` and
> `sky://terminal/opened` channels were removed the same way (live dispatch
> routes only `terminal.sendText|show|hide|dispose`, while terminal open/close
> reaches the workbench through the Cocoon reverse
> `$acceptTerminalOpened`/`$acceptTerminalClosed` callbacks). A dynamic
> `format!` channel now narrows to the suffix literals named in its module, and
> the webview find-in-frame rows name their live
> `IPC/WindServiceHandlers/Webview.rs` emitter instead of the dynamic webview
> lifecycle files. Every remaining catalog row has a live emitter.
>
> Host-compatibility stubs that remain intentional Tauri-host divergence
> (`UserDataProfiles` profiles are process-local and not persisted, `MCP`
> servers are process-local, `V8InspectProfiling` returns empty profile data,
> `ProcessTunnel`/`RemoteTunnel` open no tunnel, `LanguagePacks` are empty, and
> `ExtensionTipsService`/`UserDataSync`/`UtilityProcessWorker`/`Playwright`/
> `BrowserViewGroup`/`SharedWebContentExtractor`/`LanguageDetection`/
> `KeyboardLayout`/`Policy` answer empty/ack) are documented in their module
> headers and in the VSCode-API coverage matrix; they are not parity claims.

### Service: RendererService 🌐

Used for the renderer (`Sky` / `Wind`) -> `Mountain` path. `Vine.proto` declares
exactly five generic RPCs (no typed per-method handler); `Wind`'s
`GrpcChannelClient` selects it only for `Transport=VineGRPC|VineGRPCWeb`, while
the Tauri invoke transport stays the default:

| RPC          | Direction                 | Trigger         | Purpose                                                        |
| ------------ | ------------------------- | --------------- | -------------------------------------------------------------- |
| `Call`       | `Renderer` -> `Mountain`  | Per API call    | Generic request-response (stubs, tiers and routing shared)     |
| `Notify`     | `Renderer` -> `Mountain`  | State change    | Fire-and-forget notification                                   |
| `Cancel`     | `Renderer` -> `Mountain`  | User cancels    | Cancel an in-flight request by `RequestIdentifier`             |
| `OpenStream` | `Renderer` <-> `Mountain` | After connect   | Bidirectional multiplexed `Envelope` channel                   |
| `Watch`      | `Mountain` -> `Renderer`  | Event subscribe | Server-streaming event subscription; `Method` filters channels |

### Message Formats 📦

```protobuf
// A generic request / response envelope shared across all RPCs.
message GenericRequest {
  uint64 RequestIdentifier = 1;
  string Method = 2;              // JSON-serialized parameters
  bytes Parameter = 3;
}

message GenericResponse {
  uint64 RequestIdentifier = 1;
  bytes Result = 2;               // JSON-serialized success payload
  optional RPCError error = 3;   // JSON-RPC-style error object
}

message GenericNotification {
  string Method = 1;
  bytes Parameter = 2;           // JSON-serialized
}

message RPCError {
  int32 Code = 1;
  string Message = 2;
  bytes Data = 3;
}

message CancelOperationRequest {
  uint64 RequestIdentifierToCancel = 1;
}

message Empty {}
```

Common types used across messages:

```protobuf
message Position {
  uint32 Line = 1;
  uint32 Character = 2;
}

message Range {
  Position Start = 1;
  Position End = 2;
}

message Uri {
  string Value = 1;
}

message WorkspaceFolder {
  Uri Uri = 1;
  string Name = 2;
}

message CompletionItem { /* ... */ }
message Location { /* ... */ }
```

### Port Allocation 🔌

| Service       | Element    | Port    | Transport |
| ------------- | ---------- | ------- | --------- |
| Mountain Vine | `Mountain` | `50051` | TCP       |
| Cocoon Vine   | `Cocoon`   | `50052` | TCP       |
| Air Vine      | `Air`      | `50053` | TCP       |

All listeners bind to `[::1]` (not `0.0.0.0`). Environment overrides are
described in
[`Vine/Source/Library.rs`](https://github.com/CodeEditorLand/Vine/tree/Current/Source/Library.rs).

---

## Spine Extension Protocol 🔄

The `Spine` protocol is the extension host coordination layer built on top of
`Vine` `gRPC`. It implements an action/response pattern for extension-to-backend
communication.

### Action/Response Pattern 🔄

```mermaid
sequenceDiagram
    participant Extension as Extension code in Cocoon
    participant Shim as Cocoon vscode shim
    participant Spine as Spine protocol
    participant Mountain as Mountain ActionHandler
    participant Trait as Common trait impl

    Extension->>Shim: Call vscode API (e.g., openTextDocument)
    Shim->>Shim: Create ActionEffect
    Shim->>Spine: gRPC PerformAction(ActionRequest)
    Spine->>Mountain: Route to ActionHandler
    Mountain->>Trait: Execute action via Common trait implementation
    Trait-->>Mountain: Action result
    Mountain-->>Spine: ActionResponse { result, error }
    Spine-->>Shim: gRPC response
    Shim-->>Extension: Return result to extension
```

### ActionEffect Types 🧩

The `Spine` protocol encodes all possible extension actions as a discriminated
union:

```text
ActionEffect
    +-- ReadFile { path }
    +-- WriteFile { path, content }
    +-- DeleteFile { path }
    +-- ReadDirectory { path }
    +-- CreateDirectory { path }
    +-- Stat { path }
    +-- Rename { from, to }
    +-- Copy { from, to }
    +-- WatchFile { path }
    +-- OpenDialog { options }
    +-- SaveDialog { options }
    +-- ShowMessage { message, options }
    +-- ShowInputBox { options }
    +-- OpenExternal { url }
    +-- ExecuteProcess { command, args }
    +-- ExecuteCommand { command_id, args }
    +-- RegisterCommand { command_id, handler }
    +-- CreateTerminal { options }
    +-- WriteTerminal { id, data }
    +-- ReadClipboard { format }
    +-- WriteClipboard { text }
    +-- GetConfiguration { key }
    +-- SetConfiguration { key, value, target }
    +-- GetSecret { key }
    +-- SetSecret { key, value }
    +-- DeleteSecret { key }
    +-- CreateWebviewPanel { options }
    +-- SendWebviewMessage { id, message }
    // ... 80+ effect variants
```

### Routing 🔀

The historical `Cocoon` tier router (`ROUTING.md`) is gone. `Cocoon`'s
`MainContext` table is all `Relay` (565 methods, 0 `Upstream`, six authored
`Native` bootstrap replies); `Relay.ts` normalizes shape-aware calls into
Mountain's `GenericRequest`/`Track` dispatch. `Mountain` routes explicit method
names first and falls back to `Track` for `EffectClaims`-claimed methods (29
domains, 659 claim rows, 388 `MainThread` claims; all 565 `MainThread` methods
covered by 39 explicit `GenericRequest` routes + 526 `Track`-claimed).

---

## Connection Lifecycle 🔄

### Mountain-Cocoon Connection 🔌

**Bootstrap order (critical):** Cocoon's gRPC server (port 50052) binds beside
the ext-host socket listener before Cocoon attempts to connect to Mountain's
gRPC server (port 50051). Mountain allows a 30-second connection budget;
reversing this order causes Mountain to time out before Cocoon is ready to
accept the handshake. Mountain writes the workspace folders, extensions and
configuration it already knows to `CocoonInitData.json` in its app-data
directory and passes the path as `LAND_INIT_DATA_FILE`; Cocoon's `BuildInitData`
uses that file instead of synthesizing empty `InitData` (a missing/unreadable
file falls back to synthesis).

```mermaid
sequenceDiagram
    participant Mountain as Mountain
    participant Server as gRPC Server
    participant Cocoon as Cocoon sidecar
    participant Ext as Vanilla ext host (in-process)

    Mountain->>Mountain: Start gRPC server on 127.0.0.1:50051
    Mountain->>Mountain: Write CocoonInitData.json (folders, extensions, configuration)
    Mountain->>Cocoon: Spawn Node sidecar with LAND_INIT_DATA_FILE
    Cocoon->>Cocoon: Host extensionHostProcess.js in-process; start gRPC server on 50052
    Cocoon->>Ext: Ready -> BuildInitData (LAND_INIT_DATA_FILE) -> Initialized -> RPC
    Cocoon->>Mountain: Connect gRPC client to 127.0.0.1:50051
    Mountain->>Cocoon: Vine.CocoonService/ProcessMountainRequest (MainContext Relay)
    Cocoon-->>Mountain: GenericResponse
    Mountain->>Cocoon: configuration.changed / $deltaWorkSpaceFolders / $deltaExtensions
    Cocoon->>Ext: ExtHostContext proxies ($acceptConfigurationChanged, $acceptWorkspaceData, ...)
```

### Disconnection and Reconnection 🔄

```text
Network failure or Cocoon crash
    |
    v
Mountain detects stale connection (no activity within 30-second check window)
    |
    +---> Option 1: Restart Cocoon (default, up to 3 attempts)
    |       - Kill existing Cocoon process
    |       - Re-spawn from bootstrap-fork.js
    |       - Re-run initialization sequence
    |       - Restored state: configuration, open files
    |       - Lost state: extension-managed data, webview panels
    |
    +---> Option 2: Graceful degradation
            - Show reconnection notification in UI
            - Queue extension API calls
            - Reconnect when Cocoon restarts (user manually)
```

### Mountain-Air Connection 🔌

```text
Mountain starts
    |
    v
Mountain spawns Air binary
    |
    v
Air connects gRPC to 127.0.0.1:50053
    |
    +---> Sends Connect { services: [updater, indexer, crypto] }
    |
    v
Mountain registers Air services in AppState
    |
    v
Normal operation:
    - Mountain dispatches background work via PerformAction
    - Air responds with action results
    - Both sides maintain activity tracking
    - Staleness check every 30 seconds
```

---

## Health Monitoring 💓

### Heartbeat Protocol 💓

Both `gRPC` connections (`Mountain`-`Cocoon`, `Mountain`-`Air`) implement a
health monitoring protocol. Health is tracked via a per-connection
`ConnectionMetadata` struct in `Vine/Source/Client/Shared.rs`:

| Parameter                | Value                                   |
| ------------------------ | --------------------------------------- |
| Staleness check interval | 30 seconds (`HEALTH_CHECK_INTERVAL_MS`) |
| Max retry attempts       | 10 (`MAX_RETRY_ATTEMPTS`)               |
| Retry base delay         | 200 ms (`RETRY_BASE_DELAY_MS`)          |
| Connection timeout       | 30 seconds (`CONNECTION_TIMEOUT`)       |

Health is determined by three conditions in
`Vine/Source/Client/CheckSideCarHealth.rs`: the connection must be marked
`IsHealthy`, the `LastActivity` timestamp must not be older than
`HEALTH_CHECK_INTERVAL_MS` (30 seconds), and the `FailureCount` must not exceed
`MAX_RETRY_ATTEMPTS` (10). Failed connections are recorded via
`RecordSideCarFailure` which increments the counter and sets `IsHealthy` to
`false`; successful activity resets both via `UpdateSideCarActivity`.

### Diagnostic Logging 🪵

All connection state changes are logged via the `dev_log!` system at
`Mountain/Source/IPC/DevLog/`:

```text
[DEV:Vine] gRPC server listening on [::1]:50051
[DEV:Vine] Cocoon connected, handshake received
[DEV:Vine] Heartbeat OK (seq=142, latency=3ms)
[DEV:Vine] Heartbeat TIMEOUT (last: seq=147, 18s ago)
[DEV:Vine] Cocoon disconnected, restarting (attempt 1/3)
```

---

## Protocol Buffer Definitions 📁

### Current Location 📁

Protocol definitions currently reside in consuming components:

| File          | Location                                                                                                                                                           | Purpose                                                                                                |
| ------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------ |
| `Vine.proto`  | `Element/Vine/Proto/Vine.proto`                                                                                                                                    | Core `Mountain`<->`Cocoon` and renderer `gRPC` services                                                |
| `Grove.proto` | `Element/Grove/Proto/Grove.proto`                                                                                                                                  | Grove-specific WASM hosting extensions                                                                 |
| Server impl   | `Element/Mountain/Configuration/Source/Vine/`                                                                                                                      | Rust `gRPC` server (`tonic`, consumes Vine stubs; `RendererService` mounted in `Server/Initialize.rs`) |
| Client impl   | `Element/Cocoon/Source/Protocol/{Relay,Server}.ts`, `Element/Wind/Source/Service/GrpcChannelClient.ts`                                                             | TypeScript `gRPC` clients (Cocoon<->Mountain and renderer->Mountain)                                   |
| Route record  | `Element/Mountain/Configuration/Source/Route.rs` (mirrored by Vine `Route.rs`, Wind `Configuration/Route.ts` + `RouteCatalog.ts`, Cocoon `Configuration/Route.ts`) | Single Route/Variant record and R1-R43 catalog; presets, profiles and overlays preserved               |

### Code Generation ⚙️

Rust types are compiled from `.proto` files using `prost` and `tonic-build` at
compile time:

```rust
// Mountain/build.rs  (references Vine element's proto)
fn main() {
    tonic_build::configure()
        .compile(&["../Vine/Proto/Vine.proto"], &["../Vine/Proto"])
        .expect("Failed to compile protos");
}
```

The TypeScript side shares one hand-written generic proto3 codec and gRPC
framing module, `Element/Wind/Source/Transport/Codec.ts` (imported by Cocoon's
`Protocol/Relay.ts` and `Protocol/Server.ts` as
`@codeeditorland/wind/Target/Transport/Codec.js` and by Wind's
`Service/GrpcChannelClient.ts`); there is no generated TypeScript proto tree.

---

## Security 🛡️

`gRPC` connections are loopback-only on every route except the explicit `Remote`
routes (R12/R20/R28/R38), where `Vine::Route::Policy` requires a session token,
TLS (`MOUNTAIN_ENABLE_TLS`) and `LoopbackOnly=false`.

| Aspect        | Implementation                                                              |
| ------------- | --------------------------------------------------------------------------- |
| Transport     | TCP loopback by default; `Remote` policy allows non-loopback with TLS       |
| Auth          | Per-session token (`VINE_AUTH_TOKEN` / `x-vine-auth-token` metadata header) |
| Encryption    | Optional on loopback, required on `Remote` routes (`MOUNTAIN_ENABLE_TLS`)   |
| Port binding  | Loopback (`127.0.0.1`) unless the route policy allows remote                |
| DNS isolation | All non-localhost traffic blocked by `Mist`                                 |
| Timeout       | 30-second staleness check                                                   |
| Backpressure  | `gRPC` flow control + bounded channels                                      |

---

## Related Documentation 📋

- [Architecture](Architecture.md) - System architecture
- [BuildPipeline](BuildPipeline.md) - Build pipeline
- [EditorCore](EditorCore.md) - Editor workbench
- [Polyfills](Polyfills.md) - Compatibility shims
- [RustInfrastructure](RustInfrastructure.md) - `Rust` backend components
- [Building](Building.md) - Build instructions
- [Workflow/ApplicationStartupAndHandshake](Workflow/ApplicationStartupAndHandshake.md)
- [Workflow/CreatingAndInteractingWithAWebviewPanel](Workflow/CreatingAndInteractingWithAWebviewPanel.md)

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)

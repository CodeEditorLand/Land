# Inter-Component Protocol

This document specifies the communication protocols used between
[**Land**][Land] 🏞️ components. It covers the `gRPC` service definitions
([`Vine`][Vine] 🌿 protocol), the `Tauri` IPC mechanism, the `MainContext` Relay
and Reverse paths, the [`Grove`][Grove] 🌳 Spine extension-registration channel,
and connection lifecycle management.

[**Land**][Land] 🏞️ comprises 17 Elements; [`Rest`][Rest] ⛱️ owns the compiled
VS Code tree consumed by [`Cocoon`][Cocoon] 🦋 and [`Sky`][Sky] 🌌.
[`Maintain`][Maintain] 💪🏻 owns the build/update/format CLI, while each Element
keeps its own build/smoke scripts (`prepublishOnly.sh`, and `Run.sh` where
present). Telemetry is OTLP-only and dev opt-in: [`Mountain`][Mountain] ⛰️,
[`Cocoon`][Cocoon] 🦋 and the renderer emit spans, and release builds compile
telemetry out. `.env.Land.Telemetry` exposes `Pipe` (default
`http://127.0.0.1:4318`), `Emit`, `Capture`, `Trace` and `Record` (`0`); the
tracked overlay sets `Emit=false`, `Capture=false` and an empty `Trace`.
Provider and [`Cocoon`][Cocoon] 🦋 fallbacks are `Emit=true`, `Capture=true` and
`Trace=all`; [`Common`][Common] 🧑🏻‍🏭's runtime loader falls back to
`false`/`false`. `Record` gates [`Mountain`][Mountain] ⛰️'s dev-log file sink.

---

## Table of Contents 📑

1. [Protocol Overview](#protocol-overview)
2. [Tauri IPC](#tauri-ipc)
3. [Vine gRPC Protocol](#vine-grpc-protocol)
4. [Grove Extension Protocol (Spine)](#grove-extension-protocol-spine)
5. [Connection Lifecycle](#connection-lifecycle)
6. [Health Monitoring](#health-monitoring)
7. [Protocol Buffer Definitions](#protocol-buffer-definitions)
8. [Security](#security)
9. [Related Documentation](#related-documentation)

---

## Protocol Overview 🔌

[**Land**][Land] 🏞️ uses three communication protocols operating at different
abstraction levels:

| Protocol                    | Transport            | Layer       | Components                                                                                      | Purpose                            |
| --------------------------- | -------------------- | ----------- | ----------------------------------------------------------------------------------------------- | ---------------------------------- |
| `Tauri` IPC                 | In-process IPC       | Application | [`Wind`][Wind] 🍃/[`Sky`][Sky] 🌌 <-> [`Mountain`][Mountain] ⛰️                                 | UI-backend communication           |
| `gRPC` ([`Vine`][Vine] 🌿)  | TCP localhost        | Service     | [`Cocoon`][Cocoon] 🦋 <-> [`Mountain`][Mountain] ⛰️, [`Air`][Air] 🪁 <-> [`Mountain`][Mountain] | Inter-service RPC                  |
| [`Grove`][Grove] 🌳 `Spine` | JSON command channel | Extension   | [`Grove`][Grove] <-> [`Mountain`][Mountain] ⛰️                                                  | Service registration and heartbeat |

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

    subgraph SpineProto[Grove Spine]
        ActionResp[Service registration and heartbeat commands]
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

The `TierIPC` environment variable controls how [`Wind`][Wind] 🍃 (and
[`Sky`][Sky] 🌌 through it) routes Tauri IPC calls at runtime. No rebuild is
required to switch tiers.

| Value                     | Behaviour                                                                                                                       |
| ------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| [`Mountain`][Mountain] ⛰️ | All calls route to [`Mountain`][Mountain] (default)                                                                             |
| `NodeDeferred`            | [`Mountain`][Mountain] ⛰️ first; on miss or `undefined` result, falls back to [`Cocoon`][Cocoon] 🦋 via `cocoon:request` bridge |
| `Node`                    | All calls bypass [`Mountain`][Mountain] ⛰️ and route directly to [`Cocoon`][Cocoon] 🦋 via `cocoon:request`                     |

Both [`Cocoon`][Cocoon] 🦋 bridges are dispatched by [`Mountain`][Mountain] ⛰️'s
`MountainIPCInvoke` handler
(`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs`):

- `cocoon:notify`
  (`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Cocoon/Notify.rs`)
  sends a one-way `SendNotification` to `cocoon-main` (method in slot 0, payload
  in slot 1) and answers `null`;
- `cocoon:request`
  (`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Cocoon/Request.rs`)
  waits up to 5 s for `cocoon-main` to connect, sends a request with a 30 s
  reply timeout and returns the reply.

On the [`Cocoon`][Cocoon] 🦋 side the method name is resolved by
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
`ExtHost*$*`/`ExtHostTaskService$*` alias. [`Mountain`][Mountain] ⛰️ senders
exist for status-bar static entries (startup replay), output visibility
(reveal/close/dispose report the remaining visible channel), webview
`$onMissingCsp` (HTML scan), `$onDidChangeActiveNativeWindowHandle` (window
focus events), `$acceptWorkspaceFolderLocations` (folder locations request and
folder updates), canonical-URI (`WorkspaceProvider.ProvideCanonicalURI`) and
`$handleTextSearchResult`: the `findTextInFiles` generic-request handler (the
Relay wire of `MainThreadWorkspaceShape.$startTextSearch`, owned by the Mountain
`RPC/Cocoon/CocoonService/Protocol/GenericRequest/FindTextInFiles.rs` handler)
runs Mountain's `TextSearch` and streams one `{ requestId, result: IFileMatch }`
notification per matched file to `ExtHostWorkspace$handleTextSearchResult`,
answering the `ITextSearchComplete` shape. The remaining callbacks are
stock-renderer/runtime-owned rather than missing [`Mountain`][Mountain] ⛰️
senders: `MainThreadTask` calls
`$resolveTask`/`$resolveVariables`/`$findExecutable`/`$jsonTasksSupported` on
the native raw path and Sky's non-native task bridge reaches
`$resolveVariables`/ `$findExecutable` through Cocoon's dynamic `cocoon:request`
bridge (Mountain's `tasks:*` family is Node-tier with no native task resolver);
the workbench `ITaskService` and Sky task bridge own the problem-matcher
notifications; and `MainThreadShare` owns `$provideShare` (Rest's
telemetry-consent rewrite forces `workbench.experimental.share.enabled` off and
Mountain stores the share registrations only). The edit-session-identity
callbacks are sent from `AnnounceWorkspaceFolderIdentity` on folder additions.
Main-window focus/active state is tracked: `WorkspaceState::SetWindowFocused`
records Tauri `WindowEvent::Focused` events,
`Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Close.rs` sends
`ExtHostWindow$onDidChangeWindowFocus` /
`ExtHostWindow$onDidChangeWindowActive`, and `$getInitialState`
(`Element/Cocoon/Source/Protocol/MainContext.ts` ->
`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/WindowUI.rs`)
reads the recorded state. The editor-inset callbacks
(`ExtHostEditorInsets$*`/`editorInsets.*`), the bare
`$acceptEditorTabModel`/`$acceptTabGroupUpdate`/`$acceptTabOperation` aliases
and the extension test-runner requests
(`$extensionTestsExecute`/`$test_latency`/`$test_up`/`$test_down`) are mapped;
the reverse tables hold 347 notifications and 341 requests (684 distinct keys).
The canonical-URI/edit-session-identity senders, comments viewlet, terminal
shell-integration nonce, editor-inset paint and quick-input hide bridge depth
are present. The `sky://editor/tab-close` / `sky://editor/tab-group-close` close
intent is handled by [`Sky`][Sky] 🌌 through `EditorGroups`; tab `AnyInputDTO`
descriptors map to `TabInputKind` by `EditorFlow`;
`WorkspaceSymbolProviderRegistry` is exposed for quick open; comments snapshot
replay works (`sky:comments:snapshot` -> `CommentsProvider::CommentsSnapshot`);
notebook editor-properties/document change forwarding works; `{ light, dark }`
tree icon preservation works (`iconDark`); and the [`Air`][Air] 🪁 Ed25519
update verifier fails closed. The reverse route tables hold 347 notifications,
341 requests and 684 distinct keys. The committed Phase 1a derived parity
manifest `Element/Cocoon/Source/Protocol/Generated/ReverseRoutes.ts` (688 rows,
684 distinct keys) is rendered by `Maintain Codegen Reverse` from the policy's
authored tables plus [`Rest`][Rest] ⛱️ proxies/schemas and a sender scan;
`Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts` holds the generated
`RouteFacts` output alongside `RouteKeyGroups` (407), `RouteBindings` (207) and
`RouteKindOverrides` (49); `Element/Cocoon/Test/Protocol/ReverseRoutes.test.ts`
checks parity with the live tables. `env.openExternal` routes external schemes
(`http`/`https`/`mailto`/…) straight to [`Mountain`][Mountain] ⛰️'s
`NativeHost/OpenExternal` without a [`Sky`][Sky] 🌌 UI request, while
`file`/`untitled` open through `sky://editor/openDocument` and [`Sky`][Sky] 🌌's
`_workbench.open`; `showTextDocument` normalizes `[uri, options]`/object
payloads (0-based `position` to 1-based `viewColumn`), replies with the
workbench `editorId` and the URI/view column/preserve focus, and
[`Cocoon`][Cocoon] 🦋's `Relay` maps the URI reply to the ext-host
`land-editor-<n>` id; message actions keep their order and return the numeric
`handle`/index or `null` on dismissal; `debug.removeBreakpoints` matches by
preserved id, then URI + line or column (or function/data identity); and
notebook cell status-bar `cacheId`s are released through
`ExtHostNotebook$releaseNotebookCellStatusBarItems`. The `sky://` catalog holds
182 wires, including the four
`sky://notebook/kernel-registered|updated|removed|affinity` channels and
[`Sky`][Sky] 🌌's `INotebookKernelService` registration plus
`ExtHostNotebookKernels$executeCells`/`$cancelCells` execution bridge; workbench
notebook cell edits are forwarded through
`ExtHostNotebookDocuments$acceptModelChanged` and kind-1 `ModelChange`
cell-output `valueBytes` is revived in the [`Cocoon`][Cocoon] 🦋 override;
`ExtHostComments$provideCommentingRanges` ranges are cached per
controller/document with notebook-cell handling; dialog options are mapped
end-to-end for `open`/`save`/`input`/`message` (filters/`filterList` and
`properties` aliases, `UriComponents` replies, modal prompt); init-data
`appLanguage`/`appUriScheme` resolve through
`ResolveLanguage`/`ResolveURIScheme`; the terminal default profile is sent at
init (`SendDefaultProfileAtInit`, `land.default`, `DefaultProfilePhase`);
`UriComponents` replies include on-demand tunnel resolution for `asExternalUri`;
SCM provider, group and resource state is owned by the stock renderer
`MainThreadSCM` (`Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/SCM.ts`
declares `SkySCMAdapter` Owner `StockRenderer` with empty `SkySCMChannels`;
`Element/Mountain/Configuration/Source/Command/SourceControlManagement/Status/GetAllSourceControlManagementState.rs`
returns empty maps, and
`Element/Mountain/Configuration/Source/VSCodeAPI/scm/createSourceControl.rs` is
the pure `createSourceControl` decision tile;
`UpdateSourceControl`/`RegisterInputBox` are only declared on `Common`'s
`SourceControlManagement::Provider` trait at
`Element/Common/Configuration/Source/Services/Project/SourceControlManagement/Provider.rs`
with no Mountain implementation); Linux `notify-send` runs for
`nativeHost:showToast`; [`Maintain`][Maintain] 💪🏻 updater `.sig` minisign key
ids, certificate-store thumbprints and API-key notarization are verified;
[`Cocoon`][Cocoon] 🦋 Relay state is reset on port close; and the stub `vsda` is
omitted from the [`Rest`][Rest] ⛱️ runtime. Unmapped methods answer explicit
`Cocoon:Reverse:UnmappedRequest/Notification:<method>` errors.

Limits: kernel selection/execution stay workbench-owned in [`Sky`][Sky] 🌌; the
[`Cocoon`][Cocoon] 🦋 override revives only kind-1 `ModelChange` and kinds 8/9
output items; the notebook execution projection handles `updateExecution`
outputs (`editType` 1/2) and execution state (`editType` 3) into stored cells,
writes the merged state to the cell's `executionSummary`, emits kind 8/9/12 raw
events, mirrors `completeExecution` completion fields, and registers a minimal
synthetic document for an unknown `createExecution` URI (see
`VSCode-API-Coverage-Matrix.md`); the commenting-range cache is cleared by
model-content changes, `updateCommentingRanges` and snapshot refreshes;
`asExternalUri` tunnel resolution rewrites only the URI authority and ignores
`allowTunneling: false`; native dialog handlers ignore `buttonLabel`; and Linux
`notify-send` needs libnotify plus a notification daemon/DBus session.

Provider and bridge limits are explicit and intentional.
`Common::Workbench::IPC::Provider::IPCProviderTrait` exposes notification and
request/reply only, so [`Mountain`][Mountain] ⛰️'s `IPCProvider` does not expose
payload-chunk streaming or sidecar-to-main requests ([`Vine`][Vine] 🌿's
multiplexer provides transport-level streaming and `Vine::Server` handles
sidecar-to-main requests; provider-level streaming needs a proto/trait
extension). Webview custom protocols are navigation-policy state, Tauri 2.13
exposes no screenshot/thumbnail API, and offline mode is provider state plus a
content-script event. [`Air`][Air] 🪁 runs native-executable plugin entries
only; JavaScript/TypeScript/WASM and other non-executable entries are
manifest-only and their lifecycle hooks refuse explicitly.
[`Cocoon`][Cocoon] 🦋's reverse limits: `test.startContinuousRun` is capped by
the 30 s `cocoon:request` timeout (the per-request token cancels the ext-host
run), a token in a non-final argument position (e.g. `tree.handleDrop`)
serializes as a plain cancellation object, a keys-only `configuration.change` is
acknowledged without firing `onDidChangeConfiguration`, and
`$deltaWorkSpaceFolders` without a `workspace` field needs a workspace seeded
from `LAND_INIT_DATA_FILE`. Chat and language-model state is intentionally not
forwarded to [`Sky`][Sky] 🌌: no `sky://chat/*` or `sky://languageModel/*`
channel exists because [`Sky`][Sky] 🌌 has no chat/LM UI bridge; the workbench
reads its own services and the ext-host callbacks travel through
[`Cocoon`][Cocoon] 🦋 reverse routes.

Individual subsystems have their own tier constants (e.g. `TierTerminal`,
`TierStorage`, `TierSearch`) baked at compile time from `.env.Land`. A runtime
shell export (e.g. `export TierStorage=Node`) overrides the baked value without
a rebuild. The active tier for each subsystem is logged at boot by
`Element/Mountain/Configuration/Source/LandFixTier.rs`.

### Commands (Request-Response) 💻

[`Wind`][Wind] 🍃 invokes [`Mountain`][Mountain] ⛰️ handlers through
`@tauri-apps/api` `invoke()`. Every request goes through the `MountainIPCInvoke`
Tauri command with `{ method, params, correlationID? }`; the method string is
the channel wire name.

**Wind-side invocation:**

```typescript
import { invoke } from "@tauri-apps/api/core";

const content: Uint8Array = await invoke("MountainIPCInvoke", {
	method: "file:readFile",
	params: [{ path: "/Users/user/Documents/example.ts" }],
});
```

**Mountain-side handler:**

Typed Tauri commands remain registered beside `MountainIPCInvoke`; the generic
entry point dispatches method strings through
`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs`.

```rust
#[command]
pub async fn MountainProvideHover(
    application_handle: AppHandle<Wry>,
    uri: String,
    position: Value,
) -> Result<Value, String> {
    Hover::ProvideHoverImpl(application_handle, uri, position).await
}
```

### Command Catalog 💻

All commands are dispatched through the single Tauri command `MountainIPCInvoke`
with `{ method: string, params: any[] }`. The method string corresponds to the
channel wire name defined in
`Element/Common/Configuration/Source/Workbench/IPC/Channel.rs`.

Tauri v2's IPC authority gates app commands through
`Element/Mountain/permissions/default.toml`, which allows **110 app commands**
(source of truth: the `invoke_handler` block in
`Element/Mountain/Configuration/Source/Binary/Main/Entry/Window.rs`).
`Element/Mountain/tauri.conf.json` aligns its CSP with [`Sky`][Sky] 🌌's shared
`Element/Sky/Source/Function/CSP.ts`; the production bundle keeps
`externalBin: ["Binary/node"]`, keeps `createUpdaterArtifacts: false` in the
tracked config (Maintain's Tauri config override emits
`createUpdaterArtifacts: true` with `plugins.updater` from the single
`binary.updater` owner only when enabled with a non-empty pubkey and endpoints),
and uses the Cargo/Tauri defaults for command manifests.

#### Encryption

| Command              | Parameters             | Returns  | Purpose                                                                    |
| -------------------- | ---------------------- | -------- | -------------------------------------------------------------------------- |
| `encryption:encrypt` | `[plaintext: string]`  | `string` | AES-256-GCM encryption; key is SHA-256 of machine UUID, cached per-process |
| `encryption:decrypt` | `[ciphertext: string]` | `string` | Symmetric decryption; used by extension context `secrets` API              |

The encryption key is derived once per process in
`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Encryption/Key.rs`
using `SHA-256("Land-Encryption-v1" + machine_id)`. Returns an empty string on
failure rather than throwing, so callers treat a corrupt blob as "no stored
secret".

#### File System

| Command          | Parameters                            | Returns      | Purpose                                                                       |
| ---------------- | ------------------------------------- | ------------ | ----------------------------------------------------------------------------- |
| `file:watch`     | `[path: string, options?]`            | `void`       | Register a file watcher via `FileWatcherProvider`                             |
| `file:unwatch`   | `[path: string]`                      | `void`       | Deregister a file watcher                                                     |
| `file:open`      | `[path: string, opts?]`               | `number`     | Open a file descriptor; fd is tracked in [`Mountain`][Mountain] ⛰️'s fd table |
| `file:close`     | `[fd: number]`                        | `void`       | Close a tracked file descriptor                                               |
| `file:stat`      | `[path: string]`                      | `FileStat`   | Stat a path                                                                   |
| `file:readFile`  | `[path: string]`                      | `Uint8Array` | Read file (VS Code native path)                                               |
| `file:readdir`   | `[path: string]`                      | `DirEntry[]` | List directory entries                                                        |
| `file:writeFile` | `[path: string, content: Uint8Array]` | `void`       | Write file                                                                    |
| `file:delete`    | `[path: string, opts?]`               | `void`       | Delete file or directory; fires `$acceptDidDeleteFiles`                       |
| `file:rename`    | `[from: string, to: string]`          | `void`       | Rename/move file; fires `$acceptDidRenameFiles`                               |
| `file:mkdir`     | `[path: string]`                      | `void`       | Create directory; fires `$acceptDidCreateFiles`                               |
| `file:copy`      | `[from: string, to: string]`          | `void`       | Copy file                                                                     |
| `file:cloneFile` | `[from: string, to: string]`          | `void`       | Clone file (reflink where supported); fires `$acceptDidCreateFiles`           |
| `file:realpath`  | `[path: string]`                      | `string`     | Resolve symlinks                                                              |
| `file:exists`    | `[path: string]`                      | `boolean`    | Check existence                                                               |

`file:open` / `file:close` are classified as high-frequency and short-circuit
the [`Echo`][Echo] 📣 scheduler.

#### Terminal

| Command                            | Parameters                             | Returns       | Purpose                                                                                                                                                              |
| ---------------------------------- | -------------------------------------- | ------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `localPty:createProcess`           | `[shellLaunchConfig, cols, rows, ...]` | `{ id, pid }` | Spawn a PTY process; returns its internal id and OS PID                                                                                                              |
| `localPty:resize`                  | `[id, cols, rows]`                     | `void`        | Resize PTY via SIGWINCH                                                                                                                                              |
| `localPty:attachToProcess`         | `[id: number]`                         | `{ id, pid }` | Reconnect workbench to an existing live PTY after window reload                                                                                                      |
| `localPty:detachFromProcess`       | `[id: number]`                         | `void`        | Detach the workbench from a PTY without killing the process                                                                                                          |
| `localPty:reviveTerminalProcesses` | `[states: TerminalState[]]`            | `void`        | Re-spawn terminals from serialised state after reload; populates id-remap table                                                                                      |
| `localPty:shellExecutionStart`     | `[{ id, commandLine, cwd }]`           | `void`        | Fired by [`Sky`][Sky] 🌌 on OSC 633 ;C (command output begins); forwards `$acceptTerminalShellExecutionStart` to [`Cocoon`][Cocoon] 🦋                               |
| `localPty:shellExecutionEnd`       | `[{ id, commandLine, cwd, exitCode }]` | `void`        | Fired by [`Sky`][Sky] 🌌 on OSC 633 ;D (command finished); fans out `$acceptTerminalShellExecutionEnd` and `$acceptExecutedTerminalCommand` to [`Cocoon`][Cocoon] 🦋 |
| `localPty:freePortKillProcess`     | `[port: number]`                       | `void`        | Find process owning a port (lsof) and SIGKILL it                                                                                                                     |
| `localPty:getDefaultShell`         | `[]`                                   | `string`      | Return the user's default login shell path                                                                                                                           |
| `localPty:getEnvironment`          | `[]`                                   | `object`      | Return the login-shell environment variables                                                                                                                         |
| `localPty:getProfiles`             | `[includeDetected?]`                   | `Profile[]`   | List available shell profiles                                                                                                                                        |
| `terminal:create`                  | `[options]`                            | `{ id }`      | Create a terminal tab (calls `TerminalProvider`)                                                                                                                     |
| `terminal:sendText`                | `[id, text]`                           | `void`        | Write text to terminal PTY                                                                                                                                           |
| `terminal:show`                    | `[id]`                                 | `void`        | Reveal terminal tab in UI                                                                                                                                            |
| `terminal:hide`                    | `[id]`                                 | `void`        | Hide terminal tab                                                                                                                                                    |
| `terminal:dispose`                 | `[id]`                                 | `void`        | Destroy terminal and PTY                                                                                                                                             |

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
> (`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/NativeHost/Host/Process/HostMisc.rs`):
> `showToast` uses `osascript` on macOS, a WinRT toast through PowerShell on
> Windows and `notify-send` (libnotify) on Linux; it reports `supported: false`
> when the platform helper is missing or fails, and `clicked` is always `false`.
> `syncSystemWideKeybindings` registers no global shortcuts and reports every
> requested binding as failed. `startTracing` and `profileRenderer` are explicit
> unsupported refusals (no renderer trace or V8 CPU-profiling backend).
> `readProxyConfigWithPackage`/`resolveProxyWithPackage` are macOS-only and
> `windowsGetStringRegKey` is Windows-only; other hosts return an explicit
> error. Deep-link OS protocol registration
> (`Element/Mountain/Configuration/Source/Binary/Host/DeepLink/Register.rs`,
> opt-in `RegisterProtocol`) writes `HKCU\Software\Classes` through `reg.exe` on
> Windows only; macOS `CFBundleURLTypes` and Linux `.desktop` MIME registration
> are reported as not implemented.

#### Language

| Command                             | Parameters                 | Returns              | Purpose                                                                                                                             |
| ----------------------------------- | -------------------------- | -------------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| `language:provideInlineCompletions` | `[uri, position, context]` | `InlineCompletion[]` | Request inline completion items via `LanguageFeatureProviderRegistry`; used by [`Sky`][Sky] 🌌's Monaco `InlineCompletionsProvider` |
| `language:getLanguages`             | `[]`                       | `string[]`           | Return all registered Monaco language IDs                                                                                           |

#### Other Core Commands

| Command                                                                                                                                                                                    | Purpose                                                                                                                                                                                                                                                                                                                            |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `commands:execute`                                                                                                                                                                         | Execute a registered VS Code command by ID                                                                                                                                                                                                                                                                                         |
| `configuration:get`                                                                                                                                                                        | Read a configuration value                                                                                                                                                                                                                                                                                                         |
| `configuration:update`                                                                                                                                                                     | Write a configuration value                                                                                                                                                                                                                                                                                                        |
| `storage:get` / `storage:set` / `storage:delete`                                                                                                                                           | Key-value storage backed by [`Mountain`][Mountain] ⛰️'s `StorageProvider`                                                                                                                                                                                                                                                          |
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
| `search:findFiles` / `search:findInFiles`                                                                                                                                                  | File search (routes to [`Cocoon`][Cocoon] 🦋 when `TierSearch=Node`)                                                                                                                                                                                                                                                               |
| `update:checkForUpdates` / `update:downloadUpdate` / `update:applyUpdate` / `update:quitAndInstall` / `update:_applySpecificUpdate` / `update:_getInitialState` / `update:isLatestVersion` | Update service backed by the GitHub release feed; apply/quit select the highest-version cached installer (refusing one not newer than the running build), `_applySpecificUpdate` stages and opens the chosen package, all three verify cache containment and an optional `.sha256` sidecar, and `quitAndInstall` requests app exit |
| `auth:getSessions` / `auth:createSession` / `auth:removeSession`                                                                                                                           | Authentication (routes to [`Cocoon`][Cocoon] 🦋)                                                                                                                                                                                                                                                                                   |
| `tasks:executeTask` / `tasks:getTasks`                                                                                                                                                     | Task execution (routes to [`Cocoon`][Cocoon] 🦋)                                                                                                                                                                                                                                                                                   |
| `scm:createSourceControl` / `scm:getSourceControls`                                                                                                                                        | Source control management                                                                                                                                                                                                                                                                                                          |
| `debug:startDebugging` / `debug:getSessions` / `debug:addBreakpoints`                                                                                                                      | Debug session management                                                                                                                                                                                                                                                                                                           |

> The full channel enum is defined in
> `Element/Common/Configuration/Source/Workbench/IPC/Channel.rs` (Rust) and
> mirrored in `Element/Wind/Source/IPC/Channel.ts` (TypeScript). Both must be
> kept in lockstep - adding a channel to one requires adding it to the other.

### Events (Push from [`Mountain`][Mountain] ⛰️) 📢

[`Mountain`][Mountain] ⛰️ emits events that [`Wind`][Wind] 🍃/[`Sky`][Sky] 🌌
listen to via `@tauri-apps/api/event`:

```typescript
import { listen } from "@tauri-apps/api/event";

const unlisten = await listen("configuration-changed", (event) => {
	// event.payload contains the changed configuration keys
	updateLocalConfiguration(event.payload);
});
```

### Event Catalog 📢

| Event                   | Payload                          | Direction                                      | Purpose                             |
| ----------------------- | -------------------------------- | ---------------------------------------------- | ----------------------------------- |
| `configuration-changed` | `{ keys: string[] }`             | [`Mountain`][Mountain] ⛰️ -> [`Wind`][Wind] 🍃 | Configuration updates               |
| `extension-activated`   | `{ id: string }`                 | [`Mountain`][Mountain] ⛰️ -> [`Wind`][Wind] 🍃 | Extension activation notification   |
| `terminal-data`         | `{ id: number, data: string }`   | [`Mountain`][Mountain] ⛰️ -> [`Wind`][Wind] 🍃 | Terminal output streaming           |
| `file-changed`          | `{ path: string, type: string }` | [`Mountain`][Mountain] ⛰️ -> [`Wind`][Wind] 🍃 | File system watcher notification    |
| `theme-changed`         | `{ theme: string }`              | [`Mountain`][Mountain] ⛰️ -> [`Wind`][Wind] 🍃 | Color theme change                  |
| `window-state-changed`  | `{ state: string }`              | [`Mountain`][Mountain] ⛰️ -> [`Wind`][Wind] 🍃 | Window maximize/minimize/fullscreen |

### Serialization 🔬

`Tauri` IPC uses JSON serialization with the following conventions:

- **Strings** are UTF-8 encoded
- **Numbers** are JSON numbers (f64), deserialized to appropriate `Rust` types
- **Binary data** is `Vec<u8>` / `Uint8Array`, serialized as JSON number arrays
  for small payloads, or via custom serializer for large files
- **Complex types** are serialized through serde `Serialize`/`Deserialize`
  traits

---

## [`Vine`][Vine] 🌿 gRPC Protocol 🔌

[`Vine`][Vine] 🌿 defines the `gRPC` service contracts for
[`Mountain`][Mountain] ⛰️-[`Cocoon`][Cocoon] 🦋 and
[`Mountain`][Mountain] ⛰️-[`Air`][Air] 🪁 communication. The canonical
definition lives at `Element/Vine/Proto/Vine.proto`;
`Element/Vine/Configuration/Build.rs` compiles it with `tonic_prost_build` and
emits the `Rust` stubs consumed by [`Mountain`][Mountain] ⛰️,
[`Cocoon`][Cocoon] 🦋 and [`Air`][Air] 🪁.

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

Used for [`Cocoon`][Cocoon] 🦋 -> [`Mountain`][Mountain] ⛰️ communication:

| RPC                      | Direction                                          | Trigger         | Purpose                                         |
| ------------------------ | -------------------------------------------------- | --------------- | ----------------------------------------------- |
| `ProcessCocoonRequest`   | [`Cocoon`][Cocoon] 🦋 -> [`Mountain`][Mountain] ⛰️ | Per API call    | Generic request-response for commands / queries |
| `SendCocoonNotification` | [`Cocoon`][Cocoon] 🦋 -> [`Mountain`][Mountain] ⛰️ | State change    | Fire-and-forget event from extension host       |
| `CancelOperation`        | [`Cocoon`][Cocoon] 🦋 -> [`Mountain`][Mountain] ⛰️ | User cancels    | Cancel an in-flight operation                   |
| `OpenChannelFromCocoon`  | [`Cocoon`][Cocoon] 🦋 -> [`Mountain`][Mountain] ⛰️ | After handshake | Bidirectional multiplexed stream                |

### Service: CocoonService 🌐

Used for [`Mountain`][Mountain] ⛰️ -> [`Cocoon`][Cocoon] 🦋 communication.
`Element/Vine/Proto/Vine.proto` declares exactly four RPCs:

| RPC                        | Direction                                          | Trigger         | Purpose                                 |
| -------------------------- | -------------------------------------------------- | --------------- | --------------------------------------- |
| `ProcessMountainRequest`   | [`Mountain`][Mountain] ⛰️ -> [`Cocoon`][Cocoon] 🦋 | Per API call    | Generic request-response from backend   |
| `SendMountainNotification` | [`Mountain`][Mountain] ⛰️ -> [`Cocoon`][Cocoon] 🦋 | Backend event   | Fire-and-forget notification to sidecar |
| `CancelOperation`          | [`Mountain`][Mountain] ⛰️ -> [`Cocoon`][Cocoon] 🦋 | Backend cancel  | Cancel an in-flight extension operation |
| `OpenChannelFromMountain`  | [`Mountain`][Mountain] ⛰️ -> [`Cocoon`][Cocoon] 🦋 | After handshake | Bidirectional multiplexed stream        |

> [!NOTE] `Element/Vine/Proto/Vine.proto` declares four generic RPCs on
> `CocoonService`. `MainContext` methods are relayed through
> `ProcessMountainRequest` (and the `OpenChannelFromMountain` stream); provider
> registration and requests use the generic
> `GenericNotification`/`GenericRequest` envelopes. The typed handler modules
> under
> `Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Handler/` are
> reference-only; the only typed handlers with a live caller are
> `Initialization::CancelOperation` (the `cancel_operation` RPC) and
> `Terminal::ResizeTerminal` (reached from the `terminal.resize` notification
> through `GenericNotification::TerminalResize`).
> `Element/Sky/Source/Function/Generated/SkyChannels.ts` records each channel's
> `EmittedFrom` sources, and the live dispatch routes only
> `terminal.sendText|show|hide|dispose`, while terminal open/close reaches the
> workbench through the [`Cocoon`][Cocoon] 🦋 reverse
> `$acceptTerminalOpened`/`$acceptTerminalClosed` callbacks. The webview
> find-in-frame rows name their live
> `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Editor/Webview.rs`
> emitter.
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

Used for the renderer ([`Sky`][Sky] 🌌 / [`Wind`][Wind] 🍃) ->
[`Mountain`][Mountain] ⛰️ path. `Element/Vine/Proto/Vine.proto` declares exactly
five generic RPCs (no typed per-method handler); [`Wind`][Wind] 🍃's
`gRPCChannelClient` selects it only for `Transport=VinegRPC|VinegRPCWeb`, while
the Tauri invoke transport stays the default:

| RPC          | Direction                                | Trigger         | Purpose                                                        |
| ------------ | ---------------------------------------- | --------------- | -------------------------------------------------------------- |
| `Call`       | `Renderer` -> [`Mountain`][Mountain] ⛰️  | Per API call    | Generic request-response (stubs, tiers and routing shared)     |
| `Notify`     | `Renderer` -> [`Mountain`][Mountain] ⛰️  | State change    | Fire-and-forget notification                                   |
| `Cancel`     | `Renderer` -> [`Mountain`][Mountain] ⛰️  | User cancels    | Cancel an in-flight request by `RequestIdentifier`             |
| `OpenStream` | `Renderer` <-> [`Mountain`][Mountain] ⛰️ | After connect   | Bidirectional multiplexed `Envelope` channel                   |
| `Watch`      | [`Mountain`][Mountain] ⛰️ -> `Renderer`  | Event subscribe | Server-streaming event subscription; `Method` filters channels |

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

[`Common`][Common] 🧑🏻‍🏭 types used across messages:

```protobuf
message Position {
  uint32 Line = 1;
  uint32 Character = 2;
}

message Range {
  Position Start = 1;
  Position End = 2;
}

message URI {
  string Value = 1;
}

message WorkspaceFolder {
  URI URI = 1;
  string Name = 2;
}

message CompletionItem { /* ... */ }
message Location { /* ... */ }
```

### Port Allocation 🔌

| Service                                     | Element                | Port    | Transport |
| ------------------------------------------- | ---------------------- | ------- | --------- |
| [`Mountain`][Mountain] ⛰️ [`Vine`][Vine] 🌿 | [`Mountain`][Mountain] | `50051` | TCP       |
| [`Cocoon`][Cocoon] 🦋 [`Vine`][Vine] 🌿     | [`Cocoon`][Cocoon]     | `50052` | TCP       |
| [`Air`][Air] 🪁 [`Vine`][Vine] 🌿           | [`Air`][Air]           | `50053` | TCP       |

[`Vine`][Vine] 🌿's default addresses are loopback (`[::1]:50051`,
`[::1]:50052`, `[::1]:50053`). Runtime overrides are described in
[`Element/Vine/Configuration/Source/Library.rs`][VineLibrarySource].

---

## [`Grove`][Grove] 🌳 Extension Protocol (Spine) 🔄

[`Grove`][Grove] 🌳 registers itself with [`Mountain`][Mountain] ⛰️ over the
Spine JSON command channel. [`Mountain`][Mountain] ⛰️ dispatches the `grove:*`
family in
`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Grove.rs`;
the registry is in-memory for the process lifetime, with a TTL sweep on the next
registry command.

### Service Registration 🔄

```mermaid
sequenceDiagram
    participant Grove as Grove (WASM extension host)
    participant Spine as Spine connection
    participant Mountain as Mountain Grove registry

    Grove->>Spine: Connect to Mountain endpoint
    Grove->>Spine: SendRequest("grove:registerService", ServiceRegistration)
    Spine->>Mountain: grove:registerService
    Mountain-->>Grove: ServiceRegistrationResult { success, service_id, error, timestamp }
    Grove->>Mountain: grove:heartbeat { serviceID }
    Grove->>Mountain: grove:getAllServices
    Mountain-->>Grove: ServiceRegistration[]
```

### Commands 🧩

| Command                   | Payload                                                                                           | Result                                                                                                                                                           |
| ------------------------- | ------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `grove:registerService`   | `ServiceRegistration` (`name`, `service_type`, `version`, `endpoint`, `capabilities`, `metadata`) | `ServiceRegistrationResult` with a fresh `service_id`                                                                                                            |
| `grove:updateService`     | `{ serviceID, registration }`                                                                     | Replaces the registered service's registration                                                                                                                   |
| `grove:heartbeat`         | `{ serviceID, timestamp? }`                                                                       | Refreshes `last_seen`                                                                                                                                            |
| `grove:unregisterService` | `{ serviceID }`                                                                                   | Removes the service                                                                                                                                              |
| `grove:getServiceInfo`    | `{ serviceID }`                                                                                   | Stored registration, or the placeholder `{ name: serviceID, service_type: "ExtensionHost", version: "unknown", endpoint: "", capabilities: [], metadata: null }` |
| `grove:getAllServices`    | none                                                                                              | JSON array of registrations                                                                                                                                      |

Every known command answers with a JSON value; an invalid payload or unknown
service id returns a `ServiceRegistrationResult` with `success: false` and an
`error`. An unknown `grove:*` command returns `None` and is refused by the IPC
dispatcher.

### MainContext Relay Routing 🔀

[`Cocoon`][Cocoon] 🦋's `MainContext` table is all `Relay` (565 methods, 0
`Upstream`, six authored `Native` bootstrap replies);
`Element/Cocoon/Source/Protocol/Relay.ts` normalizes shape-aware calls into
[`Mountain`][Mountain] ⛰️'s `GenericRequest`/`Track` dispatch.
[`Mountain`][Mountain] ⛰️ routes explicit method names first and falls back to
`Track` for `EffectClaims`-claimed methods (29 domains, 659 claim rows, 388
`MainThread` claims; all 565 `MainThread` methods covered by 39 explicit
`GenericRequest` routes + 526 `Track`-claimed).

---

## Connection Lifecycle 🔄

### Mountain-Cocoon Connection 🔌

**Bootstrap order (critical):** [`Cocoon`][Cocoon] 🦋's gRPC server (port 50052)
binds beside the ext-host socket listener before [`Cocoon`][Cocoon] 🦋 attempts
to connect to [`Mountain`][Mountain] ⛰️'s gRPC server (port 50051).
[`Mountain`][Mountain] ⛰️ allows a 30-second connection budget; reversing this
order causes [`Mountain`][Mountain] ⛰️ to time out before [`Cocoon`][Cocoon] 🦋
is ready to accept the handshake. [`Mountain`][Mountain] ⛰️ writes the workspace
folders, extensions and configuration it already knows to `CocoonInitData.json`
in its app-data directory and passes the path as `LAND_INIT_DATA_FILE`;
[`Cocoon`][Cocoon] 🦋's `BuildInitData` uses that file instead of synthesizing
empty `InitData` (a missing/unreadable file falls back to synthesis).

```mermaid
sequenceDiagram
    participant Mountain as Mountain
    participant Server as gRPC Server
    participant Cocoon as Cocoon sidecar
    participant Ext as Vanilla ext host (in-process)

    Mountain->>Mountain: Start gRPC server on loopback:50051
    Mountain->>Mountain: Write CocoonInitData.json (folders, extensions, configuration)
    Mountain->>Cocoon: Spawn Node sidecar with LAND_INIT_DATA_FILE
    Cocoon->>Cocoon: Host extensionHostProcess.js in-process; start gRPC server on 50052
    Cocoon->>Ext: Ready -> BuildInitData (LAND_INIT_DATA_FILE) -> Initialized -> RPC
    Cocoon->>Mountain: Connect gRPC client to loopback:50051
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
Mountain detects a stale connection (health monitor polls every 5 s)
    |
    +---> Option 1: Restart Cocoon (default, up to 5 attempts)
    |       - Kill existing Cocoon process
    |       - Re-spawn from Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js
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
Mountain's Binary/Service/AirStart spawns the Air binary detached (optional AirIntegration)
    |
    v
Air binds gRPC on loopback:50053
    |
    +---> Vine client connects as air-main
    |
    v
Normal operation:
    - Mountain dispatches background work to Air through Vine
    - Both sides maintain activity tracking
    - Health checks follow Vine client limits
```

---

## Health Monitoring 💓

### Heartbeat Protocol 💓

Both `gRPC` connections ([`Mountain`][Mountain] ⛰️-[`Cocoon`][Cocoon] 🦋,
[`Mountain`][Mountain] ⛰️-[`Air`][Air] 🪁) implement a health monitoring
protocol. Health is tracked via a per-connection `ConnectionMetadata` struct in
`Element/Vine/Configuration/Source/Client/State/Shared.rs`:

| Parameter           | Value                                                                       |
| ------------------- | --------------------------------------------------------------------------- |
| Health-check window | 30 seconds (`Limits::Interval::Const`); idleness is not failure             |
| Max retry attempts  | 10 (`Limits::Attempt::Const`)                                               |
| Retry base delay    | 200 ms (`Retry::Delay::Const`), capped at 5000 ms (`Retry::Ceiling::Const`) |
| Connection timeout  | 30 seconds (`Policy::Transport::ConnectionTimeout::Const`)                  |
| Connect budget      | 30 seconds (`Policy::Transport::ConnectBudget::Const`)                      |

`Element/Vine/Configuration/Source/Client/Connection/CheckSideCarHealth.rs`
reports `Ready` when `IsHealthy` is true and `FailureCount` is below
`Limits::Attempt::Const` (10), `Degraded` when `IsHealthy` is false or the
failure count reaches the budget, and `Absent` when no metadata entry exists.
Idleness is reported separately by `IdleFor` and is not treated as failure.
`RecordSideCarFailure` increments the counter and evicts at the budget;
`UpdateSideCarActivity` resets the counter and marks the connection healthy.

### Diagnostic Logging 🪵

All connection state changes are logged via the `dev_log!` system at
`Element/Mountain/Configuration/Source/IPC/DevLog/`:

```text
[DEV:Vine] gRPC server listening on [::1]:50051
[DEV:Vine] Cocoon connected, handshake received
[DEV:Vine] Heartbeat OK (seq=142, latency=3ms)
[DEV:Vine] Heartbeat TIMEOUT (last: seq=147, 18s ago)
[DEV:Vine] Cocoon disconnected, restarting (attempt 1/3)
```

---

## Protocol Buffer Definitions 📁

### Locations 📁

Protocol definitions live in these locations:

| File          | Location                                                                                                                                                                                                                                                        | Purpose                                                                                                                                                        |
| ------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Vine.proto`  | `Element/Vine/Proto/Vine.proto`                                                                                                                                                                                                                                 | Core [`Mountain`][Mountain] ⛰️<->[`Cocoon`][Cocoon] 🦋 and renderer `gRPC` services                                                                            |
| `Grove.proto` | `Element/Grove/Proto/Grove.proto`                                                                                                                                                                                                                               | Grove-specific WASM hosting extensions                                                                                                                         |
| Server impl   | `Element/Mountain/Configuration/Source/Vine/`                                                                                                                                                                                                                   | Rust `gRPC` server (`tonic`, consumes [`Vine`][Vine] 🌿 stubs; `RendererService` mounted in `Element/Mountain/Configuration/Source/Vine/Server/Initialize.rs`) |
| Client impl   | `Element/Cocoon/Source/Protocol/Relay.ts`, `Element/Cocoon/Source/Protocol/Server.ts`, `Element/Wind/Source/Service/gRPCChannelClient.ts`                                                                                                                       | TypeScript `gRPC` clients ([`Cocoon`][Cocoon] 🦋<->[`Mountain`][Mountain] ⛰️ and renderer->[`Mountain`][Mountain])                                             |
| Route record  | `Element/Mountain/Configuration/Source/Route.rs` (mirrored by `Element/Vine/Configuration/Source/Route.rs`, `Element/Wind/Source/Configuration/Route.ts` + `Element/Wind/Source/Configuration/RouteCatalog.ts`, `Element/Cocoon/Source/Configuration/Route.ts`) | Single Route/Variant record and R1-R43 catalog; presets, profiles and overlays preserved                                                                       |

### Code Generation ⚙️

Rust types are compiled from `Element/Vine/Proto/Vine.proto` by
`Element/Vine/Configuration/Build.rs` using `prost` and `tonic-prost-build` at
compile time:

```rust
// Element/Vine/Configuration/Build.rs
tonic_prost_build::configure()
    .build_server(true)
    .build_client(true)
    .out_dir(&OutDir)
    .file_descriptor_set_path(OutDir.join("VineDescriptor.bin"))
    .compile_well_known_types(true)
    .compile_protos(&["Proto/Vine.proto"], &["Proto"])?;
```

The TypeScript side shares one hand-written generic proto3 codec and gRPC
framing module, `Element/Wind/Source/Transport/Codec.ts` (imported by
[`Cocoon`][Cocoon] 🦋's `Element/Cocoon/Source/Protocol/Relay.ts` and
`Element/Cocoon/Source/Protocol/Server.ts` as
`@codeeditorland/wind/Target/Transport/Codec.js` and by [`Wind`][Wind] 🍃's
`Element/Wind/Source/Service/gRPCChannelClient.ts`); there is no generated
TypeScript proto tree.

---

## Security 🛡️

`gRPC` connections are loopback-only on every route except the explicit `Remote`
routes (R12/R20/R28/R38), where `Vine::Route::Policy` requires a session token,
TLS (`MOUNTAIN_ENABLE_TLS`) and `LoopbackOnly=false`.

| Aspect       | Implementation                                                                                            |
| ------------ | --------------------------------------------------------------------------------------------------------- |
| Transport    | TCP loopback by default; `Remote` policy allows non-loopback with TLS                                     |
| Auth         | Per-session token (`VINE_AUTH_TOKEN` / `x-vine-auth-token` metadata header)                               |
| Encryption   | Optional on loopback, required on `Remote` routes (`MOUNTAIN_ENABLE_TLS`)                                 |
| Port binding | Loopback (`[::1]`/`127.0.0.1`) unless the route policy allows remote                                      |
| Loopback DNS | Optional [`Mist`][Mist] 🌫️ serves only the explicit `editor.land` zone (`MistDNS=Enabled`); no forwarding |
| Timeout      | 30-second connect budget and slot-wait ceiling                                                            |
| Backpressure | `gRPC` flow control + bounded channels                                                                    |

---

## Related Documentation 📋

- [Architecture][ArchitectureDoc] - System architecture
- [BuildPipeline][BuildPipelineDoc] - Build pipeline
- [EditorCore][EditorCoreDoc] - Editor workbench
- [Polyfills][PolyfillsDoc] - Compatibility shims
- [RustInfrastructure][RustInfrastructureDoc] - `Rust` backend components
- [Building][BuildingDoc] - Build instructions
- [Workflow/ApplicationStartupAndHandshake][ApplicationStartupAndHandshakeDoc]
- [Workflow/CreatingAndInteractingWithAWebviewPanel][CreatingAndInteractingWithAWebviewPanelDoc]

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
[ApplicationStartupAndHandshakeDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/ApplicationStartupAndHandshake.md
[ArchitectureDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Architecture.md
[BuildPipelineDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[BuildingDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Building.md
[CreatingAndInteractingWithAWebviewPanelDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/CreatingAndInteractingWithAWebviewPanel.md
[EditorCoreDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EditorCore.md
[PolyfillsDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Polyfills.md
[RustInfrastructureDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RustInfrastructure.md
[VineLibrarySource]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Configuration/Source/Library.rs

# Workflow Example #2: Opening a File from the UI

**Goal:**

- The user clicks a file in the File Explorer.
- The File Explorer belongs to the workbench rendered by [`Sky`][Sky] 🌌 from
  [`Rest`][Rest] ⛱️.
- The file content is loaded into an editor.

This workflow demonstrates the interplay between:

- The UI.
- The editor services.
- The filesystem provider.
- The backend.

---

## Table of Contents 📑

1. [Flow Map](#flow-map)
2. [Phase 1: User Interaction](#phase-1-user-interaction)
3. [Phase 2: Editor and Filesystem Logic](#phase-2-editor-and-filesystem-logic)
4. [Phase 3: Native File I/O and Response](#phase-3-native-file-io-and-response)
5. [Phase 4: Data Unwinds and UI Renders](#phase-4-data-unwinds-and-ui-renders)
6. [openTextDocument Variants](#opentextdocument-variants)
7. [Related Documentation](#related-documentation)

---

## Flow Map 🗺️

```mermaid
sequenceDiagram
    participant User as User
    participant WB as Rest Workbench<br/>(File Explorer)
    participant IES as IEditorService
    participant TES as TextEditorService
    participant EGS as EditorGroupsService
    participant TFEM as TextFileEditorModel
    participant IFS as IFileService
    participant IPC as Rest IPCRenderer Polyfill<br/>(localFilesystem channel)
    participant TI as MountainIPCInvoke
    participant Mountain as Mountain<br/>(Native Filesystem)
    participant Pane as TextEditorPane and Monaco

    User->>WB: Click file in File Explorer
    WB->>IES: openEditor({ resource })
    IES->>TES: Resolve IUntypedEditorInput to EditorInput
    TES->>EGS: findGroup
    EGS->>TFEM: Check if already open and load()
    TFEM->>IFS: readFile(fileUri)
    IFS->>IPC: localFilesystem channel<br/>readFile → file:readFile
    IPC->>TI: MountainIPCInvoke<br/>{ method: "file:readFile", params: [path] }
    TI->>Mountain: DispatchMatch File_Read | File_Read_File
    Mountain->>Mountain: FileReadNative<br/>tokio::fs::read(path)
    Mountain-->>TI: Serialized bytes
    TI-->>IPC: Uint8Array
    IPC-->>IFS: File content
    IFS-->>TFEM: File content<br/>model hydrated
    TFEM-->>EGS: Model ready
    EGS->>Pane: Create editor and set model
    Pane->>User: Render text to screen
```

---

## Phase 1: User Interaction 🖱️

[`Sky`][Sky] 🌌 and [`Rest`][Rest] ⛱️ own this phase.

1. **File Explorer UI.**
    - **Action:** The user clicks a file entry in the File Explorer.
    - The File Explorer is part of the [`Rest`][Rest] ⛱️ workbench rendered by
      [`Sky`][Sky] 🌌; the workbench owns the tree view and the click handler.
    - The handler knows the `URI` of the file it represents.
    - It calls a function to open the file.
    - That function ultimately invokes the `IEditorService`.

2. **`IEditorService.openEditor()`**
    - **Action:** The UI calls
      `editorService.openEditor({ resource: fileUri })`.
    - The workbench's editor service (compiled from the VS Code tree owned by
      [`Rest`][Rest] ⛱️) resolves the input.
    - The input is an `IUntypedEditorInput`.
    - The editor service first calls the `TextEditorService`.
    - It resolves the input into a concrete `EditorInput` instance.
    - Next, it calls `findGroup`.
    - `findGroup` determines which editor group should handle the opening. The
      currently active group is one option.

---

## Phase 2: Editor and Filesystem Logic 🔗

[`Rest`][Rest] ⛱️, [`Wind`][Wind] 🍃, and [`Mountain`][Mountain] ⛰️ cooperate in
this phase.

3. **`EditorGroupsService`**
    - **Action:** The `openEditor` method is called on the target
      `EditorGroupModel`.
    - The group model checks if an editor for this `fileUri` is already open.
    - If so, it focuses that editor.
    - If not, it begins the process of opening a new editor. It uses the
      `EditorInput`'s `resolve()` method to get the editor model.

4. **`EditorInput.resolve()` calls `TextFileEditorModel.load()`.**
    - **Action:** To display the content, the editor input needs to load its
      underlying model.
    - The `TextFileEditorModel` is responsible for this.
    - Its `load()` method needs to get the file's content.
    - It achieves this by calling the `IFileService`.

5. **`IFileService.readFile()`**
    - **Action:** The file service's `readFile(fileUri)` method is called.
    - It looks up the registered provider for the URI's scheme. In this case,
      the scheme is `file:`.
    - The workbench's file system provider client sends the read over the
      `localFilesystem` channel. [`Rest`][Rest] ⛱️'s [`IPCRenderer.ts`][Rest2]
      polyfill resolves `localFilesystem` to the `file` route prefix, so
      `readFile` becomes `file:readFile` and `read` becomes `file:read`.
    - The polyfill invokes `MountainIPCInvoke` with the positional parameter
      list `{ method, params }` and awaits the reply.

6. **[`Wind`][Wind] 🍃's filesystem provider**
   ([`Element/Wind/Source/FileSystem/Implementation/FileSystemProviderImplementation.ts`][Wind2]).
    - **Action:** [`Wind`][Wind] 🍃's `MountainFileSystemProvider` implements
      the same `file:*` channel family for [`Wind`][Wind] 🍃 services and for
      workbench integration.
    - `readFile` sends `file:read`; `readBinary` sends `file:readBinary`;
      `exists` sends `file:exists` and returns `result === true`; `rename` sends
      `file:rename` with source and destination paths; `renameFileAtomic` sends
      `file:renameFileAtomic` with `{ overwrite }`.
    - `watch` registers through `WATCH` with `excludes: []` and
      `recursive: options?.recursive ?? true`; the disposable sends `UNWATCH`
      once with the returned token.
    - `WorkbenchIntegrationService.registerProvider` wraps the provider in a
      string-URI adapter and stores it on `window.__MOUNTAIN_FS_PROVIDER__` with
      `window.__MOUNTAIN_FS_SCHEME__ = scheme` for the workbench.
    - Every call goes through
      `TauriInvoke("MountainIPCInvoke", { method, params })`.

7. **[`Rest`][Rest] ⛱️ FileProtocol rewrite**
   ([`Element/Rest/Configuration/Source/Rewrite/Polyfill/FileProtocol.ts`][Rest3]).
    - **Action:** Resource and workbench fetches that use VS Code virtual
      schemes are handled by the `FileProtocol` polyfill installed into the
      workbench entry.
    - `vscode-file://` `GET` reads through `file:read` with the decoded path as
      the first positional argument; `PUT`/`POST` writes through `file:write`
      with `{ buffer: <base64> }`.
    - `vscode-userdata://` reads `nativeHost:getEnvironmentPaths` and then
      `file:read` under the user data directory.
    - `vscode-resource://` resolves the extension location through
      `extensions:get` and reads `<location>/<path>` through `file:read`.
    - `vscode-remote://` with a local authority reads through `file:read`; a
      remote authority is refused because [`Mountain`][Mountain] ⛰️ has no
      remote file provider.

---

## Phase 3: Native File I/O and Response 💾

[`Mountain`][Mountain] ⛰️ owns this phase.

8. **`MountainIPCInvoke` dispatch**
   ([`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs`][Mountain2]).
    - **Action:** [`Mountain`][Mountain] ⛰️ receives the `MountainIPCInvoke`
      request.
    - The dispatch match maps the `File_Read` and `File_Read_File` vocabulary
      rows to the native filesystem handler.
    - It also maps `file:exists`, `file:rename`, `file:renameFileAtomic`,
      `file:watch`, and `file:unwatch` to their native handlers.

9. **Native filesystem handler**
   ([`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/FileSystem/Native/File/FileReadNative.rs`][Mountain3]).
    - **Action:** The native handler reads the file.
    - It calls `tokio::fs::read(path)` and returns the bytes as a serialized
      response.
    - The result is sent back to the [`Wind`][Wind] 🍃/workbench webview as the
      resolution of the `TauriInvoke` promise.
    - The `file:exists` and `file:rename` handlers live beside it under
      `Native/FileSystem/Native/`.

---

## Phase 4: Data Unwinds and UI Renders 🖥️

[`Rest`][Rest] ⛱️ and [`Sky`][Sky] 🌌 own this phase.

10. **`IPCRenderer` and `IFileService` (continued).**
    - **Action:** The `TauriInvoke` promise resolves with the file content.
    - The polyfill unwraps the reply into a `Uint8Array` and resolves the
      channel request.
    - `IFileService` returns the content to `TextFileEditorModel`.

11. **`TextFileEditorModel` (continued).**
    - **Action:** The `load()` method succeeds.
    - The model is now hydrated with the file content.
    - The `EditorInput` is now fully resolved.

12. **`EditorGroupsService` (continued).**
    - **Action:** The `openEditor` method has a resolved input and model.
    - It creates a new `TextEditorPane` within the editor group.
    - It sets the `TextFileEditorModel` on the underlying Monaco editor instance
      within that pane.

13. **Monaco Editor.**
    - **Action:** Monaco receives the new text model.
    - It renders the text content to the screen.
    - The user now sees the file open in the editor.

The translation chain is:

- The workbench Explorer reaches `IEditorService`.
- `IEditorService` reaches `IFileService`.
- `IFileService` reaches the `localFilesystem` channel and [`Rest`][Rest] ⛱️'s
  `IPCRenderer` polyfill.
- The polyfill reaches `MountainIPCInvoke` and `FileReadNative`.
- That chain becomes a native OS call.

The result flows back up the same chain to update the UI.

---

## openTextDocument Variants 🔬

`vscode.workspace.openTextDocument` is implemented by the vanilla extension host
in [`Cocoon`][Cocoon] 🦋. Its `ensureDocumentData` path sends
`MainThreadDocumentsShape.$tryOpenDocument` or `$tryCreateDocument` through the
`MainContext` Relay to [`Mountain`][Mountain] ⛰️, whose
[`Track/Effect/CreateEffectForRequest/Documents/CreateEffect.rs`][Mountain4]
maps them to `DocumentProvider::OpenDocument`.

- **`{ language, content }`:**
    - `$tryCreateDocument` creates an untitled URI `untitled:/Untitled-<stamp>`
      and calls `OpenDocument` with the requested language and content.
    - [`Mountain`][Mountain] ⛰️ stores the document DTO, emits
      `sky://documents/open`, and sends `$acceptModelAdded` to
      [`Cocoon`][Cocoon] 🦋.
    - The document is added to `workspace.textDocuments` and
      `onDidOpenTextDocument` fires when the ext host receives the add.
- **`"untitled:..."` scheme:**
    - `$tryOpenDocument` routes through `OpenDocument`, which focuses an
      already-open URI.
    - Otherwise `OpenDocument` resolves the content through a registered
      `TextDocumentContent` provider or a registered `FileSystemProvider` for
      the scheme, and refuses when neither exists.
- **Custom scheme, such as `git:` or `output:`:**
    - `OpenDocument`
      ([`Element/Mountain/Configuration/Source/Environment/Workspace/DocumentProvider/OpenDocument/OpenDocument.rs`][Mountain5])
      looks up a matching `TextDocumentContent` provider registration.
    - If one is found, [`Mountain`][Mountain] ⛰️ sends
      `$provideTextDocumentContent(handle, uri)` to the owning sidecar
      (`cocoon-main` when no sidecar identifier is stored) with a 10 s budget.
      [`Cocoon`][Cocoon] 🦋's `Protocol/Reverse.ts` dispatches it to
      `ExtHostDocumentContentProviders.$provideTextDocumentContent(handle, uri)`.
    - If no text-content provider is registered, [`Mountain`][Mountain] ⛰️ falls
      back to a registered `FileSystemProvider` read path for the scheme.
    - If neither is registered, [`Mountain`][Mountain] ⛰️ refuses with
      `No TextDocumentContent or file system provider registered for scheme`.

---

## Related Documentation 📖

- [Workflow][Workflow] - workflow index and per-Element architecture table
- [Application Startup and Handshake][WorkflowApplicationStartupAndHandshake] -
  Workflow #1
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
- [Tier-Gated Implementation
  Selection][WorkflowTierGatedImplementationSelection] - Workflow #11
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
[Rest2]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Configuration/Source/Rewrite/Polyfill/IPCRenderer.ts
[Wind2]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Source/FileSystem/Implementation/FileSystemProviderImplementation.ts
[Rest3]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Configuration/Source/Rewrite/Polyfill/FileProtocol.ts
[Mountain2]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs
[Mountain3]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/IPC/WindServiceHandlers/Native/FileSystem/Native/File/FileReadNative.rs
[Mountain4]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Track/Effect/CreateEffectForRequest/Documents/CreateEffect.rs
[Mountain5]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Environment/Workspace/DocumentProvider/OpenDocument/OpenDocument.rs
[Workflow]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow.md
[WorkflowApplicationStartupAndHandshake]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/ApplicationStartupAndHandshake.md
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
[InterComponentProtocol]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md

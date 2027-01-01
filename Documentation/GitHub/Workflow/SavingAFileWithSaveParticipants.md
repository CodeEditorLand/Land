# Workflow Example #4: Saving a File with Save Participants

**Goal:**

- The user presses `Ctrl+S`.
- An extension, such as a Prettier formatter, has registered a Save Participant.
- The Save Participant formats the document before the save is written to disk.
- The file is formatted.
- The file is saved.

---

## Table of Contents 📑

1. [Flow Map](#flow-map)
2. [Phase 1: User Action and Initial Save Trigger](#phase-1-user-action-and-initial-save-trigger)
3. [Phase 2: Orchestration via Save Participants](#phase-2-orchestration-via-save-participants)
4. [Phase 3: Extension Execution](#phase-3-extension-execution)
5. [Phase 4: Applying Edits and Final Save](#phase-4-applying-edits-and-final-save)
6. [applyEdit Round-Trip](#applyedit-round-trip)
7. [Workspace Save Routing](#workspace-save-routing)
8. [Related Documentation](#related-documentation)

---

## Flow Map 🗺️

```mermaid
sequenceDiagram
    participant User as User
    participant WB as Rest Workbench<br/>(Editor and Save Action)
    participant Mountain as Mountain<br/>(Track and Vine)
    participant Cocoon as Cocoon<br/>(Vine Server and Reverse)
    participant ExtHost as Vanilla ExtHost<br/>(in Cocoon)
    participant Ext as Extension<br/>(Prettier)
    participant Sky as Sky<br/>(Workspace and Editor Bridge)
    participant FS as Workbench FileService<br/>file:write

    User->>WB: Press Ctrl+S
    WB->>WB: workbench.action.files.save<br/>IEditorService.save() → TextFileEditorModelManager.save()
    WB->>WB: WorkingCopyFileService.runSaveParticipants()
    Note over WB: ExtHostSaveParticipant returns immediately<br/>when the Wind extension-host shim is active
    alt Save dispatched through Mountain (Workspace.Save / CommandSaveDocument)
        Mountain->>Cocoon: document.willSave (bounded 1500 ms)
        Cocoon->>ExtHost: ExtHostDocumentSaveParticipant.$participateInSave(uri, reason)
        ExtHost->>Ext: onWillSaveTextDocument
        Ext->>Ext: Calculate formatting edits
        Ext-->>ExtHost: Promise of TextEdit array
        ExtHost->>Mountain: MainContext Relay<br/>MainThreadBulkEditsShape.$tryApplyWorkspaceEdit
        Mountain->>Sky: sky://workspace/applyEdit
        Sky->>Sky: IBulkEditService or Monaco model edits
        Sky-->>Mountain: Applied true/false
        Mountain-->>ExtHost: Boolean result
        Mountain->>Sky: sky://workspace/save (or saveAs)
        Sky->>WB: ITextFileService.save(URI) / saveAs(source)
    else Direct workbench save
        WB->>WB: Save model content
    end
    WB->>FS: file:write (formatted model content)
    FS->>Mountain: MountainIPCInvoke file:write
    Mountain->>Mountain: FileWriteNative → tokio::fs::write()
    Mountain-->>FS: Write result
    Mountain->>Cocoon: $acceptModelSaved notification
    Cocoon->>ExtHost: ExtHostDocuments.$acceptModelSaved(uri)
    ExtHost->>Ext: onDidSaveTextDocument
    WB-->>User: Dirty indicator cleared
```

---

## Phase 1: User Action and Initial Save Trigger ⌨️

[`Rest`][Rest] ⛱️ and [`Sky`][Sky] 🌌 own this phase.

1. **User Input.**
    - **Action:** The user presses `Ctrl+S` in an editor that has unsaved
      changes.
    - The editor is dirty.
    - The workbench keybinding system dispatches the
      `workbench.action.files.save` command.

2. **`IEditorService.save()`.**
    - **Action:** The `saveSelectedEditors` handler calls the active editor's
      `save` method.
    - It identifies the active editor and its corresponding `EditorInput`.
    - It calls the `save` method on the `EditorInput` instance.

3. **`TextFileEditorModelManager.save()`.**
    - **Action:** The `EditorInput` delegates the save operation to its
      underlying model.
    - The `TextFileEditorModelManager` manages that model.
    - **Crucial Step:** Before writing to disk, this manager does not
      immediately call the file service.
    - Instead, it enters the Save Participants phase through
      `IWorkingCopyFileService`.
    - The workbench's `ExtHostSaveParticipant.participate` returns immediately
      when `globalThis.__LAND_EXTHOST_SHIM__` is set. [`Wind`][Wind] 🍃's
      preload sets that flag when it serves the extension-host message-port
      handshake, so the workbench save does not wait on extension-host RPC.
    - Extension save participants are driven by [`Mountain`][Mountain] ⛰️'s save
      routes (`Workspace.Save` and `CommandSaveDocument`), which send
      `document.willSave` to `cocoon-main` before writing and route the flush
      through `sky://workspace/save`.

---

## Phase 2: Orchestration via Save Participants 🔄

[`Mountain`][Mountain] ⛰️ calls into [`Cocoon`][Cocoon] 🦋 in this phase.

4. **[`Mountain`][Mountain] ⛰️ fires `document.willSave`**
   ([`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace/CreateEffect.rs`][Mountain2],
   [`Command/Bootstrap/Commands/CommandSaveDocument.rs`][Mountain3]).
    - **Action:** Before writing, [`Mountain`][Mountain] ⛰️ sends the
      `document.willSave` notification to `cocoon-main` over [`Vine`][Vine] 🌿
      gRPC with `{ uri, reason }`.
    - The notification is bounded at 1500 ms so a hung extension host cannot
      block the save gesture.
    - `Workspace.Save` reads the URI from the request; `CommandSaveDocument`
      takes an explicit URI from the argument or the active document state.

5. **[`Cocoon`][Cocoon] 🦋 receives `document.willSave`**
   ([`Element/Cocoon/Source/Protocol/Reverse/Route/Value/ReverseNotifications.ts`][Cocoon2]).
    - **Action:** [`Cocoon`][Cocoon] 🦋's [`Vine`][Vine] 🌿 gRPC server receives
      the notification.
    - `Protocol/Reverse` dispatches `document.willSave` to
      `ExtHostDocumentSaveParticipant.$participateInSave(uri, reason)` in the
      vanilla extension host.
    - The ext host converts the URI payload with `URI.revive` and the reason
      with `TextDocumentSaveReason`.

---

## Phase 3: Extension Execution ⚙️

[`Cocoon`][Cocoon] 🦋 owns this phase.

6. **`ExtHostDocumentSaveParticipant`.**
    - **Action:** The vanilla service in [`Rest`][Rest] ⛱️'s compiled extension
      host manages the `onWillSaveTextDocument` event emitter.
    - It receives `$participateInSave` with the resource and reason.
    - It iterates the registered callbacks, builds a frozen event with
      `document`, `reason`, and `waitUntil(promise)`, and calls each listener.
    - The event is delivered to all subscribed extensions.

7. **Prettier Extension.**
    - **Action:** The Prettier extension's `onWillSaveTextDocument` listener is
      executed.
    - The extension calculates the necessary formatting edits for the entire
      document.
    - It passes a `Promise` that resolves to an array of `TextEdit` objects to
      `event.waitUntil()`.

8. **`ExtHostDocumentSaveParticipant` (continued).**
    - **Action:** The service collects all the `Promise<TextEdit[]>` results
      from all participating extensions and waits for them, bounded by a 1500 ms
      threshold.
    - It serializes the collected `TextEdit` objects into a `WorkspaceEdit` DTO
      with `{ edits: [...] }`.
    - It applies the edits by calling
      `MainThreadBulkEdits.$tryApplyWorkspaceEdit` on its RPC proxy. That call
      crosses [`Cocoon`][Cocoon] 🦋's `MainContext` Relay to
      [`Mountain`][Mountain] ⛰️.
    - It returns a boolean array to the caller.

---

## Phase 4: Applying Edits and Final Save 💾

[`Mountain`][Mountain] ⛰️ and [`Sky`][Sky] 🌌 own this phase.

9. **`MainThreadBulkEditsShape.$tryApplyWorkspaceEdit`**
   ([`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/CreateEffect.rs`][Mountain4]).
    - **Action:** [`Cocoon`][Cocoon] 🦋's `Protocol/Relay` maps the shape method
      to `tryApplyWorkspaceEdit` and sends it to [`Mountain`][Mountain] ⛰️.
    - [`Mountain`][Mountain] ⛰️ forwards the edit payload to [`Sky`][Sky] 🌌 as
      a `sky://workspace/applyEdit` request and waits for the reply.
    - A `null` reply is treated as `true`, matching VS Code's own
      `MainThreadBulkEdits` behaviour.
    - `tryApplyWorkspaceEditSequence` runs a sequence of edits, stopping at the
      first `false`.

10. **[`Sky`][Sky] 🌌 applies the edits**
    ([`Element/Sky/Source/Function/Sky/Bridge/InstallEditorAndOutput.ts`][Sky2]).
    - **Action:** [`Sky`][Sky] 🌌 receives `sky://workspace/applyEdit`.
    - It normalizes the `WorkspaceEdit` wire shape:
        - `_edits` entries with `_type: 2` are text edits; `_range` uses
          `_start._line`/`_end._line` (0-based) and is converted to Monaco
          1-based ranges.
        - `_edits` entries with `_type: 1` are file operations: create, rename,
          and delete.
        - Serialized `vscode.Uri` objects carry `_scheme` and `_path`.
    - It tries `IBulkEditService` first; when that is unavailable it applies
      direct Monaco model operations.
    - The editor content now reflects the formatted code.
    - It resolves `true` when every text edit and file operation succeeded, and
      `false` when any failed.

11. **[`Mountain`][Mountain] ⛰️ flushes the document through [`Sky`][Sky] 🌌.**
    - **Action:** `Workspace.Save` sends `sky://workspace/save` to
      [`Sky`][Sky] 🌌; `CommandSaveDocument` does the same.
    - [`Sky`][Sky] 🌌 resolves the payload URI and calls
      `ITextFileService.save(URI)` (with `force: true`); the active-editor
      `workbench.action.files.save` command is the fallback only when the
      payload carries no URI.
    - `Workspace.SaveAs` uses `sky://workspace/saveAs` and calls
      `ITextFileService.saveAs(source)`, returning the target URI.
    - The workbench writes the model content through the `file:write` channel.
      [`Mountain`][Mountain] ⛰️'s `MountainIPCInvoke` dispatch routes it to
      `FileWriteNative`, which performs `tokio::fs::write(path, content)` and
      returns the write result.
    - The formatted document is now saved to disk.

12. **Final State Update.**
    - **Action:** [`Mountain`][Mountain] ⛰️ sends `$acceptModelSaved` to
      `cocoon-main`.
    - [`Cocoon`][Cocoon] 🦋 dispatches it to
      `ExtHostDocuments.$acceptModelSaved(uri)`, which fires
      `onDidSaveTextDocument` and clears the dirty state.
    - The workbench UI removes the dirty indicator (the filled circle) from the
      editor tab.
    - The save operation is complete.

---

## applyEdit Round-Trip 🔁

`workspace.applyEdit(edit)` is a full awaitable round-trip through the ext
host's `MainThreadBulkEdits` proxy.

- The ext host calls `MainThreadBulkEdits.$tryApplyWorkspaceEdit`, which
  [`Cocoon`][Cocoon] 🦋's `Protocol/Relay` maps to [`Mountain`][Mountain] ⛰️'s
  `tryApplyWorkspaceEdit`.
- This is a [`Mountain`][Mountain] ⛰️ request/reply, not a fire-and-forget
  notification.
- The extension's `await workspace.applyEdit(...)` resolves only after
  [`Sky`][Sky] 🌌's `sky://workspace/applyEdit` handler finishes applying the
  edit to the Monaco model and returns a success boolean.
- [`Mountain`][Mountain] ⛰️ treats a `null` response from [`Sky`][Sky] 🌌 as
  `true`. This matches VS Code's own `MainThreadBulkEdits` behaviour.
- `tryApplyWorkspaceEditSequence` applies each step's `edit` in order and stops
  at the first `false`.

The `WorkspaceEdit` payload is normalised inside the [`Sky`][Sky] 🌌 bridge to
handle multiple wire shapes:

- `_edits` array with `_type: 2` entries, which are extHostTypes text edits.
    - `_range` uses `_start._line` and `_end._line`.
    - These are 0-based and converted to Monaco 1-based.
- `_edits` array with `_type: 1` entries, which are file operations: create,
  rename, and delete.
- Serialised `vscode.Uri` objects, with `_scheme` and `_path` fields.

`IBulkEditService` is tried first. If unavailable, the bridge falls back to
direct Monaco model operations.

---

## Workspace Save Routing ✅

The workspace save methods route through `MainContext` and
[`Mountain`][Mountain] ⛰️'s `Track` dispatcher:

- `workspace.save(uri)` sends `MainThreadWorkspaceShape.$save(uri, { saveAs })`.
  `Protocol/Relay` maps it to `Workspace.Save` or, when `saveAs` is true,
  `Workspace.SaveAs`. [`Mountain`][Mountain] ⛰️ fires `document.willSave` and
  sends `sky://workspace/save` or `sky://workspace/saveAs` to [`Sky`][Sky] 🌌.
- [`Sky`][Sky] 🌌 resolves the payload URI and saves that specific document
  through the exposed `ITextFileService.save(uri)`; the active-editor workbench
  save command is the fallback when the payload carries no URI.
- `workspace.saveAs(uri)` resolves the requested URI and calls
  `ITextFileService.saveAs(source)` (returning the target URI) instead of the
  active-editor save-as dialog; the dialog fallback runs only when the payload
  carries no URI.
- `workspace.saveAll()` sends `MainThreadWorkspaceShape.$saveAll`, which
  `Protocol/Relay` maps to `saveAll`. [`Mountain`][Mountain] ⛰️ routes
  `sky://workspace/saveAll` to [`Sky`][Sky] 🌌, which executes
  `workbench.action.files.saveAll` in the workbench.
- `Workspace.Save`, `Workspace.SaveAs`, and `saveAll` are round-trip request
  channels; they resolve the extension's awaited promise.
- `workspace/applyEdit` and `workspace/saveAll` are manual tiles registered in
  [`Element/Mountain/Configuration/Source/Tile/Layer/Manual_Handle.rs`][Mountain5]
  (`VSCodeAPI/workspace/applyEdit` and `VSCodeAPI/workspace/saveAll`).

| Extension API               | MainContext shape method                          | Relay wire method       | [`Sky`][Sky] 🌌 channel       |
| --------------------------- | ------------------------------------------------- | ----------------------- | --------------------------- |
| `workspace.save(uri)`       | `MainThreadWorkspaceShape.$save`                  | `Workspace.Save`        | `sky://workspace/save`      |
| `workspace.saveAs(uri)`     | `MainThreadWorkspaceShape.$save` (saveAs)         | `Workspace.SaveAs`      | `sky://workspace/saveAs`    |
| `workspace.saveAll()`       | `MainThreadWorkspaceShape.$saveAll`               | `saveAll`               | `sky://workspace/saveAll`   |
| `workspace.applyEdit(edit)` | `MainThreadBulkEditsShape.$tryApplyWorkspaceEdit` | `tryApplyWorkspaceEdit` | `sky://workspace/applyEdit` |

---

## Related Documentation 📖

- [Workflow][Workflow] - workflow index and per-Element architecture table
- [Application Startup and Handshake][WorkflowApplicationStartupAndHandshake] -
  Workflow #1
- [Opening a File from the UI][WorkflowOpeningAFileFromTheUI] - Workflow #2
- [Invoking a Language Feature (Hover
  Provider)][WorkflowInvokingALanguageFeatureHoverProvider] - Workflow #3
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
[Mountain2]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace/CreateEffect.rs
[Mountain3]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Command/Bootstrap/Commands/CommandSaveDocument.rs
[Cocoon2]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Source/Protocol/Reverse/Route/Value/ReverseNotifications.ts
[Mountain4]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/CreateEffect.rs
[Sky2]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Source/Function/Sky/Bridge/InstallEditorAndOutput.ts
[Mountain5]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Tile/Layer/Manual_Handle.rs
[Workflow]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow.md
[WorkflowApplicationStartupAndHandshake]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/ApplicationStartupAndHandshake.md
[WorkflowOpeningAFileFromTheUI]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/OpeningAFileFromTheUI.md
[WorkflowInvokingALanguageFeatureHoverProvider]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/InvokingALanguageFeatureHoverProvider.md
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

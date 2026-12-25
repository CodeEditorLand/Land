# Workflow Example #8: Source Control Management (SCM)

**Goal:**

- A user opens a project that is a Git repository.
- The SCM view in the side bar populates with a list of changed files.
- The user can click a file to see a diff view.

> [!NOTE] [`Cocoon`][Cocoon] 🦋 hosts the vanilla VS Code extension host from [`Rest`][Rest] ⛱️,
> including the built-in Git extension. [`Mountain`][Mountain] ⛰️ owns the `SCM` Track domain,
> the native git surface (`TierSCM`) and the provider state; it forwards SCM
> commands to [`Cocoon`][Cocoon] 🦋 when the tier routes them there. [`Sky`][Sky] 🌌's
> `Bridge/InstallSCM.ts` registers a shim `ISCMProvider` with the live
> `ISCMService` when `__CEL_SERVICES__.SCM` is exposed and relays the
> `sky://scm/*` channels. `Protocol/Reverse.ts` maps the extension-host
> callbacks (`scm.provideOriginalResource`, `scm.provideHistoryItems`,
> `scm.provideArtifactGroups`, `scm.provideArtifacts` and `scm.validateInput`)
> to the ext-host proxies.

---

## Table of Contents 📑

1. [Verification Status](#verification-status)
2. [Flow Map](#flow-map)
3. [Phase 1: Extension Registration and Repository Discovery](#phase-1-extension-registration-and-repository-discovery)
4. [Phase 2: Populating the SCM View with Changes](#phase-2-populating-the-scm-view-with-changes)
5. [Phase 3: Rendering the SCM View](#phase-3-rendering-the-scm-view)
6. [Phase 4: Viewing a Diff](#phase-4-viewing-a-diff)
7. [SCM Provider State Setters](#scm-provider-state-setters)
8. [sky://scm/provider/changed](#skyscmproviderchanged)
9. [sky://scm/register Startup Replay](#skyscmregister-startup-replay)
10. [Related Documentation](#related-documentation)

---

## Verification Status ⚠️

This workflow describes SCM provider registration, the SCM view, and Git
integration.

- Verify extension-host callbacks against
  [`Element/Cocoon/Source/Protocol/Reverse.ts`](https://github.com/CodeEditorLand/Land/tree/Current/Element/Cocoon/Source/Protocol/Reverse.ts).
- Verify the [Sky][Sky] 🌌 bridge against
  [`Element/Sky/Source/Function/Sky/Bridge/InstallSCM.ts`](https://github.com/CodeEditorLand/Land/tree/Current/Element/Sky/Source/Function/Sky/Bridge/InstallSCM.ts).
- Verify the [Mountain][Mountain] ⛰️ SCM domain against
  [`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/SCM.rs`](https://github.com/CodeEditorLand/Land/tree/Current/Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/SCM.rs).
- Verify native git execution against
  [`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git/Router.rs`](https://github.com/CodeEditorLand/Land/tree/Current/Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git/Router.rs).

---

## Flow Map 🗺️

```mermaid
sequenceDiagram
    participant Ext as Built-in Git Extension<br/>(in Cocoon)
    participant Cocoon as Cocoon<br/>(Vanilla Extension Host)
    participant Mountain as Mountain<br/>(SCM Track + Git)
    participant Sky as Sky/Wind UI
    participant User as User

    Ext->>Cocoon: vscode.scm.createSourceControl('git', 'Git')
    Cocoon->>Mountain: Relay $scm:registerSourceControl
    Mountain->>Sky: sky://scm/register {scmId, handle, label, rootUri}
    Sky->>Sky: Register shim ISCMProvider with ISCMService

    Ext->>Ext: Git extension probes .git<br/>and runs git status --porcelain -z
    Ext->>Cocoon: Update SourceControl.resourceGroups / resourceStates
    Cocoon->>Mountain: Relay $scm:spliceResourceStates / $scm:updateGroup
    Mountain->>Sky: sky://scm/command or sky://scm/updateGroup
    Sky->>User: Render changed file list

    User->>Sky: Click changed file
    Sky->>Mountain: $scm:executeResourceCommand
    Mountain->>Cocoon: $executeResourceCommand
    Cocoon->>Ext: Run the resource command
    Ext->>Cocoon: Open diff / provide original content
    Cocoon->>Mountain: Relay vscode.diff / $scm:openDiff
    Mountain->>Sky: sky://editor/diff
    Sky->>User: Render side-by-side diff
```

---

## Phase 1: Extension Registration and Repository Discovery 🔍

[`Cocoon`][Cocoon] 🦋, [`Mountain`][Mountain] ⛰️, and [`Sky`][Sky] 🌌 own this phase.

1. **Built-in Git Extension Activation ([`Cocoon`][Cocoon] 🦋).**
    - **Action:** On startup, [`Cocoon`][Cocoon] 🦋 activates the built-in Git extension from
      the vanilla VS Code extension host.
    - The extension is responsible for providing the core Git functionality.
    - Its `activate()` function runs in the single-process `Node.js` host.

2. **`vscode.scm.createSourceControl()` ([`Cocoon`][Cocoon] 🦋).**
    - **Action:** The Git extension calls
      `vscode.scm.createSourceControl('git', 'Git')`.
    - This registers the extension as the provider for the Git SCM.
    - The vanilla ext-host `ExtHostSCM` sends `$registerSourceControl` through
      `MainContext`.
    - [`Cocoon`][Cocoon] 🦋's Relay forwards the SCM family to [`Mountain`][Mountain] ⛰️ as
      `$scm:registerSourceControl`.
    - [`Mountain`][Mountain] ⛰️'s Track SCM effect
      (`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/SCM.rs`)
      stores the provider and emits `sky://scm/register` with
      `{ extensionId, handle, iconPath, inputBoxDocumentUri, label, rootUri }`.
    - [`Sky`][Sky] 🌌's `InstallSCM` handles the event. When `__CEL_SERVICES__.SCM` is
      present, it registers a shim `ISCMProvider` with the live `ISCMService`,
      keyed by `scm<handle>` when a handle is supplied so multi-repository
      providers sharing the extension id `git` do not collide.
    - [`Mountain`][Mountain] ⛰️ also handles the `register_scm_provider` generic notification
      (`Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericNotification/SCM/RegisterSCMProvider.rs`),
      which persists the provider in
      `ApplicationState.Feature.Markers.SourceControlManagementProviders` and
      emits the same `sky://scm/register` event.

3. **Repository Detection ([`Cocoon`][Cocoon] 🦋 and [`Mountain`][Mountain] ⛰️).**
    - **Action:** The Git extension needs to find out whether the open workspace
      is a Git repository.
    - It gets the root path from `vscode.workspace.workspaceFolders` and probes
      for a `.git` directory.
    - The Git extension runs in [`Cocoon`][Cocoon] 🦋's `Node.js` host, so its probe uses the
      extension's own Node `fs` calls.
    - Workspace API calls such as `vscode.workspace.fs.stat` are relayed through
      [`Cocoon`][Cocoon] 🦋 to [`Mountain`][Mountain] ⛰️'s `FileSystemProvider`
      (`Element/Mountain/Configuration/Source/Environment/Workspace/FileSystemProvider.rs`),
      which performs the native metadata call and returns the result.
    - The extension now knows whether the folder is a Git repository.

---

## Phase 2: Populating the SCM View with Changes 📋

[`Cocoon`][Cocoon] 🦋 and [`Mountain`][Mountain] ⛰️ own this phase.

4. **Running `git status` ([`Cocoon`][Cocoon] 🦋 and [`Mountain`][Mountain] ⛰️).**
    - **Action:** The Git extension now knows it is in a Git repository.
    - It needs the status of the files.
    - The built-in Git extension runs `git status --porcelain -z` through its
      own `Git.exec` implementation in [`Cocoon`][Cocoon] 🦋's `Node.js` host.
    - [`Mountain`][Mountain] ⛰️ also provides a native git surface for callers that route git
      through the host:
        - The `$gitExec` Track effect
          (`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Git/CreateEffect.rs`)
          runs `git` with the supplied arguments and working directory, times
          out after 30 seconds, and returns `{ exitCode, stdout, stderr }`.
        - The `git:*` IPC router
          (`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/SourceControl/Git/Router.rs`)
          dispatches `git:exec`, `git:clone`, `git:pull`, `git:push`,
          `git:checkout`, `git:revParse`, `git:fetch`, `git:revListCount`,
          `git:cancel` and `git:isAvailable`.
        - `git:exec` (`.../Git/Handle/HandleExec.rs`) runs arbitrary `git` argv
          and returns `{ stdout, stderr, exitCode }`.
    - `TierSCM` selects where the SCM IPC runs. With the default
      `TierSCM=Mountain`, [`Mountain`][Mountain] ⛰️ answers the native SCM and git commands;
      with `TierSCM=Node`, `MountainIpcInvoke` forwards `scm:*` commands to
      [`Cocoon`][Cocoon] 🦋.

5. **Native Git Execution ([`Mountain`][Mountain] ⛰️).**
    - **Action:** [`Mountain`][Mountain] ⛰️'s git router receives the command.
    - It dispatches the request to the matching `Handle*` implementation.
    - `HandleExec` runs `git` with the supplied argv in the requested working
      directory and captures stdout and stderr.
    - It sends `{ stdout, stderr, exitCode }` back to the caller.
    - The `$gitExec` Track effect performs the same operation for extension-host
      callers through the Track channel.

6. **Parsing Status and Updating State ([`Cocoon`][Cocoon] 🦋).**
    - **Action:** The Git extension receives the raw output from `git status`.
    - It parses the porcelain output to build a list of changed files.
    - Examples are "M src/main.ts" and "A new-file.txt".
    - For each changed file, it creates a `SourceControlResourceState` object
      with the file's `URI` and decorations such as "M" for modified.
    - It updates the `SourceControl` object's `resourceGroups`, for example the
      `resourceStates` property of the "Changes" group.

---

## Phase 3: Rendering the SCM View 🖼️

[`Cocoon`][Cocoon] 🦋, [`Mountain`][Mountain] ⛰️, [`Sky`][Sky] 🌌 and [`Wind`][Wind] 🍃 own this phase.

7. **`SourceControl.resourceStates` update ([`Cocoon`][Cocoon] 🦋).**
    - **Action:** The extension updates the `resourceStates` property.
    - The vanilla ext-host `ExtHostSCM` serializes the change as
      `$scm:spliceResourceStates` or `$scm:updateGroup`.
    - [`Cocoon`][Cocoon] 🦋's Relay forwards the call to [`Mountain`][Mountain] ⛰️.
    - [`Mountain`][Mountain] ⛰️'s Track SCM effect forwards resource splices and group updates
      to [`Sky`][Sky] 🌌 through `sky://scm/command` (for `registerGroup`,
      `spliceResourceStates`, `updateGroupLabel` and related main-thread
      operations) or `sky://scm/updateGroup` (the notification shape handled by
      `UpdateSCMGroup.rs`).
    - [`Mountain`][Mountain] ⛰️ persists the provider state in
      `ApplicationState.Feature.Markers.SourceControlManagementProviders` and
      persists group markers for numeric handles.

8. **SCM state update ([`Mountain`][Mountain] ⛰️).**
    - **Action:** [`Mountain`][Mountain] ⛰️ receives the update.
    - For the generic notification path,
      `Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericNotification/SCM/UpdateSCMGroup.rs`
      resolves the provider and group handles, persists the group markers, and
      emits `sky://scm/updateGroup` with
      `{ groupHandle, groupId, providerId, resourceStates, scmHandle }`.
    - For the Track path, [`Mountain`][Mountain] ⛰️ sends the SCM UI request through
      `sky://scm/command` and awaits the reply.
    - The provider state is keyed by the numeric handle; the provider label and
      root URI are stored on the SCM provider record.

9. **SCM UI bridge ([`Sky`][Sky] 🌌).**
    - **Action:** [`Sky`][Sky] 🌌's `InstallSCM` handles `sky://scm/register`,
      `registerGroup`, `unregister`, `updateGroup`, `provider/changed` and the
      round-trip `sky://scm/command` channel.
    - It relays every payload as a `cel:scm:*` DOM `CustomEvent`.
    - It updates the shim `ISCMProvider` groups and resources so the workbench
      SCM view re-renders with the changed file list.
    - Provider observables (`count`, `commitTemplate`, `contextValue`,
      `activeRepositoryName`, `actionButton`, `statusBarCommands`,
      `historyProvider`, `artifactProvider`) are real workbench
      `observableValue`s when `__CEL_SERVICES__.ObservableValue` is exposed; the
      bridge falls back to live-derived `StaticObservable`s whose `onDidChange`
      is the provider `ChangeEmitter` event.
    - Input-box enablement and visibility plus provider events update the shim
      state.

---

## Phase 4: Viewing a Diff 🔀

[`Sky`][Sky] 🌌, [`Cocoon`][Cocoon] 🦋, and [`Mountain`][Mountain] ⛰️ own this phase.

10. **User clicks a changed file ([`Sky`][Sky] 🌌).**
    - **Action:** The user clicks `src/main.ts` in the SCM view.
    - The shim resource's `open(preserveFocus)` dispatches
      `$scm:executeResourceCommand` through `DispatchFrontendCommand`, falling
      back to `cocoon:request` `$executeResourceCommand`.
    - The ext host runs the Git extension's resource command, which opens the
      `git:` URI for the file.

11. **Diff editor opening ([`Sky`][Sky] 🌌, [`Cocoon`][Cocoon] 🦋, and [`Mountain`][Mountain] ⛰️).**
    - **Action:** The Git extension's content provider supplies the original
      side, and the extension requests a diff.
    - [`Mountain`][Mountain] ⛰️'s Track SCM effect handles `vscode.diff`, `$scm:openDiff`,
      `git.openChange` and `git.openFile`; it forwards the parameters to
      `sky://editor/diff` and returns `null` when the request fails.
    - The workbench `DiffEditorInput` resolves its two sides:
        - **Modified:** Loads the workspace file through the workbench file
          service.
        - **Original:** Calls the `git:` content provider; the Git extension
          produces the original content from the repository.
    - The workbench may call the `scm.provideOriginalResource` reverse route for
      a quick-diff provider; [`Cocoon`][Cocoon] 🦋's `Protocol/Reverse.ts` maps it to
      `ExtHostSCM.$provideOriginalResource(handle, uri, CancellationTokenStub)`.
    - The bridge's quick-diff `getOriginalResource` calls
      `scm.provideOriginalResource` / `quickDiff.provideOriginalResource` and
      revives the returned URI DTO.

12. **Diff view rendered ([`Sky`][Sky] 🌌).**
    - **Action:** The `DiffEditorInput` has both the original and modified
      content.
    - The `EditorService` opens the diff editor.
    - The user sees a side-by-side diff of their changes.

---

## SCM Provider State Setters ⚙️

The main-thread SCM setters are persisted on [`Mountain`][Mountain] ⛰️'s provider record and
forwarded to [`Sky`][Sky] 🌌 through `sky://scm/command` or `sky://scm/provider/changed`.
Input-box writes persist the value/placeholder or the enablement/visibility flag
before forwarding, without emitting `SCMProviderChanged` (which would reset
[`Sky`][Sky] 🌌's SCM input model).

| Extension call                  | Track / wire method              | [Mountain][Mountain] ⛰️ and [Sky][Sky] 🌌 effect                                                                   |
| ------------------------------- | -------------------------------- | ----------------------------------------------------------------------------------------- |
| `inputBox.value`                | `$scm:setInputBoxValue`          | Persists the value, forwards to [`Sky`][Sky] 🌌 `setInputBoxValue`                                  |
| `inputBox.placeholder`          | `$scm:setInputBoxPlaceholder`    | Persists the placeholder, forwards to [`Sky`][Sky] 🌌                                               |
| `inputBox.visible`              | `$scm:setInputBoxVisibility`     | Persists the `Visible` flag, forwards `sky://scm/command` `setInputBoxVisibility`         |
| `inputBox.enabled`              | `$scm:setInputBoxEnablement`     | Persists the `Enabled` flag, forwards `sky://scm/command` `setInputBoxEnablement`         |
| `commitTemplate`                | `$scm:updateSourceControl`       | Persists `CommitTemplate`; features travel to [`Sky`][Sky] 🌌                                       |
| `acceptInputCommand`            | `$scm:updateSourceControl`       | Persists `AcceptInputCommand`; features travel to [`Sky`][Sky] 🌌                                   |
| `count`                         | `$scm:updateSourceControl`       | Persists `Count`; features travel to [`Sky`][Sky] 🌌                                                |
| quick-diff provider flags       | `$scm:updateSourceControl`       | Registers or disposes primary/secondary `IQuickDiffService` providers in [`Sky`][Sky] 🌌            |
| contributed quick-diff provider | `$scm:registerQuickDiffProvider` | Registers a `kind: "contributed"` provider whose `getOriginalResource` calls the ext host |

`$scm:updateSourceControl` is a `sendRequest` round-trip, not a fire-and-forget
notification. The Track SCM effect calls the provider's `UpdateSourceControl`
and then sends the `updateSourceControl` command to [`Sky`][Sky] 🌌.

---

## sky://scm/provider/changed 🔄

- When [`Mountain`][Mountain] ⛰️ updates a provider through `$scm:updateSourceControl` or
  changes the active provider, it emits `sky://scm/provider/changed` to the
  [`Sky`][Sky] 🌌 renderer.
- The event carries the updated provider state.
- `InstallSCM.ts` finds the matching shim by numeric handle.
- It applies the provider's input-box value, skipping unchanged values so
  `ITextModel.setValue` does not clear undo history. On an `active: true`
  selection event it applies a changed value through `applyEdits` to preserve
  the undo stack, and skips the write when the model cannot apply edits.
- It applies the commit template, count override and input-box
  `visible`/`enabled` flags, then fires the provider change emitter so the SCM
  panel re-renders.
- The shim also watches each repository's `input.onDidChange` and reports the
  workbench input-box value through `$scm:onInputBoxValueChange` (falling back
  to `cocoon:notify` `$onInputBoxValueChange`).
- Selection changes are reported through `$scm:setSelectedSourceControl`; a
  missing or `null` handle clears the selection.
- Quick-diff registrations use `IQuickDiffService`: primary and secondary
  providers come from `$scm:updateSourceControl`, contributed providers from
  `$scm:registerQuickDiffProvider`. Their `getOriginalResource` calls
  `quickDiff.provideOriginalResource` or `scm.provideOriginalResource`.
  [`Mountain`][Mountain] ⛰️ sends `ExtHostQuickDiff$acceptSourceControlDiffInformation` from
  the editor diff-info feed.

> [!IMPORTANT] The shim provider is minimal. Extension resource state is not
> deeply integrated: a resource built without an ext-host tuple handle executes
> its `command` through `Commands.executeCommand` or resolves `undefined`.
> Selection notifications require `__CEL_SERVICES__.SCMView`; without it the
> shim only observes `repository.onDidChangeSelection`. Quick-diff registration
> is best-effort and falls back to DOM events when `IQuickDiffService` is
> unavailable.

---

## sky://scm/register Startup Replay 🔁

- `sky://scm/register` registration in the [`Sky`][Sky] 🌌 bridge calls
  `__CEL_SERVICES__.SCM.registerSCMProvider()`.
- `__CEL_SERVICES__.SCM` is populated asynchronously by the workbench's
  `CELExposeAccessor`; `TryRegisterSCMProvider` returns without registering when
  `SCM`, `URI`, `Emitter` or `Models` are not yet exposed.
- Tauri's `app.emit` is fire-and-forget, so a `sky://scm/register` emitted while
  the [`Sky`][Sky] 🌌 bundle boots can be dropped.
- [`Sky`][Sky] 🌌's `Bridge/ReplayEvents.ts` invokes `MountainIPCInvoke` with
  `sky:replay-events`; [`Mountain`][Mountain] ⛰️ re-emits each stored SCM provider and group
  idempotently.
- The replay summary reports `scm`, `scm-groups` and `scm-resource-updates`
  counts so the bridge can confirm the SCM view is populated.
- This keeps the SCM viewlet populated when the workbench service resolves late
  or when a registration lands before the listener is installed.

---

## Related Documentation 📖

- [Workflow](../Workflow.md) - workflow index and per-Element architecture table
- [Application Startup and Handshake](ApplicationStartupAndHandshake.md) -
  Workflow #1
- [Opening a File from the UI](OpeningAFileFromTheUI.md) - Workflow #2
- [Invoking a Language Feature (Hover Provider)](InvokingALanguageFeatureHoverProvider.md) -
  Workflow #3
- [Saving a File with Save Participants](SavingAFileWithSaveParticipants.md) -
  Workflow #4
- [Executing a Command from the Command Palette](ExecutingACommandFromTheCommandPalette.md) -
  Workflow #5
- [Creating and Interacting with a Webview Panel](CreatingAndInteractingWithAWebviewPanel.md) -
  Workflow #6
- [Creating and Interacting with an Integrated Terminal](CreatingAndInteractingWithAnIntegratedTerminal.md) -
  Workflow #7
- [User Data Synchronization](UserDataSynchronization.md) - Workflow #9
- [Running Extension Tests](RunningExtensionTests.md) - Workflow #10
- [Tier-Gated Implementation Selection](TierGatedImplementationSelection.md) -
  Workflow #11
- [InterComponentProtocol](../InterComponentProtocol.md) - Tauri IPC, gRPC, and
  connection lifecycle

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)

---

## Reference Links 🔗

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker

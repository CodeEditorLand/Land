# Workflow Example #5: Executing a Command from the Command Palette

**Goal:**

- The user opens the Command Palette with `Ctrl+Shift+P`.
- The user types the name of a command, such as "Format Document".
- The user selects the command.
- The corresponding action is executed.
- This workflow covers a native command.
- This workflow covers an extension-provided command.

---

## Table of Contents 📑

1. [Flow Map](#flow-map)
2. [Phase 1: Opening the Command Palette](#phase-1-opening-the-command-palette)
3. [Phase 2: Fetching the Command List](#phase-2-fetching-the-command-list)
4. [Phase 3: Displaying and Selecting a Command](#phase-3-displaying-and-selecting-a-command)
5. [Phase 4A: Executing a Native Command](#phase-4a-executing-a-native-command)
6. [Phase 4B: Executing an Extension Command](#phase-4b-executing-an-extension-command)
7. [Phase 4C: Executing a UI Relay Command](#phase-4c-executing-a-ui-relay-command)
8. [registerTextEditorCommand](#registertexteditorcommand)
9. [onDidExecuteCommand](#ondidexecutecommand)
10. [Related Documentation](#related-documentation)

---

## Flow Map 🗺️

```mermaid
sequenceDiagram
    participant User as User
    participant WB as Rest Workbench<br/>(Quick Input and Command Service)
    participant Mnt as Mountain<br/>(CommandProvider and Track)
    participant Cocoon as Cocoon<br/>(MainContext Relay and Reverse)
    participant ExtHost as Vanilla ExtHost<br/>(in Cocoon)
    participant Ext as Extension

    User->>WB: Press Ctrl+Shift+P
    WB->>WB: workbench.action.showCommands
    WB->>WB: QuickInputService / CommandsQuickAccessProvider
    WB->>WB: ICommandService.getCommands()
    Note over WB: Workbench registry holds built-in commands<br/>and extension ids announced by Mountain
    Mnt-->>WB: sky://command/register (extension command ids)
    WB->>User: Populate Quick Pick UI
    User->>WB: Type and select command
    WB->>WB: ICommandService.executeCommand(commandId)
    alt Native or workbench command
        WB->>WB: Run registered workbench handler
    else Mountain command
        WB->>Mnt: MountainIPCInvoke commands:execute / commands:executeCommand
        Mnt->>Mnt: CommandProvider.ExecuteCommand()
        alt CommandHandler::Native
            Mnt->>Mnt: Invoke native Rust function
            Mnt-->>WB: Return result
        else CommandHandler::Relay
            Mnt->>WB: sky://command/execute with RequestIdentifier
            WB-->>Mnt: ResolveUIRequest with result
        else CommandHandler::Proxied
            Mnt->>Cocoon: ExtHostCommands$ExecuteContributedCommand
            Cocoon->>ExtHost: ExtHostCommands.$executeContributedCommand()
            ExtHost->>Ext: Execute JavaScript function
            Ext-->>ExtHost: Return result
            ExtHost-->>Cocoon: Reply
            Cocoon-->>Mnt: Reply
            Mnt-->>WB: Forward result
        end
    end
    Mnt-->>WB: sky://commands/executed
    WB-->>User: Command complete
```

---

## Phase 1: Opening the Command Palette ⌨️

[`Rest`][Rest] ⛱️ and [`Sky`][Sky] 🌌 own this phase.

1. **User Input.**
    - **Action:** The user presses `Ctrl+Shift+P`.
    - The workbench keybinding system dispatches the
      `workbench.action.showCommands` command.

2. **`QuickInputService`**
   ([`Element/Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer.ts`][Rest2]).
    - **Action:** The handler for `showCommands` invokes
      `quickInputService.quickAccess.show()`.
    - This opens the Quick Pick UI.
    - The UI is configured for showing commands.

3. **`CommandsQuickAccessProvider`.**
    - **Action:** This provider populates the Quick Pick list.
    - It waits briefly for
      `extensionService.whenInstalledExtensionsRegistered()` and then collects
      command picks.
    - To get the list of available commands, it calls
      `ICommandService.getCommands()`.
    - The command registry lives in the [`Rest`][Rest] ⛱️ workbench. It holds
      the workbench's built-in commands and the extension commands announced by
      [`Mountain`][Mountain] ⛰️ through `sky://command/register`.

---

## Phase 2: Fetching the Command List 📋

[`Mountain`][Mountain] ⛰️, [`Sky`][Sky] 🌌, and [`Cocoon`][Cocoon] 🦋 cooperate
in this phase.

4. **Extension command registration**
   ([`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Commands/CreateEffect.rs`][Mountain2],
   [`Element/Sky/Source/Function/Sky/Bridge/InstallCommands.ts`][Sky2]).
    - **Action:** The vanilla extension host in [`Cocoon`][Cocoon] 🦋 registers
      an extension command with `vscode.commands.registerCommand`.
    - The ext host sends `$registerCommand` through the `MainContext` Relay to
      [`Mountain`][Mountain] ⛰️.
    - [`Mountain`][Mountain] ⛰️'s Track `registerCommand` effect registers the
      id in `AppState.CommandRegistry` as a `CommandHandler::Proxied` entry
      owned by `cocoon-main` and emits `sky://command/register`.
    - [`Sky`][Sky] 🌌's `InstallCommands` registers each announced id in the
      workbench's `CommandRegistry` so the palette lists it.

5. **[`Mountain`][Mountain] ⛰️ command registry**
   ([`Element/Mountain/Configuration/Source/Environment/Workspace/CommandProvider.rs`][Mountain3],
   [`Element/Mountain/Configuration/Source/VSCodeAPI/commands/getCommands.rs`][Mountain4]).
    - **Action:** Callers that ask [`Mountain`][Mountain] ⛰️ for the registry
      receive the keys of `AppState.CommandRegistry`.
    - The keys contain the IDs of native commands, UI relay commands, and
      proxied commands from [`Cocoon`][Cocoon] 🦋.
    - `MountainIPCInvoke` `commands:getCommands` and `commands:getAll` route to
      `CommandsGetAll`, which calls `CommandProvider.GetAllCommands()`.
    - `VSCodeAPI/commands/getCommands` is a manual tile in
      [`Tile/Layer/Manual_Handle.rs`][Mountain5] that calls
      `provider.GetAllCommands()`.
    - `vscode.commands.getCommands()` in the extension host sends
      `MainThreadCommandsShape.$getCommands`. [`Cocoon`][Cocoon] 🦋's native
      bootstrap handler forwards that call through the active Relay hook to
      [`Mountain`][Mountain] ⛰️'s `getCommands` route so extensions see the real
      registry.

6. **Workbench-internal commands**
   ([`Element/Mountain/Configuration/Source/Command/Bootstrap/Registration/RegisterWorkbenchRelayCommands.rs`][Mountain6]).
    - **Action:** Workbench-internal `_workbench.*` commands are registered as
      `CommandHandler::Relay` routes so extension calls get the renderer's
      result back instead of a fire-and-forget acknowledgement. The relay
      registers 26 workbench commands.
    - `_workbench.pickWorkspaceFolder` is implemented natively because the
      picker needs the workspace state and the quick-pick request/reply channel.
    - The command relay is asynchronous and returns the renderer's result.

---

## Phase 3: Displaying and Selecting a Command 🖱️

[`Rest`][Rest] ⛱️ owns this phase.

7. **`CommandsQuickAccessProvider` (continued).**
    - **Action:** The provider populates the Quick Pick UI with the command
      list.
    - The list becomes visible to the user.

8. **User Selection.**
    - **Action:** The user types "Format Document" and presses Enter.
    - The Quick Pick widget registers that the command
      `editor.action.formatDocument` has been selected.
    - It then calls
      `ICommandService.executeCommand('editor.action.formatDocument')`.
    - A workbench-owned command executes its registered handler in the renderer.
      A command dispatched to [`Mountain`][Mountain] ⛰️ reaches
      `CommandProvider.ExecuteCommand`.

---

## Phase 4A: Executing a Native Command 🛠️

[`Mountain`][Mountain] ⛰️ owns this phase.

9. **Command dispatch**
   ([`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs`][Mountain7],
   [`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Dispatch/Commands/Execute.rs`][Mountain8]).
    - **Action:** `MountainIPCInvoke` routes `commands:execute` or
      `commands:executeCommand` to the command execution handler.
    - The handler resolves the command id, calls the
      `VSCodeAPI/commands/executeCommand` tile, and passes the remaining
      arguments as one positional array to `CommandProvider.ExecuteCommand`.
    - After a successful execution it emits `sky://commands/executed` to the
      renderer and sends `$acceptCommandExecuted` to `cocoon-main`.

10. **`CommandProvider.ExecuteCommand()`**
    ([`Element/Mountain/Configuration/Source/Environment/Workspace/CommandProvider/Contract/ImplExecutor.rs`][Mountain9]).
    - **Action:** The provider looks up the id in `AppState.CommandRegistry`.
    - It finds a `CommandHandler::Native` entry.
    - It validates the command parameters, then invokes the native Rust function
      pointer with the `AppHandle`, the main `WebviewWindow`, the
      `ApplicationRunTime`, and the argument.
    - Native examples include `mountain.helloWorld`, `mountain.openFile`,
      `_workbench.pickWorkspaceFolder`, and the `SaveDocument`,
      `FormatDocument`, `ReloadWindow`, `SetContext`, and `VSCodeOpen` routes.

11. **Native handler.**
    - **Action:** The native Rust code runs.
    - This might involve:
        - Getting the active document's content from `AppState`.
        - Finding a registered formatting provider in `AppState`. That provider
          may itself be proxied to [`Cocoon`][Cocoon] 🦋.
        - Requesting edits from the provider.
        - Applying the edits through the workspace edit path.
    - The command completes.
    - Its result, if any, is returned up the call chain.

---

## Phase 4B: Executing an Extension Command 🧩

[`Mountain`][Mountain] ⛰️ and [`Cocoon`][Cocoon] 🦋 own this phase.

The `CommandProvider.ExecuteCommand` lookup from step 10 is the same here.

12. **`CommandHandler::Proxied`**
    ([`Element/Mountain/Configuration/Source/Environment/Workspace/CommandProvider/Types/CommandHandler.rs`][Mountain10]).
    - **Action:** The provider looks up `'my-extension.doSomething'`.
    - It finds a `CommandHandler::Proxied` entry carrying
      `SideCarIdentifier: "cocoon-main"` and
      `CommandIdentifier: "my-extension.doSomething"`.
    - It sends a [`Vine`][Vine] 🌿 request to `cocoon-main` with the method
      `ExtHostCommands$ExecuteContributedCommand`, the command id and argument,
      and a 30 s timeout.

13. **[`Cocoon`][Cocoon] 🦋 Reverse dispatch**
    ([`Element/Cocoon/Source/Protocol/Reverse/Route/Value/ReverseRequests.ts`][Cocoon2]).
    - **Action:** [`Cocoon`][Cocoon] 🦋's [`Vine`][Vine] 🌿 gRPC server receives
      the request.
    - `Protocol/Reverse` looks up `$executeContributedCommand` and dispatches to
      `ExtHostCommands.$executeContributedCommand(id, ...args)` in the vanilla
      extension host.

14. **Vanilla extension host.**
    - **Action:** The vanilla `ExtHostCommands` looks up the command id in its
      local registry.
    - It finds the JavaScript function provided by the extension.
    - It executes that function with the supplied arguments.

15. **Result Propagation.**
    - **Action:** The extension's command finishes and returns a result, such as
      a string or number.
    - The vanilla ext host returns the result to [`Cocoon`][Cocoon] 🦋.
    - [`Cocoon`][Cocoon] 🦋 sends it back to [`Mountain`][Mountain] ⛰️ as the
      response to the [`Vine`][Vine] 🌿 request.
    - [`Mountain`][Mountain] ⛰️ receives the response and forwards it to the
      caller.
    - The command execution is complete.

---

## Phase 4C: Executing a UI Relay Command 🔁

[`Mountain`][Mountain] ⛰️ and [`Sky`][Sky] 🌌 own this phase.

16. **`CommandHandler::Relay`**
    ([`Element/Mountain/Configuration/Source/Command/Relay/SkyCommandRelay/ImplCommandRelay.rs`][Mountain11]).
    - **Action:** `CommandProvider.ExecuteCommand` finds a
      `CommandHandler::Relay` entry for a workbench-internal command.
    - `SkyCommandRelay::ExecuteAwait` emits `sky://command/execute` with a
      `RequestIdentifier` and `{ args, id }`, then waits for the matching
      `ResolveUIRequest` reply (300 s timeout).
    - [`Sky`][Sky] 🌌's `InstallCommands` runs
      `Services.Commands.executeCommand(id, ...args)` in the workbench and
      resolves the request with the result.
    - The awaited result returns to the caller.

17. **Renderer fallback for workbench commands.**
    - **Action:** When `CommandProvider.ExecuteCommand` does not find a
      registered handler and the id starts with `workbench.action.`,
      `workbench.debug.`, `workbench.scm.`, `workbench.view.`, `editor.action.`,
      `vscode.diff`, `vscode.preview`, or `vscode.openFolder`, it forwards the
      command to the renderer as `sky://command/execute` and returns an
      acknowledgement.
    - The workbench's own `ICommandService` executes it in the renderer.

---

## registerTextEditorCommand 🔧

`vscode.commands.registerTextEditorCommand(id, callback)` is implemented by the
vanilla extension host in [`Cocoon`][Cocoon] 🦋. It wraps the callback so it
always receives `(textEditor, editBuilder, ...args)` with live objects:

- **`textEditor`:** The active `TextEditor` proxy. It includes `.edit()`,
  `.setDecorations()`, and `.revealRange()`.
- **`editBuilder`:** The real `TextEditorEdit` buffer. It is tied to the active
  editor model.
    - Edits collected through `builder.replace()`, `builder.insert()`, and
      `builder.delete()` are applied atomically when the callback returns.
    - If the callback is async and returns a `Promise`, the builder waits for it
      to resolve before flushing.

When no editor is active, a no-op builder is passed. The extension's pre-edit
setup still runs.

---

## onDidExecuteCommand 📢

- [`Mountain`][Mountain] ⛰️ emits `sky://commands/executed` to the
  [`Sky`][Sky] 🌌 renderer after a successful `commands:execute` dispatch. The
  [`Sky`][Sky] 🌌 bridge mirrors it as the `cel:commands:executed` DOM event.
- [`Mountain`][Mountain] ⛰️ also sends `$acceptCommandExecuted` over the
  [`Vine`][Vine] 🌿 gRPC channel to [`Cocoon`][Cocoon] 🦋 after a successful
  `commands:execute` dispatch. The vanilla extension host exposes no
  executed-command event on `ExtHostCommands`, so [`Cocoon`][Cocoon] 🦋's
  `Protocol/Reverse` has no route for it and answers
  `Cocoon:Reverse:UnmappedNotification:$acceptCommandExecuted`.
- The `Track` `Command.Execute` arm sends the same notification to `cocoon-main`
  only when `TierCommandEventBroadcast` is `On` (default `Off`).
- Renderer-side observers subscribe to `sky://commands/executed`; extension-side
  code observes command execution through the extension host's own command APIs.

---

## Related Documentation 📖

- [Workflow][Workflow] - workflow index and per-Element architecture table
- [Application Startup and Handshake][WorkflowApplicationStartupAndHandshake] -
  Workflow #1
- [Opening a File from the UI][WorkflowOpeningAFileFromTheUI] - Workflow #2
- [Invoking a Language Feature (Hover
  Provider)][WorkflowInvokingALanguageFeatureHoverProvider] - Workflow #3
- [Saving a File with Save
  Participants][WorkflowSavingAFileWithSaveParticipants] - Workflow #4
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
[Mountain2]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Track/Effect/CreateEffectForRequest/Commands/CreateEffect.rs
[Sky2]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Source/Function/Sky/Bridge/InstallCommands.ts
[Mountain3]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Environment/Workspace/CommandProvider.rs
[Mountain4]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/VSCodeAPI/commands/getCommands.rs
[Mountain5]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Tile/Layer/Manual_Handle.rs
[Mountain6]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Command/Bootstrap/Registration/RegisterWorkbenchRelayCommands.rs
[Mountain7]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs
[Mountain8]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/IPC/WindServiceHandlers/Dispatch/Commands/Execute.rs
[Mountain9]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Environment/Workspace/CommandProvider/Contract/ImplExecutor.rs
[Mountain10]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Environment/Workspace/CommandProvider/Types/CommandHandler.rs
[Cocoon2]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Source/Protocol/Reverse/Route/Value/ReverseRequests.ts
[Mountain11]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Command/Relay/SkyCommandRelay/ImplCommandRelay.rs
[Workflow]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow.md
[WorkflowApplicationStartupAndHandshake]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/ApplicationStartupAndHandshake.md
[WorkflowOpeningAFileFromTheUI]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/OpeningAFileFromTheUI.md
[WorkflowInvokingALanguageFeatureHoverProvider]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/InvokingALanguageFeatureHoverProvider.md
[WorkflowSavingAFileWithSaveParticipants]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/SavingAFileWithSaveParticipants.md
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

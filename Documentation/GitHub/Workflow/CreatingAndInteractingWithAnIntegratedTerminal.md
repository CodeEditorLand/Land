# Workflow Example #7: Creating and Interacting with an Integrated Terminal

**Goal:**

- An extension, or the user through a command, requests a new integrated
  terminal.
- A native shell process is spawned, such as `bash` or `powershell`.
- The shell's input and output are fully connected to a terminal UI component.
- The terminal UI component is in the frontend, for example Xterm.js.

> [!NOTE] [`Cocoon`][Cocoon] 🦋 is the single-process `Node.js` host of the
> vanilla VS Code extension host from [`Rest`][Rest] ⛱️.
> [`Mountain`][Mountain] ⛰️ owns native PTY and process management through
> `TerminalProvider`; [`Sky`][Sky] 🌌's `InstallProgressTerminalWorkSpace`
> bridge renders the workbench terminal and forwards input to
> [`Mountain`][Mountain] ⛰️. [`Wind`][Wind] 🍃 supplies the `sky://terminal/*`
> event names.

---

## Table of Contents 📑

1. [Flow Map](#flow-map)
2. [Phase 1: Terminal Creation Request](#phase-1-terminal-creation-request)
3. [Phase 2: Native PTY Spawning](#phase-2-native-pty-spawning)
4. [Phase 3: UI Rendering and State Sync](#phase-3-ui-rendering-and-state-sync)
5. [Phase 4: User Input](#phase-4-user-input)
6. [Phase 5: Terminal Lifecycle Events](#phase-5-terminal-lifecycle-events)
7. [Phase 6: OSC 633 Shell Integration](#phase-6-osc-633-shell-integration)
8. [Related Documentation](#related-documentation)

---

## Flow Map 🗺️

```mermaid
sequenceDiagram
    participant Src as Extension or User
    participant Cocoon as Cocoon<br/>(Vanilla Extension Host)
    participant Mountain as Mountain<br/>(TerminalProvider)
    participant PTY as PTY and Shell
    participant Sky as Sky/Wind UI

    alt Extension request
        Src->>Cocoon: vscode.window.createTerminal()
        Cocoon->>Mountain: Relay $createTerminal -> $terminal:create
        Mountain->>Mountain: Track CreateTerminal effect
    else User command
        Src->>Sky: workbench.action.terminal.new
        Sky->>Mountain: MountainIPCInvoke localPty:createProcess
    end
    Mountain->>Mountain: Allocate TerminalID<br/>resolve default shell profile<br/>openpty with portable-pty
    Mountain->>PTY: Spawn shell as PTY child
    Mountain->>Mountain: Create TerminalStateDTO<br/>spawn input, output, exit tasks
    Mountain->>Cocoon: $acceptDefaultProfile<br/>$acceptTerminalOpened<br/>$acceptTerminalProcessId
    Mountain->>Sky: Emit sky://terminal/create

    loop Shell output
        PTY-->>Mountain: Output task reads master
        Mountain->>Cocoon: $acceptTerminalProcessData
        Mountain->>Sky: Emit sky://terminal/data
        Sky->>Sky: Write to xterm instance
    end

    loop User input
        Src->>Sky: Type command
        Sky->>Mountain: MountainIPCInvoke localPty:input / localPty:write
        Mountain->>PTY: Input task writes to PTY master
    end

    alt Shell exits or user closes
        PTY-->>Mountain: Exit task observes exit
        Mountain->>Cocoon: $acceptTerminalClosed
        Mountain->>Sky: Emit sky://terminal/exit
        Sky->>Sky: Dispose terminal instance
    end
```

---

## Phase 1: Terminal Creation Request 📥

[`Cocoon`][Cocoon] 🦋, [`Sky`][Sky] 🌌 and [`Mountain`][Mountain] ⛰️ own this
phase.

1. **Request Origin.**
    - **Scenario A (Extension):**
        - An extension in [`Cocoon`][Cocoon] 🦋 calls
          `vscode.window.createTerminal(...)`.
        - The vanilla ext host sends `$createTerminal` through `MainContext`.
        - [`Cocoon`][Cocoon] 🦋's Relay
          (`Element/Cocoon/Source/Protocol/Relay/Function/Method/RelayMethod.ts`)
          resolves the wire method through `MainThreadMethodTable` in the
          generated
          `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts`,
          which maps `MainThreadTerminalServiceShape/$createTerminal` to
          `$terminal:create`, and forwards it to [`Mountain`][Mountain] ⛰️.
        - [`Mountain`][Mountain] ⛰️'s Track terminal effect
          (`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Terminal/CreateEffect.rs`)
          builds the `CreateTerminal` call.
    - **Scenario B (User):**
        - The user executes the `workbench.action.terminal.new` command in the
          workbench.
        - The workbench creates a `LocalPty` and invokes
          `localPty:createProcess` through `MountainIPCInvoke`.
        - [`Mountain`][Mountain] ⛰️'s terminal router
          (`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/Terminal/TerminalRouter.rs`)
          dispatches the command.
    - **Result:**
        - In both scenarios, the request reaches [`Mountain`][Mountain] ⛰️'s
          `TerminalProvider.CreateTerminal`.
        - The extension path arrives through the Relay and Track effect; the
          user path arrives through the Tauri IPC command.

---

## Phase 2: Native PTY Spawning ⚙️

[`Mountain`][Mountain] ⛰️ owns this phase.

2. **`TerminalProvider.CreateTerminal()`
   (`Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider/Contract/ImplTerminalProvider/Lifecycle/CreateTerminal.rs`).**
    - **Action:** The `CreateTerminal` method is executed on the
      `MountainEnvironment`.
    - It gets a new unique terminal ID from `AppState`.
    - It resolves the default shell profile through
      `EnvironmentProvider::ResolveTerminalProfiles`:
      `terminal.integrated.shell`,
      `terminal.integrated.defaultProfile`/`profiles`, then platform defaults
      (`pwsh` → `powershell` → `cmd`/`%COMSPEC%` on Windows, `$SHELL` → `bash` →
      `zsh` → `fish` → `sh` elsewhere).
    - It applies the resolved profile's `args` when the launch options carry
      neither `shellPath` nor `shellArgs`.
    - **Crucial Step:** It uses the `portable-pty` crate to open a native
      pseudo-terminal (`openpty`), creating a master and slave pair.
    - It builds a `CommandBuilder` for the shell process and spawns it as a
      child of the PTY slave. The shell now believes it is talking to a real
      terminal.
    - It inherits the environment minus `VSCODE_*` and `ELECTRON_*` variables,
      applies the registered `TerminalEnvironmentCollection` mutations, and sets
      `TERM=xterm-256color` on Unix, `TERM_PROGRAM`, `COLORTERM=truecolor`,
      shell-integration scripts and a per-terminal `VSCODE_NONCE`.
    - It stores a `TerminalStateDTO` in `AppState.ActiveTerminals` with the
      terminal ID, the OS process ID (`pid`), and the PTY master's input, output
      and lifecycle handles.
    - It returns `{ id, name, pid }`.

3. **I/O Task Spawning ([`Mountain`][Mountain] ⛰️).**
    - **Action:** The handler spawns `tokio` tasks to manage the terminal's
      lifecycle.
        - **Input Task:** Owns the input channel; writes received bytes to the
          PTY master's writer handle and sends them to the shell.
        - **Output Task:** Reads the PTY master's reader handle. Each chunk is
          fanned out to [`Cocoon`][Cocoon] 🦋 as `$acceptTerminalProcessData`
          and to [`Sky`][Sky] 🌌 as `sky://terminal/data`, and is kept in a 64
          KB replay buffer.
        - **Exit Task:** Awaits the child shell process. On exit it removes the
          terminal entry, drops the replay buffer, emits `sky://terminal/exit`
          and sends `$acceptTerminalClosed` to [`Cocoon`][Cocoon] 🦋.
    - The `TerminalStateDTO` holds the input channel and task handles.

4. **Extension pseudoterminals ([`Mountain`][Mountain] ⛰️).**
    - When the launch options mark an extension custom PTY terminal,
      `CreateTerminal` allocates an id in `ExtensionTerminals` without spawning
      a native PTY.
    - It sends `$acceptTerminalOpened` with `extHostTerminalId`, calls
      `$startExtensionTerminal` (request) so the extension's
      `Pseudoterminal.open` runs, and emits `sky://terminal/create` with
      `{ id, name, pid: 0, isExtensionTerminal: true, extHostTerminalId }`.
    - Extension pseudoterminal input, resize and shutdown forward to the
      extension host (`$acceptProcessInput`, `$acceptProcessResize`,
      `$acceptProcessShutdown`, `$acceptTerminalClosed`, `$closeTerminal`)
      rather than to a native PTY.

5. **Initial Notifications ([`Mountain`][Mountain] ⛰️ to [`Cocoon`][Cocoon] 🦋
   and [`Sky`][Sky] 🌌).**
    - **Action:** The handler sends `$acceptDefaultProfile` with the resolved
      default and automation profiles as `[{ path, args, name }, ...]`.
    - It sends `$acceptTerminalOpened` with the terminal ID, its name and
      `extHostTerminalId`, so the ext host resolves its terminal id before the
      create RPC completes.
    - It sends `$acceptTerminalProcessId` with the OS-level `pid`.
    - It emits `sky://terminal/create` with
      `{ id, name, pid, extHostTerminalId, isExtensionTerminal, shellIntegrationNonce }`;
      the nonce lets [`Sky`][Sky] 🌌 mark OSC 633 environment reports trusted.
    - It returns the creation details as the successful result of the original
      request: the ID, the name, and the PID.

---

## Phase 3: UI Rendering and State Sync 🖥️

[`Cocoon`][Cocoon] 🦋, [`Mountain`][Mountain] ⛰️, [`Sky`][Sky] 🌌 and
[`Wind`][Wind] 🍃 own this phase.

6. **[`Cocoon`][Cocoon] 🦋 terminal reverse routes
   (`Element/Cocoon/Source/Protocol/Reverse.ts`).**
    - **Action:** [`Cocoon`][Cocoon] 🦋 receives terminal notifications from
      [`Mountain`][Mountain] ⛰️.
    - `Protocol/Reverse.ts` maps the terminal family to the vanilla
      `ExtHostTerminalService`: `$acceptTerminalProcessData`,
      `$acceptTerminalOpened`, `$acceptTerminalClosed`,
      `$acceptTerminalProcessId`, `$acceptActiveTerminalChanged`,
      `$acceptTerminalInteraction` and `$acceptDidExecuteCommand`.
    - `$acceptTerminalProcessExit` maps to
      `$acceptTerminalClosed(id, undefined, undefined)`.
    - Shell-integration notifications map to `ExtHostTerminalShellIntegration`:
      `$shellIntegrationChange`, `$cwdChange`, `$shellExecutionStart`,
      `$shellExecutionEnd`, `$shellExecutionData` and `$shellEnvChange`.
    - The ext host updates the terminal instance's data stream and exposes the
      terminal lifecycle and shell-integration events to extensions.

7. **[`Mountain`][Mountain] ⛰️ to [`Sky`][Sky] 🌌 bridge.**
    - **Action:** In addition to notifying [`Cocoon`][Cocoon] 🦋,
      [`Mountain`][Mountain] ⛰️ emits the Tauri event `sky://terminal/data` with
      `{ id, data }` for each output chunk.
    - `sky://terminal/create` is emitted about 20 ms after spawn;
      `localPty:start` re-emits it so a restored terminal sees process-ready
      deterministically.
    - On reattach, [`Mountain`][Mountain] ⛰️ replays `sky://terminal/create` for
      every active terminal
      (`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Dispatch/Sky/ReplayTerminals.rs`).

8. **Terminal UI bridge
   (`Element/Sky/Source/Function/Sky/Bridge/InstallProgressTerminalWorkSpace.ts`).**
    - **Action:** The bridge handles `sky://terminal/create`, `data`, `exit`,
      `resize`, `show`, `hide` and `property-changed`.
    - It relays every payload as a `cel:terminal:*` DOM event.
    - When `__CEL_SERVICES__.Terminal.createTerminal` exists, it creates the
      workbench terminal instance. Extension terminals use `extHostTerminalId`
      and a `customPtyImplementation`; native extension terminals keep the
      `localPty` path and reuse the already-spawned PTY.
    - It maps the host terminal id to the workbench instance id.
    - `TerminalData` writes to the workbench terminal; extension-terminal output
      that arrives before `xterm.raw.write` exists is buffered per terminal and
      flushed by a bounded 50 ms retry.
    - `TerminalExit` disposes the instance and drops its buffer.
    - `TerminalResize` relays `cel:terminal:resize`; `TerminalShow` and
      `TerminalHide` execute `workbench.action.terminal.focus` and
      `workbench.action.closePanel`.

---

## Phase 4: User Input ⌨️

[`Sky`][Sky] 🌌, [`Mountain`][Mountain] ⛰️, and the shell own this phase.

9. **Terminal UI bridge ([`Sky`][Sky] 🌌).**
    - **Action:** The user types `ls -la` into the terminal UI.
    - The workbench terminal captures the keystrokes.
    - It sends the input through `MountainIPCInvoke` as `localPty:input` or
      `localPty:write` (the native workbench path).
    - Extension terminals with a `customPtyImplementation` send
      `$acceptProcessInput` directly to [`Cocoon`][Cocoon] 🦋.

10. **`TerminalRouter` and `TerminalProvider.SendTextToTerminal`
    ([`Mountain`][Mountain] ⛰️).**
    - **Action:** `localPty:input` and `localPty:write` are dispatched by
      `TerminalRouter`.
    - The router calls `TerminalProvider.SendTextToTerminal(id, text)`.
    - The provider looks up the `TerminalStateDTO` for the given terminal ID in
      `AppState.ActiveTerminals`.
    - It sends the input string, `ls -la\r`, to the input channel stored in the
      state.

11. **Input Task ([`Mountain`][Mountain] ⛰️).**
    - **Action:** The Input Task receives the string and writes its bytes to the
      PTY master's writer handle.
    - The OS delivers the input to the waiting shell process.

12. **Shell Execution and Output Loop.**
    - **Action:** The `bash` or `powershell` process executes `ls -la`.
    - It writes the directory listing to `stdout`.
    - The PTY slave delivers the output to the PTY master.
    - The Output Task reads it and sends it to both [`Cocoon`][Cocoon] 🦋
      (`$acceptTerminalProcessData`) and [`Sky`][Sky] 🌌
      (`sky://terminal/data`).
    - The loop returns to Phase 3; the user sees the command's output in the
      terminal.

---

## Phase 5: Terminal Lifecycle Events 🔔

When a terminal closes, the shell exits or the user explicitly closes it.

- The Exit Task removes the terminal state, drops the replay buffer and sends
  `$acceptTerminalClosed` to [`Cocoon`][Cocoon] 🦋.
- [`Cocoon`][Cocoon] 🦋's reverse route maps the notification to the ext host's
  `onDidCloseTerminal` event.
- [`Mountain`][Mountain] ⛰️ emits `sky://terminal/exit` to [`Sky`][Sky] 🌌.
- [`Sky`][Sky] 🌌's bridge disposes the workbench terminal instance and the
  workbench removes the terminal tab.
- `DisposeTerminal` is idempotent: an unknown id returns success. It removes
  state and drops the handle without awaiting process exit.

The lifecycle event set available to extensions is:

| Event                                 | Trigger                                                  |
| ------------------------------------- | -------------------------------------------------------- |
| `onDidOpenTerminal`                   | `$acceptTerminalOpened` from [`Mountain`][Mountain] ⛰️   |
| `onDidCloseTerminal`                  | `$acceptTerminalClosed` / `$acceptTerminalProcessExit`   |
| `onDidChangeActiveTerminal`           | `$acceptActiveTerminalChanged` from the workbench        |
| `onDidChangeTerminalShellIntegration` | `$shellIntegrationChange` from [`Mountain`][Mountain] ⛰️ |
| `onDidStartTerminalShellExecution`    | `$shellExecutionStart` from [`Mountain`][Mountain] ⛰️    |
| `onDidEndTerminalShellExecution`      | `$shellExecutionEnd` from [`Mountain`][Mountain] ⛰️      |
| `onDidExecuteTerminalCommand`         | `$acceptExecutedTerminalCommand` after command end       |

---

## Phase 6: OSC 633 Shell Integration 🔌

Modern shells emit OSC 633 escape sequences to signal command lifecycle
boundaries. [`Mountain`][Mountain] ⛰️ injects shell-integration scripts and a
per-terminal `VSCODE_NONCE` when it spawns the shell. [`Sky`][Sky] 🌌 scans
`sky://terminal/data` chunks for `\x1b]633;` sequences and reports them to
[`Mountain`][Mountain] ⛰️:

```text
OSC 633 ; A          shell input line start (integration active)
                         -> localPty:setShellIntegrationActive
OSC 633 ; B          shell input line end
                         -> localPty:setInteracted
OSC 633 ; C          command start
                         -> localPty:shellExecutionStart
                         -> Mountain stores the in-flight execution
                         -> $acceptTerminalShellExecutionStart to Cocoon
OSC 633 ; D[;<exit>] command end
                         -> localPty:shellExecutionEnd
                         -> $acceptTerminalShellExecutionEnd to Cocoon
                         -> $acceptExecutedTerminalCommand to Cocoon
OSC 633 ; E;<line>   command line capture
                         -> stored per-terminal in the in-flight execution
                            (associated with the next OSC 633 ; D flush)
OSC 633 ; P;cwd=...  current working directory
                         -> localPty:setCwd
OSC 633 ; EnvJson / EnvSingle* environment reports
                         -> $shellEnvChange with isTrusted
                            (true only when the nonce matches)
```

Extension subscribers receive these events through:

- `window.onDidStartTerminalShellExecution` - fires on OSC 633 ; C.
- `window.onDidEndTerminalShellExecution` - fires on OSC 633 ; D.
- `window.onDidExecuteTerminalCommand` - fires after OSC 633 ; D with the
  captured command line and exit code.
- `window.onDidChangeTerminalShellIntegration` - fires when shell integration
  becomes available or changes state.

[`Sky`][Sky] 🌌's bridge also forwards shell-integration data during an
in-flight execution to [`Cocoon`][Cocoon] 🦋 as `$shellExecutionData`, and
parses environment sequences into `$shellEnvChange`. [`Mountain`][Mountain] ⛰️'s
`TerminalRouter` forwards `$acceptTerminalShellExecutionStart`,
`$acceptTerminalShellExecutionEnd` and `$acceptExecutedTerminalCommand` to
[`Cocoon`][Cocoon] 🦋; [`Cocoon`][Cocoon] 🦋's reverse routes map them to
`ExtHostTerminalShellIntegration`.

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
- [Executing a Command from the Command
  Palette][WorkflowExecutingACommandFromTheCommandPalette] - Workflow #5
- [Creating and Interacting with a Webview
  Panel][WorkflowCreatingAndInteractingWithAWebviewPanel] - Workflow #6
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
[WorkflowExecutingACommandFromTheCommandPalette]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/ExecutingACommandFromTheCommandPalette.md
[WorkflowCreatingAndInteractingWithAWebviewPanel]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/CreatingAndInteractingWithAWebviewPanel.md
[WorkflowUserDataSynchronization]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/UserDataSynchronization.md
[WorkflowRunningExtensionTests]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/RunningExtensionTests.md
[WorkflowTierGatedImplementationSelection]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/TierGatedImplementationSelection.md
[InterComponentProtocol]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md

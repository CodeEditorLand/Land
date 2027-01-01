# Workflow Example #9: User Data Synchronization

**Goal:**

- The workbench asks the host for user-data-sync state during startup and when
  the Accounts or Sync UI opens.
- [`Mountain`][Mountain] ⛰️ answers the `userDataSync*` family with a
  no-provider state: no account, no store, and no machine list.
- No sync store is contacted and no account is signed in.
- Extension `workspaceState` and `globalState` persist through
  [`Mountain`][Mountain] ⛰️'s storage IPC.
- Extension secrets use [`Mountain`][Mountain] ⛰️'s AES-256-GCM encryption
  before they are written to storage.
- When a sync provider is added, the same channel family is the integration
  point for settings, keybindings, snippets and extensions.

> [!NOTE] [`Cocoon`][Cocoon] 🦋 hosts the vanilla VS Code extension host from
> [`Rest`][Rest] ⛱️. [`Mountain`][Mountain] ⛰️ owns storage, configuration and
> the `userDataSync*` IPC channels; [`Wind`][Wind] 🍃 and [`Sky`][Sky] 🌌 route
> the workbench calls through `MountainIPCInvoke` and `sky://` events.
> [`Mountain`][Mountain] ⛰️'s
> `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/UserData/UserDataSync.rs`
> answers every user-data-sync channel with the no-provider state; it does not
> contact a sync store or sign in an account.

---

## Table of Contents 📑

1. [Verification Status](#verification-status)
2. [Flow Map](#flow-map)
3. [Phase 1: Workbench Requests Sync State](#phase-1-workbench-requests-sync-state)
4. [Phase 2: Mountain Answers the No-Provider State](#phase-2-mountain-answers-the-no-provider-state)
5. [Phase 3: Account and Store Management Channels](#phase-3-account-and-store-management-channels)
6. [Phase 4: Machine and Resource Provider Queries](#phase-4-machine-and-resource-provider-queries)
7. [Extension Storage via Mountain](#extension-storage-via-mountain)
8. [Extension Secrets via Mountain Encryption](#extension-secrets-via-mountain-encryption)
9. [Related Documentation](#related-documentation)

---

## Verification Status ⚠️

This workflow documents the user-data-sync channels and local persistence.

- Verify the no-provider answers against
  [`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/UserData/UserDataSync.rs`](https://github.com/CodeEditorLand/Land/tree/Current/Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/UserData/UserDataSync.rs)
  and
  [`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/UserData/UserDataSyncUtil.rs`](https://github.com/CodeEditorLand/Land/tree/Current/Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/UserData/UserDataSyncUtil.rs).
- Verify storage against
  [`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Editor/Storage/Router.rs`](https://github.com/CodeEditorLand/Land/tree/Current/Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Editor/Storage/Router.rs).
- Verify encryption against
  [`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Encryption/Key.rs`](https://github.com/CodeEditorLand/Land/tree/Current/Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Encryption/Key.rs).

---

## Flow Map 🗺️

```mermaid
sequenceDiagram
    participant UI as Workbench<br/>(Wind/Sky)
    participant M as Mountain<br/>(UserDataSync)
    participant S as Mountain Storage
    participant E as Mountain Encryption
    participant Cocoon as Cocoon<br/>(Ext Host)

    UI->>M: MountainIPCInvoke userDataSync:_getInitialData
    M-->>UI: [0, [], null]
    UI->>M: userDataSync:hasPreviouslySynced
    M-->>UI: false
    UI->>M: userDataSyncAccount:getAccount
    M-->>UI: ack (no account)
    UI->>M: userDataSyncMachines:getMachines
    M-->>UI: []
    UI->>M: userDataSync:turnOn / pull / accept
    M-->>UI: ack (no-op)

    Cocoon->>UI: ExtHostStorage / ExtHostSecrets RPC
    UI->>M: storage:get / storage:set
    M->>S: read or write memento
    UI->>M: encryption:encrypt / encryption:decrypt
    M->>E: AES-256-GCM with machine key
    E-->>M: ciphertext or plaintext
    M-->>UI: value or ack
```

---

## Phase 1: Workbench Requests Sync State 📡

[`Wind`][Wind] 🍃 and [`Sky`][Sky] 🌌 own this phase.

1. **Workbench startup ([`Sky`][Sky] 🌌).**
    - **Action:** The workbench's user-data-sync services initialize.
    - They call the `userDataSync*` channels through `MountainIPCInvoke`.
    - The first calls are `userDataSync:_getInitialData`,
      `userDataSync:hasPreviouslySynced` and `userDataSync:hasLocalData`.
    - The workbench also asks for the account, store management, machine and
      resource-provider state when the Accounts or Sync UI is opened.

2. **Dispatch ([`Mountain`][Mountain] ⛰️).**
    - **Action:** `MountainIPCInvoke`
      (`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs`)
      matches the `userDataSync:`, `userDataSyncAccount:`,
      `userDataSyncStoreManagement:`, `userDataSyncMachines:`,
      `userDataAutoSync:` and `IUserDataSyncResourceProviderService:` prefixes.
    - It calls `UserData::UserDataSync::Route(command, arguments)`.
    - `userDataSyncUtil:*` calls go to `UserData::UserDataSyncUtil::Route`.
    - Unknown commands under these prefixes return `None` and are reported as
      method-not-found.

---

## Phase 2: [Mountain][Mountain] ⛰️ Answers the No-Provider State 🗄️

[`Mountain`][Mountain] ⛰️ owns this phase.

3. **`UserDataSync::Route` ([`Mountain`][Mountain] ⛰️).**
    - **Action:** The route matches the command and returns the no-provider
      answer.
    - It reports the no-account and no-provider state rather than inventing sync
      data or accounts.
    - It ignores the arguments.

| Command                                                                                                | Answer                                                    |
| ------------------------------------------------------------------------------------------------------ | --------------------------------------------------------- |
| `userDataSync:_getInitialData`                                                                         | `[0, [], null]`                                           |
| `userDataSync:resolveContent`                                                                          | ack `UserDataSync:ResolveContent`                         |
| `userDataSync:hasPreviouslySynced`                                                                     | `false`                                                   |
| `userDataSync:hasLocalData`                                                                            | `false`                                                   |
| `userDataSync:accept` / `replace` / `reset`                                                            | ack `UserDataSync:<Method>`                               |
| `userDataSync:stop` / `pull`                                                                           | ack `UserDataSync:<Method>`                               |
| `userDataSync:turnOn` / `turnOff`                                                                      | ack `UserDataSync:<Method>`                               |
| `userDataSyncAccount:_getInitialData`                                                                  | ack `UserDataSyncAccount:GetInitialData`                  |
| `userDataSyncAccount:getAccount`                                                                       | ack `UserDataSyncAccount:GetAccount`                      |
| `userDataSyncStoreManagement:_getInitialData`                                                          | ack `UserDataSyncStoreManagement:GetInitialData`          |
| `userDataAutoSync:triggerSync` / `turnOn` / `turnOff`                                                  | ack `UserDataAutoSync:<Method>`                           |
| `userDataSyncMachines:getMachines`                                                                     | `[]`                                                      |
| `userDataSyncMachines:addCurrentMachine` / `removeCurrentMachine` / `renameMachine` / `setEnablements` | ack `UserDataSyncMachines:<Method>`                       |
| `IUserDataSyncResourceProviderService` list getters                                                    | `[]`                                                      |
| `IUserDataSyncResourceProviderService:getMachineId`                                                    | ack `IUserDataSyncResourceProviderService:GetMachineId`   |
| `IUserDataSyncResourceProviderService:resolveContent`                                                  | ack `IUserDataSyncResourceProviderService:ResolveContent` |

4. **Utility defaults ([`Mountain`][Mountain] ⛰️).**
    - `userDataSyncUtil:resolveDefaultIgnoredSettings` answers `[]`.
    - `userDataSyncUtil:resolveUserKeybindings` answers `{}`.
    - `userDataSyncUtil:resolveFormattingOptions` answers the default formatting
      options.
    - Unknown `userDataSyncUtil:*` commands return `None`.
    - No sync store is contacted; the answers are local constants.

---

## Phase 3: Account and Store Management Channels 🔐

[`Mountain`][Mountain] ⛰️ owns this phase.

5. **Account state.**
    - The workbench calls `userDataSyncAccount:_getInitialData` and
      `userDataSyncAccount:getAccount`.
    - [`Mountain`][Mountain] ⛰️ acknowledges both with no account data.
    - No OAuth flow, browser callback, token exchange or keyring write is
      started.
    - The workbench's account UI therefore shows the no-account state.

6. **Store management.**
    - The workbench calls `userDataSyncStoreManagement:_getInitialData`.
    - [`Mountain`][Mountain] ⛰️ acknowledges with the no-provider state.
    - `userDataSyncStoreManagement` does not persist a store configuration or
      contact a remote endpoint.
    - Auto-sync triggers (`userDataAutoSync:triggerSync`, `turnOn`, `turnOff`)
      are acknowledged without scheduling work.

---

## Phase 4: Machine and Resource Provider Queries 🧭

[`Mountain`][Mountain] ⛰️ owns this phase.

7. **Machine list.**
    - `userDataSyncMachines:getMachines` answers `[]`.
    - `addCurrentMachine`, `removeCurrentMachine`, `renameMachine` and
      `setEnablements` are acknowledged without persisting machines.

8. **Resource provider.**
    - The list getters on `IUserDataSyncResourceProviderService` answer `[]`:
      remote and local synced profiles, remote and local sync resource handles,
      associated resources, and local synced machines.
    - `getMachineId` and `resolveContent` are acknowledged without reading a
      store.

---

## Extension Storage via [Mountain][Mountain] ⛰️ 🗄️

- Extension `workspaceState` and `globalState` (`Memento`) are backed by
  [`Mountain`][Mountain] ⛰️'s storage IPC, not by a local file managed by the
  extension.
- The workbench storage service calls `storage:get`, `storage:set`,
  `storage:getItems`, `storage:updateItems`, `storage:delete` and
  `storage:keys`.
- `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Editor/Storage/Router.rs`
  dispatches those commands to the storage handlers.
- `storage:optimize` flushes pending debounced writes for both global and
  workspace scopes before a workspace close or hot reload.
- [`Mountain`][Mountain] ⛰️ hydrates the memento from disk at startup
  (`Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Memento.rs`),
  so the workbench's first `storage:getItems` sees the persisted map.
- The extension does not need to manage its own storage file.

---

## Extension Secrets via [Mountain][Mountain] ⛰️ Encryption 🔑

`context.secrets` uses [`Mountain`][Mountain] ⛰️'s AES-256-GCM encryption layer
rather than plaintext storage.

- **`secrets.store(key, value)`:**
    - The workbench's secret storage encrypts the value through the
      `encryption:encrypt` channel.
    - It stores the ciphertext under the `secret://<key>` storage key with
      `storage:set`.
- **`secrets.get(key)`:**
    - The workbench reads the ciphertext with `storage:get`.
    - It calls `encryption:decrypt` to recover the plaintext.
- **`secrets.delete(key)`:**
    - The workbench removes the `secret://<key>` entry from storage.

[`Mountain`][Mountain] ⛰️'s `Encryption` handlers
(`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Encryption/Encrypt.rs`
and `Decrypt.rs`) use AES-256-GCM:

- `encryption:encrypt` returns base64 `<12-byte nonce><ciphertext+tag>` and
  answers `""` for empty input.
- `encryption:decrypt` splits the 12-byte nonce, opens the blob and returns the
  plaintext; empty input, bad base64, a blob under 28 bytes or a failed open
  answer `""`.
- A fresh random nonce is used per call; associated data is empty.
- The 256-bit key is derived as `SHA-256("Land-Encryption-v1" + machine_id)` in
  `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Encryption/Key.rs`.
  The machine id comes from the macOS `IOPlatformUUID`, Linux `/etc/machine-id`
  (then dbus) or the Windows `MachineGuid`.
- The key is cached for the process lifetime, including a failed lookup.

- Ciphertext, not plaintext, is written to storage.
- The workbench fires its secret-change event after every store or delete call.
- When the workbench's encryption service reports encryption unavailable, its
  secret storage falls back to in-memory storage; the [`Mountain`][Mountain] ⛰️
  handlers are the persistent path.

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
- [Creating and Interacting with an Integrated
  Terminal][WorkflowCreatingAndInteractingWithAnIntegratedTerminal] - Workflow
  #7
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
[WorkflowCreatingAndInteractingWithAnIntegratedTerminal]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/CreatingAndInteractingWithAnIntegratedTerminal.md
[WorkflowRunningExtensionTests]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/RunningExtensionTests.md
[WorkflowTierGatedImplementationSelection]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/TierGatedImplementationSelection.md
[InterComponentProtocol]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md

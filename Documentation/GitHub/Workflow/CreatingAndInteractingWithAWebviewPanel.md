# Workflow Example #6: Creating and Interacting with a Webview Panel

**Goal:**

- An extension wants to show a custom user interface, such as a welcome page or
  a complex data visualization.
- The extension uses the `createWebviewPanel` API.
- The user interacts with the panel.
- The user sends messages back to the extension.

> [!NOTE] [`Cocoon`][Cocoon] 🦋 is the single-process `Node.js` host of the
> vanilla VS Code extension host (`extensionHostProcess.js` from
> [`Rest`][Rest] ⛱️, using `RPCProtocol`, `MainContext` and `ExtHostContext`).
> The extension-facing webview API is the stock VS Code API;
> [`Cocoon`][Cocoon] 🦋 relays the ext-host calls to [`Mountain`][Mountain] ⛰️
> and dispatches the reverse calls in `Protocol/Reverse.ts`.
> [`Mountain`][Mountain] ⛰️ owns the panel state, the
> `cocoon:request`/`cocoon:notify` relay and the `sky://` events;
> [`Wind`][Wind] 🍃 supplies the event names and [`Sky`][Sky] 🌌 renders the
> workbench webview panel.

---

## Table of Contents 📑

1. [Lifecycle Map](#lifecycle-map)
2. [Message Flow](#message-flow)
3. [Phase 1: Extension Creates the Webview](#phase-1-extension-creates-the-webview)
4. [Phase 2: Host Creates the Webview](#phase-2-host-creates-the-webview)
5. [Phase 3: UI Renders the Webview](#phase-3-ui-renders-the-webview)
6. [Phase 4: Extension Sets Content and Interacts](#phase-4-extension-sets-content-and-interacts)
7. [Serializer Registration and Restore](#serializer-registration-and-restore)
8. [Related Documentation](#related-documentation)

---

## Lifecycle Map 🗺️

```mermaid
stateDiagram-v2
    [*] --> Creating: Extension calls<br/>createWebviewPanel()

    state Creating {
        [*] --> SendRequest
        SendRequest --> Relay
        Relay --> SkyCreate
        note right of SkyCreate: $createWebviewPanel / $webview:create<br/>emits sky://webview/create
    }

    Creating --> Initialized: Sky opens workbench panel<br/>ext-host handle is reused

    state Initialized {
        [*] --> ReceiveHandle
        ReceiveHandle --> OpenPanel
        OpenPanel --> ReturnToExtension
        note right of ReturnToExtension: WebviewPanel handle is bound
    }

    Initialized --> ContentSet: Extension sets<br/>webview.html
    Initialized --> Active: Webview component<br/>created and visible

    state ContentSet {
        [*] --> SetHTML
        SetHTML --> RelaySetHTML
        note right of RelaySetHTML: $setHtml -> webview.setHtml<br/>emits sky://webview/set-html
    }

    ContentSet --> Active: Webview renders HTML

    state Active {
        [*] --> Ready
        Ready --> ReceivingMessages
        Ready --> FocusGain: User focuses
        FocusGain --> Ready
        Ready --> FocusLoss: User blurs
        FocusLoss --> Ready
    }

    state ReceivingMessages {
        [*] --> UserClicks
        UserClicks --> PostMessage
        PostMessage --> CocoonNotify
        note right of CocoonNotify: cocoon:notify webview.message<br/>with serialized buffers
        CocoonNotify --> ReverseDispatch
        ReverseDispatch --> FireEvent
        FireEvent --> ExtensionHandler
        note right of ExtensionHandler: ExtHostWebviews.$onMessage<br/>fires onDidReceiveMessage
    }

    ReceivingMessages --> Active

    Active --> Disposed: Extension disposes<br/>or user closes

    state Disposed {
        [*] --> Cleanup
        Cleanup --> ReverseDispose
        ReverseDispose --> NotifyClosed
        note right of NotifyClosed: webview.dispose<br/>ExtHostWebviewPanels.$onDidDisposeWebviewPanel
    }

    Disposed --> [*]
```

---

## Message Flow 🔄

```mermaid
sequenceDiagram
    participant Ext as Extension<br/>(in Cocoon)
    participant Cocoon as Cocoon<br/>(Vanilla Extension Host)
    participant Mountain as Mountain<br/>(Track + WebviewProvider)
    participant Sky as Sky/Wind<br/>(Workbench UI)
    participant User as User

    Ext->>Cocoon: createWebviewPanel(viewType, title, viewColumn, options)
    Cocoon->>Mountain: Relay $createWebviewPanel / $webview:create
    Mountain->>Sky: sky://webview/create {handle, viewType, title, options}
    Mountain-->>Cocoon: ack
    Cocoon-->>Ext: Return WebviewPanel

    Ext->>Cocoon: Assign panel.webview.html
    Cocoon->>Mountain: Relay $setHtml / webview.setHtml
    Mountain->>Sky: sky://webview/set-html {handle, html}
    Sky->>User: Render HTML in workbench webview

    User->>Sky: Click button<br/>acquireVsCodeApi().postMessage(...)
    Sky->>Mountain: MountainIPCInvoke cocoon:notify<br/>webview.message {handle, message, buffers}
    Mountain->>Cocoon: Reverse call webview.message
    Cocoon->>Ext: ExtHostWebviews.$onMessage<br/>fires onDidReceiveMessage

    alt Extension disposes
        Ext->>Cocoon: panel.dispose()
        Cocoon->>Mountain: Relay $disposeWebview / webview.dispose
        Mountain->>Sky: sky://webview/dispose
    else User closes
        User->>Sky: Close webview tab
        Sky->>Mountain: cocoon:notify webview.dispose
    end
    Mountain->>Cocoon: Reverse call webview.dispose
    Cocoon->>Ext: ExtHostWebviewPanels.$onDidDisposeWebviewPanel
```

---

## Phase 1: Extension Creates the Webview 🧩

[`Cocoon`][Cocoon] 🦋 owns this phase.

1. **Extension Activation ([`Cocoon`][Cocoon] 🦋).**
    - **Action:** An extension is activated in the vanilla extension host.
    - Its `activate()` function runs inside the single-process `Node.js` host
      that [`Cocoon`][Cocoon] 🦋 starts from [`Rest`][Rest] ⛱️.
    - The extension uses the stock `vscode` module; there is no separate
      `vscode` shim.

2. **`vscode.window.createWebviewPanel()` ([`Cocoon`][Cocoon] 🦋).**
    - **Action:** The extension calls `window.createWebviewPanel(...)`.
    - It provides a `viewType`, a `title`, a `viewColumn`, and `options`.
    - The `options` include enabling scripts, forms and local resources.
    - The vanilla ext-host `ExtHostWebviewPanels` builds the MainThread RPC call
      `$createWebviewPanel(extension, handle, viewType, initData, showOptions)`.
    - The call travels through `MainContext` to [`Cocoon`][Cocoon] 🦋's Relay.

3. **Relay
   (`Element/Cocoon/Source/Protocol/Relay/Function/Method/RelayMethod.ts`).**
    - **Action:** [`Cocoon`][Cocoon] 🦋's Relay maps
      `MainThreadWebviewPanelsShape/$createWebviewPanel` to `$webview:create`
      through the generated `MainThreadMethodTable`
      (`Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts`).
    - It sends the call to [`Mountain`][Mountain] ⛰️ over the extension-host
      channel.
    - The handle is minted by the ext host and reused by the host, so the reply
      and the workbench panel registry agree.

---

## Phase 2: Host Creates the Webview 🏔️

[`Mountain`][Mountain] ⛰️ owns this phase.

4. **Track webview effect
   (`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Webview/CreateEffect.rs`).**
    - **Action:** The `$createWebviewPanel` / `$webview:create` arm receives the
      request.
    - It projects the MainThread positional arguments into the named payload
      [`Sky`][Sky] 🌌 reads: `handle`, `viewType`, `title`, `options`,
      `iconPath`.
    - It emits the Tauri event `sky://webview/create`.
    - For the native webview-window path, `WebviewProvider` performs the
      host-side work described next.

5. **`WebviewProvider`
   (`Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/Contract/ImplWebviewProvider.rs`).**
    - **Action:** The `Webview::Provider::WebviewProviderTrait` implementation
      on `MountainEnvironment` owns panel state and lifecycle.
    - In the native window path, `CreateWebviewPanel` mints a UUID handle,
      builds a `WebviewStateDTO` with the content and panel options, and stores
      it in `ApplicationState.Feature.Webviews.ActiveWebviews`.
    - It creates a Tauri `WebviewWindow` for the panel on the localhost
      `WebviewHost` URL, installs the `webview-message` listener, and re-serves
      the cached HTML for the same `(extension, view type)` pair when one
      exists.
    - It emits `sky://webview/created` with `{ Handle, Title, ViewType }` and
      returns the handle.
    - `SetWebviewHTML` stores the HTML, refreshes the cross-panel cache, and
      emits `sky://webview/set-html` to the target window. A missing content
      security policy triggers `ExtHostWebviews$onMissingCsp` on `cocoon-main`.
    - View-provider and serializer registrations are stored in
      `ApplicationState.Feature.Webviews.{ViewProviders,Serializers}`; the
      serializer record keeps the opaque ext-host `options` value.

---

## Phase 3: UI Renders the Webview 🖼️

[`Wind`][Wind] 🍃 and [`Sky`][Sky] 🌌 own this phase.

6. **Webview bridge
   (`Element/Sky/Source/Function/Sky/Bridge/InstallWebView.ts`).**
    - **Action:** The bridge handles `sky://webview/create`.
    - It reads `handle`, `viewType`, `title`, `options` and `iconPath` from the
      payload.
    - When `__CEL_SERVICES__.WebviewPanels` exposes `openWebview`, it opens a
      real workbench webview panel with origin `webview-panel-${viewType}`.
    - It stores `{ input, webview }` in `__CEL_WEBVIEW_VIEWS_BY_HANDLE__`, keyed
      by the extension-host handle.
    - It wires `onMessage` → `cocoon:notify` `webview.message`, `onWillDispose`
      → `webview.dispose`, and active-editor changes → `webview.viewState`.
    - Pending HTML that arrived before the panel existed is replayed.
    - When the workbench service is unavailable, the bridge keeps a placeholder
      entry so later `set-html`, title and `postMessage` calls do not throw; the
      HTML stays cached for a later real panel.
    - [`Wind`][Wind] 🍃 owns the `sky://webview/*` event names in
      `Element/Wind/Source/IPC/SkyEvent.ts`; [`Sky`][Sky] 🌌 owns the rendering.

---

## Phase 4: Extension Sets Content and Interacts 🔄

[`Cocoon`][Cocoon] 🦋, [`Mountain`][Mountain] ⛰️, [`Sky`][Sky] 🌌 and
[`Wind`][Wind] 🍃 own this phase.

7. **Content assignment ([`Cocoon`][Cocoon] 🦋, continued).**
    - **Action:** The extension assigns
      `panel.webview.html = "<h1>Hello World</h1>"`.
    - The vanilla ext host sends `$setWebviewHtml` through `MainContext`.
    - [`Cocoon`][Cocoon] 🦋's Relay forwards it to [`Mountain`][Mountain] ⛰️ as
      `webview.setHtml`.
    - [`Mountain`][Mountain] ⛰️ emits `sky://webview/set-html` with
      `{ handle, html }` and stores the HTML on the panel state.

8. **HTML applied in [`Sky`][Sky] 🌌
   (`Element/Sky/Source/Function/Sky/Bridge/InstallWebView.ts`).**
    - **Action:** The bridge handles `sky://webview/set-html`.
    - It relays `cel:webview:set-html`, caches the HTML by view id and handle,
      and applies it through `ApplyHTMLToWebView` to the parked workbench
      webview.
    - "Hello World" now appears in the panel.

9. **User interaction ([`Sky`][Sky] 🌌, [`Mountain`][Mountain] ⛰️, and
   [`Cocoon`][Cocoon] 🦋).**
    - **Action:** The user clicks a button inside the webview's HTML.
    - The button calls
      `acquireVsCodeApi().postMessage({ command: 'doSomething' })` in the
      webview's content script.
    - The workbench webview raises `onMessage`; [`Sky`][Sky] 🌌's bridge
      serializes the message, extracting `ArrayBuffer` and typed-array payloads
      into base64 `buffers` and replacing them with
      `$$vscode_array_buffer_reference$$` placeholders.
    - [`Sky`][Sky] 🌌 invokes `MountainIPCInvoke` with `cocoon:notify` and
      method `webview.message`.
    - [`Mountain`][Mountain] ⛰️ forwards the reverse call to
      [`Cocoon`][Cocoon] 🦋.
    - [`Cocoon`][Cocoon] 🦋's `Protocol/Reverse.ts` dispatches `webview.message`
      to `ExtHostWebviews.$onMessage(handle, JSON, buffers)`; the base64 buffers
      are rebuilt as `VSBuffer` entries.

10. **Extension receives the message ([`Cocoon`][Cocoon] 🦋).**
    - **Action:** The extension's `panel.webview.onDidReceiveMessage` listener
      runs.
    - It receives the `{ command: 'doSomething' }` payload.
    - The communication loop is complete.
    - Extension-to-webview messages take the opposite path: `postMessage`
      travels through `webview.postMessage`, [`Mountain`][Mountain] ⛰️ emits
      `sky://webview/post-message`, and [`Sky`][Sky] 🌌 revives the buffers
      before posting into the workbench webview.

11. **Dispose and view state.**
    - **Action:** The extension calls `panel.dispose()`, or the user closes the
      panel.
    - [`Sky`][Sky] 🌌 sends `cocoon:notify` `webview.dispose`;
      [`Mountain`][Mountain] ⛰️ forwards it.
    - [`Cocoon`][Cocoon] 🦋's `Protocol/Reverse.ts` maps `webview.dispose` to
      `ExtHostWebviewPanels.$onDidDisposeWebviewPanel(handle)` for panels, or
      `ExtHostWebviewViews.$disposeWebviewView(handle)` when the payload carries
      a `viewId`.
    - `webview.viewState` maps to
      `ExtHostWebviewPanels.$onDidChangeWebviewPanelViewStates`, converting the
      1-based `viewColumn` to the 0-based `position`; view payloads map to
      `ExtHostWebviewViews.$onDidChangeWebviewViewVisibility`.
    - `webview.resolveView` maps to
      `ExtHostWebviewViews.$resolveWebviewView(handle, viewId, title, state, cancellationTokenStub)`.

---

## Serializer Registration and Restore 💾

A webview panel serializer lets an extension restore panels after a window
reload.

1. **Registration ([`Cocoon`][Cocoon] 🦋 → [`Mountain`][Mountain] ⛰️).**
    - The extension calls
      `vscode.window.registerWebviewPanelSerializer(viewType, serializer)`.
    - The vanilla ext host sends `$registerSerializer(viewType, options)`.
    - [`Cocoon`][Cocoon] 🦋's Relay forwards it to [`Mountain`][Mountain] ⛰️'s
      Track webview effect.
    - [`Mountain`][Mountain] ⛰️ calls
      `WebviewProvider.RegisterWebviewPanelSerializer(viewType, providerHandle, sidecar, options)`.
    - The trait method takes `Options: Option<Value>`; `WebviewProvider` records
      `{ Handle, Options, Sidecar }` in
      `ApplicationState.Feature.Webviews.Serializers`.
    - It emits `sky://webview/registerSerializer` with
      `{ known, options, previousHandle, providerHandle, sidecar, viewType }`.
      `known` and `previousHandle` report whether an earlier registration was
      replaced.
    - The options are opaque: they are forwarded and stored, not validated or
      interpreted, and the registration record is process-local.

2. **Resolver registration ([`Sky`][Sky] 🌌).**
    - [`Sky`][Sky] 🌌's `InstallWebView` handles
      `sky://webview/registerSerializer`.
    - It registers a `WebviewPanels.registerResolver` reviver for the view type.
    - `sky://webview/unregisterSerializer` disposes the reviver.

3. **Restore ([`Sky`][Sky] 🌌 → [`Mountain`][Mountain] ⛰️ →
   [`Cocoon`][Cocoon] 🦋).**
    - When the workbench restores a saved webview, the reviver mints a panel
      handle, parks `{ input, webview }` in `__CEL_WEBVIEW_VIEWS_BY_HANDLE__`,
      and forwards message and dispose notifications to [`Cocoon`][Cocoon] 🦋.
    - It sends `cocoon:request` `webview.deserialize` with
      `{ handle, viewType, initData, position }`; `initData.state` is the parsed
      `Webview.state` saved by the webview.
    - [`Mountain`][Mountain] ⛰️ forwards the request to [`Cocoon`][Cocoon] 🦋.
    - [`Cocoon`][Cocoon] 🦋's `Protocol/Reverse.ts` maps `webview.deserialize`
      to
      `ExtHostWebviewPanels.$deserializeWebviewPanel(handle, viewType, initData, position)`;
      `position` defaults to `0`.
    - The extension's serializer receives the panel and state, and the extension
      re-renders the content.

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

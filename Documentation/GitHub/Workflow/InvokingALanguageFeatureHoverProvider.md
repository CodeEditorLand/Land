# Workflow Example #3: Invoking a Language Feature (Hover Provider)

**Goal:**

- An extension has registered a Hover Provider.
- The user hovers the mouse over a word in the editor.
- The extension's logic is executed.
- The resulting tooltip is displayed in the UI.

---

## Table of Contents 📑

1. [Flow Map](#flow-map)
2. [Phase 1: Extension Registration](#phase-1-extension-registration)
3. [Phase 2: Host-Side Provider Registration](#phase-2-host-side-provider-registration)
4. [Phase 3: User Interaction and UI Request](#phase-3-user-interaction-and-ui-request)
5. [Phase 4: Host-Side Orchestration](#phase-4-host-side-orchestration)
6. [Phase 5: Extension Execution and Response](#phase-5-extension-execution-and-response)
7. [Phase 6: Final UI Update](#phase-6-final-ui-update)
8. [Resolve Methods](#resolve-methods)
9. [Inline Completions](#inline-completions)
10. [Related Documentation](#related-documentation)

---

## Flow Map 🗺️

```mermaid
sequenceDiagram
    participant Ext as Extension<br/>(in Cocoon)
    participant Cocoon as Cocoon<br/>(MainContext Relay / Reverse)
    participant Mountain as Mountain<br/>(Track and LanguageFeatureProvider)
    participant Sky as Sky<br/>(Language-Feature Bridge)
    participant UI as Rest Workbench / Monaco<br/>(User Interface)

    Note over Ext,UI: Phase 1: Registration
    Ext->>Cocoon: vscode.languages.registerHoverProvider()
    activate Cocoon
    Cocoon->>Cocoon: ExtHostLanguageFeatures stores provider with unique handle
    Cocoon->>Mountain: MainContext Relay<br/>ProcessMountainRequest registerHoverProvider
    deactivate Cocoon

    activate Mountain
    Mountain->>Mountain: Track dispatches LanguageFeature::RegisterProvider
    Mountain->>Mountain: Store ProviderRegistrationDTO in LanguageProviders
    deactivate Mountain

    Note over Ext,UI: Phase 2: User Hover Request
    UI->>Sky: User hovers over word
    activate Sky
    Sky->>Sky: Monaco hover controller triggers
    Sky->>Mountain: MountainIPCInvoke language:provideHover
    deactivate Sky

    Note over Ext,UI: Phase 3: Host Orchestration
    activate Mountain
    Mountain->>Mountain: ProviderLookup finds Hover provider for mylang
    Mountain->>Cocoon: Vine request $provideHover<br/>(handle, URI, position, context)
    activate Cocoon

    Note over Ext,UI: Phase 4: Extension Execution
    Cocoon->>Cocoon: Protocol/Reverse dispatches to ExtHostLanguageFeatures
    Cocoon->>Ext: Call provider.provideHover()
    activate Ext
    Ext-->>Cocoon: Return Hover object contents Hello World
    deactivate Ext
    Cocoon-->>Mountain: Return Hover reply
    deactivate Cocoon

    Note over Ext,UI: Phase 5: UI Update
    Mountain-->>Sky: Return hover data
    deactivate Mountain
    activate Sky
    Sky->>UI: Pass hover data to Monaco controller
    UI->>UI: Render tooltip widget
    deactivate Sky
```

---

## Phase 1: Extension Registration 📝

[`Cocoon`][Cocoon] 🦋 owns this phase.

1. **Extension Activation.**
    - **Action:** An extension, such as `my-lang-extension`, is activated by the
      vanilla extension host hosted in [`Cocoon`][Cocoon] 🦋.
    - Its `activate()` function is called.

2. **`vscode.languages.registerHoverProvider()`.**
    - **Action:** The extension's code calls
      `vscode.languages.registerHoverProvider('mylang', provider)`.
    - The vanilla `ExtHostLanguageFeatures` in the [`Rest`][Rest] ⛱️
      `extensionHostProcess.js` receives this call.
    - It stores the `provider` object in a local map. That object contains the
      `provideHover` method.
    - It associates the object with a new unique handle, such as `handle: 123`.
    - It serializes the provider metadata into a registration payload. The
      metadata includes the language selector `'mylang'` and the extension ID.
    - It sends `$registerHoverProvider` over `RPCProtocol` to the `MainContext`
      proxy. [`Cocoon`][Cocoon] 🦋's generated `MainContext` table classifies
      `MainThreadLanguageFeaturesShape/$registerHoverProvider` as `Relay`.

---

## Phase 2: Host-Side Provider Registration 🏔️

[`Mountain`][Mountain] ⛰️ owns this phase.

3. **[`Cocoon`][Cocoon] 🦋 Relay**
   ([`Element/Cocoon/Source/Protocol/Relay.ts`][Cocoon2]).
    - **Action:** [`Cocoon`][Cocoon] 🦋 forwards the `MainContext` call.
    - `Protocol/Relay` maps the shape-qualified method to
      [`Mountain`][Mountain] ⛰️'s wire method through `MethodTable`.
    - It posts `ProcessMountainRequest` to [`Mountain`][Mountain] ⛰️'s
      `Vine.CocoonService/ProcessMountainRequest` over loopback gRPC with the
      session token.

4. **[`Mountain`][Mountain] ⛰️ [`Vine`][Vine] 🌿 service and Track**
   ([`Element/Mountain/Configuration/Source/Vine/Server/MountainVinegRPCService.rs`][Mountain2],
   [`Environment/Language/ReactorProviders/Providers/Catalog.rs`][Mountain3]).
    - **Action:** `process_cocoon_request` dispatches the request through
      `Track::SideCarRequest`.
    - The camelCase MainThread `$register*` wires are StockRenderer-owned
      generated facts (`MainThreadOwnership::Rows`); the Track language-feature
      effect constructor no longer builds registration effects for them.
    - The provider catalog derives the wire's provider kind from the generated
      Rest ownership rows, `Registration::Const`, the Maintain-generated surface
      tables and the embedded Rest registration facts.

5. **`LanguageFeatureProvider` registration**
   ([`Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/Registration/RegisterProvider.rs`][Mountain4]).
    - **Action:** The `AppRuntime` executes the `RegisterProvider` effect.
    - The environment's implementation creates a `ProviderRegistrationDTO` and
      inserts it under the handle in
      `ApplicationState.Extension.ProviderRegistration.LanguageProviders`.
    - The DTO contains:
        - The handle `123`.
        - The provider type `Hover`.
        - The language selector.
        - The ID of the sidecar that owns it, `cocoon-main`.
        - The registration options (for example semantic-token legends or
          trigger characters).
    - [`Mountain`][Mountain] ⛰️ now knows that for the language "mylang",
      `cocoon-main` has a hover provider with handle `123`.

**Provider surface.** The generated `SurfaceDescriptor` transport projection
(`Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs`,
emitted by `Maintain.Codegen.Transport` from
`DeriveTransport/Source/Transport/Project/SurfaceDescriptor.rs`) is the
canonical surface-row owner; Mountain reads it through
`Surface::Projection::Surfaces` (`Rows`, `Override_Rows`, `Native`,
`Surface_Name`). The generated `ILanguageFeaturesService.rs` provider map
(`Maintain.Codegen.LanguageFeatureSurface`) and RPC tables
(`Maintain.Codegen.Protocol`) cover the provider variants, including
`DocumentRangeSemanticTokens`, `NewSymbolNames`, and `StructuralDiff`.
`Registration::Const` carries the snake-case registration rows, and the
camelCase MainThread registration wires come from the generated
`MainThreadOwnership::Rows` table.
`Environment/LanguageFeatureProvider` exposes the provider dispatch modules:
`Contract`, `DataTransfer`, `FeatureMethods`, `Lifecycle`, `Metadata`,
`Methods`, `ProviderLookup`, `Registration`, `State`, and `SyntaxHighlighting`.

---

## Phase 3: User Interaction and UI Request 🖱️

[`Sky`][Sky] 🌌 and [`Rest`][Rest] ⛱️ own this phase.

6. **Monaco Editor UI.**
    - **Action:** The user moves the mouse over a word in an editor showing a
      "mylang" file.
    - Monaco's internal hover controller is triggered.
    - It needs to fetch hover information for the current position.
    - This logic ultimately calls the workbench's `ILanguageFeaturesService`
      `getHover` path.

7. **[`Sky`][Sky] 🌌 language-feature bridge**
   ([`Element/Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures.ts`][Sky2]).
    - **Action:** `InstallLanguageFeatures` registers wildcard providers on the
      workbench's `__CEL_SERVICES__.LanguageFeatures` registries, including
      hover.
    - The hover provider invokes `MountainIPCInvoke` with the method
      `language:provideHover` and one positional payload carrying `uri`,
      `position: { line, character }` (zero-based), and `context`
      (`includeDeclaration`, `verbosity`) when the workbench supplies it.
    - `SkyBridge` carries the `sky://` channel traffic that backs these calls.

---

## Phase 4: Host-Side Orchestration 🔄

[`Mountain`][Mountain] ⛰️ calls into [`Cocoon`][Cocoon] 🦋 and back in this
phase.

8. **[`Mountain`][Mountain] ⛰️ language-feature IPC bridge**
   ([`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures/Routing/Route.rs`][Mountain5]).
    - **Action:** `MountainIPCInvoke` routes `language:provideHover` to the
      language-feature bridge.
    - The route resolves the payload's `uri` and zero-based `position` into a
      `Position` DTO and binds the payload's `requestId` as the request
      identifier so `language:cancelRequest` can cancel the in-flight forward.
    - It calls `ProvideRawValue` for `ProviderType::Hover` with the tagged URI,
      the one-based wire position, and the hover context.
    - Hover uses the raw reply path so the ext host's
      `canIncreaseVerbosity`/`canDecreaseVerbosity` fields survive.

9. **Provider lookup and forward**
   ([`Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/ProviderLookup.rs`][Mountain6],
   [`FeatureMethods/Provide/Completion/ProvideHover.rs`][Mountain7]).
    - **Action:** `GetMatchingProvider` derives the language id from the open
      documents (falling back to the URI extension, then `plaintext`) and
      returns the first `Hover` provider whose selector accepts the document.
    - The selector matcher accepts the canonical array, a `{ "language": ... }`
      object, and a plain string, treats `*` as a wildcard, and honours the
      selector's `scheme` and `pattern` filters.
    - It finds the registration with handle `123` belonging to `cocoon-main`.
    - It now knows it needs to ask `cocoon-main` to do the work.
    - `InvokeProvider::Dispatch` resolves the provider's exact ext-host method
      (`$provideHover`) and calls `ForwardCancellable`, which sends a
      [`Vine`][Vine] 🌿 request to `cocoon-main` with the document URI, the
      position, the original provider handle `123`, and the hover context.

---

## Phase 5: Extension Execution and Response ⚙️

[`Cocoon`][Cocoon] 🦋 owns this phase.

10. **[`Cocoon`][Cocoon] 🦋 [`Vine`][Vine] 🌿 server and Reverse dispatcher**
    ([`Element/Cocoon/Source/Protocol/Reverse/Language/Route/LanguageFeatureRoutes.ts`][Cocoon3]).
    - **Action:** [`Cocoon`][Cocoon] 🦋's [`Vine`][Vine] 🌿 gRPC server receives
      the `$provideHover` request.
    - `Protocol/Reverse.ts` looks up the route in `LanguageFeatureRoutes` and
      builds the ext-host argument list: handle, normalized URI, position, the
      hover context, and a `CancellationTokenStub`.
    - It dispatches to `ExtHostLanguageFeatures.$provideHover`.

11. **Vanilla extension host.**
    - **Action:** The vanilla `ExtHostLanguageFeatures` looks up the provider
      object associated with handle `123` in its local map.
    - It calls `provider.provideHover(document, position, token, context)`. The
      extension's code is now executing.
    - The extension's code returns a `Hover` object, such as
      `{ contents: ['Hello World'] }`.
    - The ext host converts the `Hover` object to the wire result shape.
    - It sends the result back to [`Mountain`][Mountain] ⛰️ as the response to
      the [`Vine`][Vine] 🌿 request.

---

## Phase 6: Final UI Update 🖥️

[`Mountain`][Mountain] ⛰️ and [`Sky`][Sky] 🌌 own this phase.

12. **[`Mountain`][Mountain] ⛰️ provider forward (continued).**
    - **Action:** The [`Vine`][Vine] 🌿 call to [`Cocoon`][Cocoon] 🦋 resolves
      with the hover reply.
    - The `ProvideHover` path succeeds, yielding the hover data.
    - The result is serialized.
    - It is sent back as the response to the original `MountainIPCInvoke` from
      step 7.

13. **[`Sky`][Sky] 🌌 language-feature bridge (continued).**
    - **Action:** The `MountainIPCInvoke` promise resolves with the hover data.
    - The bridge passes the hover data to Monaco's hover controller.

14. **Monaco Editor UI.**
    - **Action:** The hover controller receives the content.
    - It renders the tooltip widget on the screen.
    - The user now sees the "Hello World" tooltip.

---

## Resolve Methods 🔬

The same language-feature dispatch path also handles the resolve phase of
two-phase providers and the release notifications that follow them.

The following methods are routed through `Protocol/Reverse`'s language-feature
lifecycle routes and return results to the caller:

- `$resolveCodeAction`
- `$resolveCodeLens`
- `$resolveCompletionItem`
- `$resolveDocumentLink`
- `$resolveDropEdit`
- `$resolveInlayHint`
- `$resolvePasteEdit`
- `$resolveWorkspaceSymbol`

The matching release notifications (`$releaseCodeActions`, `$releaseCodeLenses`,
`$releaseCompletionItems`, `$releaseDocumentLinks`,
`$releaseDocumentOnDropEdits`, `$releaseDocumentSemanticTokens`,
`$releaseHover`, `$releaseInlayHints`, `$releasePasteEdits`,
`$releaseSignatureHelp`, `$releaseCallHierarchy`, `$releaseTypeHierarchy`,
`$releaseWorkspaceSymbols`) dispatch through
`LanguageFeatureLifecycleNotificationRoutes`.

---

## Inline Completions ✍️

The same language-feature dispatch path handles inline completion providers.
These providers are used by code completion tools such as Copilot.

- When an extension calls
  `vscode.languages.registerInlineCompletionItemProvider()`:
    - The vanilla ext host registers the provider and sends the inline
      completion registration through `MainContext`.
    - The generated Rest ownership rows classify
      `registerInlineCompletionsSupport` as StockRenderer-owned, and the
      provider catalog maps it to `ProviderType::InlineCompletion`.
- [`Sky`][Sky] 🌌's [`InstallInlineCompletions.ts`][Sky3] registers a wildcard
  provider on `Services.LanguageFeatures.inlineCompletionsProvider`.
    - Each request invokes `MountainIPCInvoke` with
      `language:provideInlineCompletions` and a unique `requestId`.
    - A cancelled token sends `language:cancelRequest`.
- When the editor requests completions:
    - [`Mountain`][Mountain] ⛰️ routes `language:provideInlineCompletions`
      through `ProvideInlineCompletionItems`, which forwards
      `$provideInlineCompletions` to the owning sidecar and annotates the reply
      with the provider handle and list/item identifiers.
    - The lifecycle routes (`$handleInlineCompletionDidShow`,
      `$handleInlineCompletionPartialAccept`,
      `$handleInlineCompletionEndOfLifetime`,
      `$handleInlineCompletionRejection`, `$freeInlineCompletionsList`,
      `$handleInlineCompletionSetCurrentModelId`,
      `$handleInlineCompletionSetProviderOption`) dispatch through
      `Protocol/Reverse`.
    - It returns `InlineCompletionItem[]` to the editor.

---

## Related Documentation 📖

- [Workflow][Workflow] - workflow index and per-Element architecture table
- [Application Startup and Handshake][WorkflowApplicationStartupAndHandshake] -
  Workflow #1
- [Opening a File from the UI][WorkflowOpeningAFileFromTheUI] - Workflow #2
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
[Cocoon2]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Source/Protocol/Relay.ts
[Mountain2]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Vine/Server/MountainVinegRPCService.rs
[Mountain3]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Environment/Language/ReactorProviders/Providers/Catalog.rs
[Mountain4]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Environment/Language/LanguageFeatureProvider/Registration/RegisterProvider.rs
[Sky2]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Source/Function/Sky/Bridge/InstallLanguageFeatures.ts
[Mountain5]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures/Routing/Route.rs
[Mountain6]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Environment/Language/LanguageFeatureProvider/ProviderLookup.rs
[Mountain7]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Environment/Language/LanguageFeatureProvider/FeatureMethods/Provide/Completion/ProvideHover.rs
[Cocoon3]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Source/Protocol/Reverse/Language/Route/LanguageFeatureRoutes.ts
[Sky3]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Source/Function/Sky/Bridge/InstallInlineCompletions.ts
[Workflow]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow.md
[WorkflowApplicationStartupAndHandshake]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/ApplicationStartupAndHandshake.md
[WorkflowOpeningAFileFromTheUI]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/OpeningAFileFromTheUI.md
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

# Workflow Example #10: Running Extension Tests

**Goal:**

- An extension developer wants to run automated tests for their extension.
- The extension runs inside the extension development host: the running Land
  editor ([`Mountain`][Mountain] ⛰️, [`Sky`][Sky] 🌌 and [`Cocoon`][Cocoon] 🦋)
  with the extension loaded from a development path.
- The extension registers test controllers and run profiles through
  `vscode.tests`.
- The developer triggers a run from the Testing panel or a command.
- [`Mountain`][Mountain] ⛰️ proxies the run to [`Cocoon`][Cocoon] 🦋's extension
  host, streams the results to [`Sky`][Sky] 🌌, and the extension receives
  test-result callbacks.

> [!NOTE] [`Cocoon`][Cocoon] 🦋 hosts the vanilla VS Code extension host from
> [`Rest`][Rest] ⛱️ in its single-process `Node.js` host.
> [`Mountain`][Mountain] ⛰️'s `TestProvider` registers controllers, proxies test
> runs to [`Cocoon`][Cocoon] 🦋 (`ExtHostTesting$runControllerTests`) and
> publishes results over `sky://tests/*`. [`Sky`][Sky] 🌌's
> `Bridge/InstallTests.ts` registers `ITestController` adapters with
> `ITestService`, applies run, profile and diff updates, and keeps coverage as a
> DOM relay.

---

## Table of Contents 📑

1. [Verification Status](#verification-status)
2. [Flow Map](#flow-map)
3. [Phase 1: Test Discovery and Controller Registration](#phase-1-test-discovery-and-controller-registration)
4. [Phase 2: Initiating the Test Run](#phase-2-initiating-the-test-run)
5. [Phase 3: Test Execution in the Extension Host](#phase-3-test-execution-in-the-extension-host)
6. [Phase 4: Remote Control and Result Reporting](#phase-4-remote-control-and-result-reporting)
7. [Phase 5: Completion Callbacks and Follow-ups](#phase-5-completion-callbacks-and-follow-ups)
8. [Related Documentation](#related-documentation)

---

## Verification Status ⚠️

This workflow describes the test-controller and test-run architecture.

- Verify the host provider against
  [`Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider.rs`](https://github.com/CodeEditorLand/Land/tree/Current/Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider.rs).
- Verify the [`Sky`][Sky] 🌌 bridge against
  [`Element/Sky/Source/Function/Sky/Bridge/InstallTests.ts`](https://github.com/CodeEditorLand/Land/tree/Current/Element/Sky/Source/Function/Sky/Bridge/InstallTests.ts).
- Verify the extension-host callbacks against
  [`Element/Cocoon/Source/Protocol/Reverse.ts`](https://github.com/CodeEditorLand/Land/tree/Current/Element/Cocoon/Source/Protocol/Reverse.ts)
  and
  [`Element/Cocoon/Source/Protocol/Reverse/Testing/Route/TestingRequestRoutes.ts`](https://github.com/CodeEditorLand/Land/tree/Current/Element/Cocoon/Source/Protocol/Reverse/Testing/Route/TestingRequestRoutes.ts).

---

## Flow Map 🗺️

```mermaid
sequenceDiagram
    participant Dev as Developer
    participant UI as Sky Workbench<br/>(Testing panel)
    participant Cocoon as Cocoon<br/>(Vanilla Ext Host)
    participant Mountain as Mountain<br/>(TestProvider)
    participant Ext as Extension<br/>(Test Controller)

    Dev->>UI: Run Tests (Testing panel or command)
    UI->>Cocoon: cocoon:request test.runTests
    Cocoon->>Ext: ExtHostTesting.$runControllerTests
    Ext->>Ext: Run mocha or the extension test runner
    Ext->>Cocoon: Test result events and updates
    Cocoon->>Mountain: Relay MainThreadTesting updates
    Mountain->>UI: sky://tests/run-started<br/>sky://tests/run-updated<br/>sky://tests/run-ended
    UI->>UI: Apply to ITestResultService<br/>Testing panel renders
    Mountain->>Cocoon: ExtHostTesting$publishTestResults
    Cocoon->>Ext: vscode.tests.onDidChangeTestResults
    UI->>Cocoon: Follow-ups, related tests, cancellation
```

---

## Phase 1: Test Discovery and Controller Registration 🔍

[`Cocoon`][Cocoon] 🦋, [`Mountain`][Mountain] ⛰️, and [`Sky`][Sky] 🌌 own this
phase.

1. **Extension manifest (`package.json`).**
    - **Action:** The extension being developed includes a `"test"` script in
      its `package.json`.
    - An example is `"test": "node ./test/runTest.js"`.
    - The extension's `activate()` function creates one or more test controllers
      through `vscode.tests.createTestController(...)`.
    - The controller provides test items, run profiles and a run handler.

2. **Launching the extension development host ([`Mountain`][Mountain] ⛰️ and
   [`Cocoon`][Cocoon] 🦋).**
    - **Action:** The developer launches Land with the extension available as a
      development extension.
    - [`Mountain`][Mountain] ⛰️'s extension scanner
      (`Element/Mountain/Configuration/Source/Binary/Host/Extension/ScanPathConfigure.rs`)
      adds the path named by the `Probe` environment variable to the scan paths.
      This is the current equivalent of `--extensionDevelopmentPath`; extensions
      there always load regardless of enablement state.
    - [`Cocoon`][Cocoon] 🦋's vanilla extension host activates the extension in
      development mode.
    - The extension runs in the same
      [`Mountain`][Mountain] ⛰️/[`Sky`][Sky] 🌌/[`Cocoon`][Cocoon] 🦋 instance
      the developer is using; [`Mountain`][Mountain] ⛰️ does not spawn a second
      test instance.
    - `ConstructExtensionHostInitializationData`
      (`Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/ExtensionHost/ConstructExtensionHostInitializationData.rs`)
      sends `extensionDevelopmentLocationURI: []`,
      `extensionTestsLocationURI: null` and `isExtensionDevelopmentDebug: false`
      to the ext host.

3. **Controller registration ([`Cocoon`][Cocoon] 🦋 → [`Mountain`][Mountain] ⛰️
   → [`Sky`][Sky] 🌌).**
    - **Action:** The extension calls `vscode.tests.createTestController`.
    - The vanilla ext-host `ExtHostTesting` sends `$registerTestController`
      through `MainContext`.
    - [`Cocoon`][Cocoon] 🦋's Relay forwards the testing family to
      [`Mountain`][Mountain] ⛰️.
    - [`Mountain`][Mountain] ⛰️'s `TestProvider.RegisterTestController` stores
      the controller with sidecar `cocoon-main`, active state and supported
      types `unit`/`integration`.
    - It mirrors the controller into `Feature.MainThread.Testing.Controllers`
      and emits `TestRegistered` plus `sky://tests/controller-created`.
    - [`Sky`][Sky] 🌌's `InstallTests` handles `sky://tests/controller-created`
      and registers an `ITestController` adapter with `ITestService`, keyed by
      controller id.
    - The adapter's `runTests`, `startContinuousRun`, `refreshTests`,
      `syncTests`, `configureRunProfile`, `expandTest` and `getRelatedCode` call
      the [`Cocoon`][Cocoon] 🦋 reverse routes `test.runTests`,
      `test.startContinuousRun`, `test.refreshTests`, `test.syncTests`,
      `test.configureRunProfile`, `test.expandTest` and `test.getRelatedCode`.
    - Profiles arrive on `sky://tests/profile` and are registered through
      `ITestProfileService`; a profile received before its controller adapter is
      registered is queued and applied when the adapter registers.
    - Test diffs arrive on `sky://tests/diff` and are revived and passed to
      `ITestService.publishDiff`.

---

## Phase 2: Initiating the Test Run 🚀

[`Sky`][Sky] 🌌, [`Cocoon`][Cocoon] 🦋, and [`Mountain`][Mountain] ⛰️ own this
phase.

4. **User action ([`Sky`][Sky] 🌌).**
    - **Action:** The developer opens the Testing panel or runs a test command.
    - The workbench asks the `ITestController` adapter to run the selected tests
      or profile.
    - `InstallTests` sends `cocoon:request` `test.runTests` to
      [`Cocoon`][Cocoon] 🦋.
    - [`Cocoon`][Cocoon] 🦋's reverse testing routes map `test.runTests` to
      `ExtHostTesting.$runControllerTests`.

5. **Host-initiated run ([`Mountain`][Mountain] ⛰️).**
    - **Action:** A run initiated through [`Mountain`][Mountain] ⛰️'s
      `Testing::QualityTesting` calls
      `TestProvider.RunTests(controllerId, request)`.
    - [`Mountain`][Mountain] ⛰️ mints a numeric `test-run-<N>` id from
      `Feature.MainThread.Testing.NextRunID`.
    - It records a `Queued` run in `Feature.MainThread.Testing.Runs` and emits
      `TestRunStarted` plus `sky://tests/run-started` with the
      run/profile/include/exclude shape.
    - It proxies the run to [`Cocoon`][Cocoon] 🦋 with
      `ExtHostTesting$runControllerTests` and a 300-second timeout.
    - A sidecar-less (native) controller is an explicit unsupported outcome: the
      run records `status: "skipped"`, `unsupported: true` and a reason, and
      `sky://tests/run-ended` carries the same fields.

6. **Run lifecycle in [`Sky`][Sky] 🌌
   (`Element/Sky/Source/Function/Sky/Bridge/InstallTests.ts`).**
    - **Action:** `sky://tests/run-started` creates a live result through
      `ITestResultService.createLiveResult` only when no result with that run id
      already exists; a workbench-initiated run already owns its result.
    - `sky://tests/task-started` and `sky://tests/task-finished` add and
      complete tasks.
    - `sky://tests/run-updated` applies the ordered ext-host updates (`tests`,
      `state`, `messages`, `output`) to the live result with revived URIs,
      ranges, messages and buffers.
    - `sky://tests/run-ended` completes only the results [`Sky`][Sky] 🌌
      created, leaving workbench-owned results to
      `ITestService.runResolvedTests`.

---

## Phase 3: Test Execution in the Extension Host 🧪

[`Cocoon`][Cocoon] 🦋 owns this phase.

7. **Extension test runner ([`Cocoon`][Cocoon] 🦋).**
    - **Action:** `ExtHostTesting.$runControllerTests` runs the extension's test
      controller and its run handler.
    - The handler typically starts a test runner such as `mocha` or the
      extension's own harness.
    - Test files are loaded in the same extension-host process; there is no
      separate test [`Cocoon`][Cocoon] 🦋 process and no `VSCODE_IPC_HOOK_CLI`
      mode.
    - The extension's test code uses the stock `vscode` API. A test file looks
      like this:

    ```typescript
    import * as assert from "assert";

    import * as vscode from "vscode";

    test("My Extension Feature", async () => {
    	await vscode.commands.executeCommand("my-extension.doSomething");
    	const document = vscode.workspace.textDocuments[0];
    	assert.strictEqual(document.getText(), "Expected Result");
    });
    ```

    - A controller run handler creates a test run and reports results:

    ```typescript
    const controller = vscode.tests.createTestController(
    	"my-extension",
    	"My Extension",
    );

    controller.createRunProfile(
    	"Run",
    	vscode.TestRunProfileKind.Run,
    	async (request, token) => {
    		const run = controller.createTestRun(request);
    		const test = controller.items.get("my-test");
    		if (test) {
    			run.started(test);
    			// Execute the test and report pass/fail, messages and output.
    			run.passed(test);
    		}
    		run.end();
    	},
    );
    ```

8. **Extension-host API calls ([`Cocoon`][Cocoon] 🦋 and
   [`Mountain`][Mountain] ⛰️).**
    - **Action:** The test calls `vscode.commands.executeCommand(...)`,
      `vscode.workspace.textDocuments` and other APIs.
    - The vanilla ext host serves them; calls that need the workbench main
      thread go through `MainContext` and [`Cocoon`][Cocoon] 🦋's Relay to
      [`Mountain`][Mountain] ⛰️.
    - The workbench state updates in the same instance.
    - The result travels back to the extension host.

9. **Result streaming ([`Cocoon`][Cocoon] 🦋 → [`Mountain`][Mountain] ⛰️ →
   [`Sky`][Sky] 🌌).**
    - **Action:** The ext host sends test updates through `MainThreadTesting`
      (`$appendTestMessagesInRun`, `$appendOutputToRun`, `$appendCoverage`,
      `updateTestStateInRun`, and the run lifecycle updates).
    - [`Cocoon`][Cocoon] 🦋's Relay forwards the testing family to
      [`Mountain`][Mountain] ⛰️'s `MainThreadTesting` family
      (`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadTesting.rs`).
    - [`Mountain`][Mountain] ⛰️ stores the updates in the shared
      `Feature.MainThread.Testing` run registry.
    - `TestProvider` emits `sky://tests/result` per result and
      `sky://tests/run-updated` with synthetic test items plus state updates.
    - [`Sky`][Sky] 🌌's `InstallTests` applies them to the live result.
    - `sky://tests/coverage` applies serialized file coverage through
      `__CEL_SERVICES__.ApplyTestCoverage`; the coverage id is preserved so the
      workbench's coverage details callback can relay `test.getCoverageDetails`
      to [`Cocoon`][Cocoon] 🦋's `ExtHostTesting.$getCoverageDetails`.

---

## Phase 4: Remote Control and Result Reporting 📊

[`Mountain`][Mountain] ⛰️, [`Sky`][Sky] 🌌, and [`Cocoon`][Cocoon] 🦋 own this
phase.

10. **Run completion ([`Mountain`][Mountain] ⛰️).**
    - **Action:** The run reaches a terminal status.
    - `TestProvider` calculates the status from the stored per-test results:
      empty results -> `Passed`; any `Errored` -> `Errored`; else any `Failed`
      -> `Failed`; else `Passed`; unknown run -> `Errored`.
    - It stores `status` and `finishedAt` in both registries and emits
      `sky://tests/run-ended` plus `TestRunStatusChanged`.
    - [`Sky`][Sky] 🌌 completes the result it created; a workbench-owned run is
      completed by `ITestService.runResolvedTests`.

11. **Result publication to the extension host ([`Mountain`][Mountain] ⛰️ →
    [`Cocoon`][Cocoon] 🦋).**
    - **Action:** For a terminal run, [`Mountain`][Mountain] ⛰️ builds the
      vanilla `ISerializedTestResults` shape from the stored results map and
      item registry.
    - It fills each serialized task state's `messages` from the stored
      `$appendTestMessagesInRun` entries, attaches the task's real output
      buffers from `$appendOutputToRun`, and sets `hasCoverage` from
      `$appendCoverage`.
    - It sends `ExtHostTesting$publishTestResults` to [`Cocoon`][Cocoon] 🦋.
    - [`Cocoon`][Cocoon] 🦋's reverse route fires
      `vscode.tests.onDidChangeTestResults`.
    - A publish is sent at most once per run and only for terminal runs with a
      `finishedAt` or terminal status; no result item is invented.

12. **Test results displayed ([`Sky`][Sky] 🌌).**
    - **Action:** The workbench Testing panel renders the completed run and
      per-test states.
    - The extension's `onDidChangeTestResults` listener receives the serialized
      results.
    - The test run is complete.

---

## Phase 5: Completion Callbacks and Follow-ups 🔔

[`Mountain`][Mountain] ⛰️, [`Sky`][Sky] 🌌, and [`Cocoon`][Cocoon] 🦋 own this
phase.

13. **Run state machine ([`Mountain`][Mountain] ⛰️).**
    - Every run record starts with `phase: "RunStarted"`.
    - A terminal run records `phase: "ResultsPublished"` and
      `resultsPublishedAt` after `ExtHostTesting$publishTestResults` succeeds.
    - Pruned or unregistered runs receive `ExtHostTesting$disposeRun` and record
      `phase: "RunDisposed"`.
    - The `Cancelled` branch is sent by [`Sky`][Sky] 🌌 for workbench
      cancellations and by [`Mountain`][Mountain] ⛰️'s
      `MainThreadTesting.unregisterTestController` for non-terminal runs;
      [`Mountain`][Mountain] ⛰️ records the outcome when the ext host reports
      `$finishedExtensionTestRun` with real per-test results.

14. **Profile and diff callbacks ([`Mountain`][Mountain] ⛰️ →
    [`Cocoon`][Cocoon] 🦋).**
    - Profile changes send `ExtHostTesting$setDefaultRunProfiles` with the
      `getGroupDefaultProfiles` map for the Run (2), Debug (4) and Coverage (8)
      bitsets.
    - The ext-host diff subscription replays stored batches as
      `ExtHostTesting$acceptDiff`.
    - [`Sky`][Sky] 🌌's `InstallTests` forwards
      `ITestProfileService.onDidChange` through
      `ExtHostTesting$setDefaultRunProfiles` and relays follow-ups and related
      tests:
        - `ExtHostTesting$provideTestFollowups`
        - `ExtHostTesting$executeTestFollowup`
        - `ExtHostTesting$disposeTestFollowups`
        - `ExtHostTesting$getTestsRelatedToCode`
    - Workbench cancellation is forwarded through
      `ExtHostTesting$cancelExtensionTestRun`.
    - [`Sky`][Sky] 🌌's `InstallTests` mirrors vanilla `MainThreadTesting` for
      workbench-owned runs: a `completed` result is serialized with
      `toJSONWithMessages()` and sent as `ExtHostTesting$publishTestResults`, a
      `removed` result as `ExtHostTesting$disposeRun`, and a profile change as
      `ExtHostTesting$setDefaultRunProfiles`.
    - Runs [`Sky`][Sky] 🌌 created from `sky://tests/run-started` are skipped in
      that workbench-owned path because [`Mountain`][Mountain] ⛰️ publishes them
      from its own run registry.

> [!IMPORTANT] [`Mountain`][Mountain] ⛰️ sends `extensionTestsLocationURI: null`
> in the extension-host init data. The standalone extension test-runner reverse
> routes (`$extensionTestsExecute`, `$test_latency`, `$test_up`, `$test_down`)
> exist in [`Cocoon`][Cocoon] 🦋's `TestRunnerRequestRoutes.ts`, but
> `$extensionTestsExecute` rejects when the ext host has no
> `extensionDevelopmentLocationURI` / `extensionTestsLocationURI` in its init
> data. Use the Testing API and the Testing panel for extension tests in the
> running extension development host.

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
- [User Data Synchronization][WorkflowUserDataSynchronization] - Workflow #9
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
[WorkflowUserDataSynchronization]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/UserDataSynchronization.md
[WorkflowTierGatedImplementationSelection]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/TierGatedImplementationSelection.md
[InterComponentProtocol]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md

# Browser FSA runtime compatibility matrix — 2026-12-30

Scope: real Windows runtime evidence for the Capri-owned browser-process file chooser cancellation policy. This is a runtime compatibility matrix, not a declaration that FR-014 is complete.

## Outcome

- **WebView2 Preview / Canary 162.0.4496.0:** PASS on Windows x64 and Windows 11 ARM64. Capri-owned `mode=cancel` emitted browser-process events with `mode=selectSingle` and the expected `type` for all three File System Access (FSA) picker APIs. Each Promise rejected with `AbortError`. The observer was read-only and did not install a second interception policy.
- **WebView2 Dev 161.0.4465.0:** FAIL CLOSED on Windows 11 ARM64. The app-owned cancellation event had no `type`; the passive observer saw `mode=selectSingle` but `type=absent`. It did not count as proof, and the smoke test failed rather than falling back.
- **Evergreen Stable 159.0.4402.78:** FAIL CLOSED on Windows 11 ARM64 integrated PR validation. The app reported browser-process chooser cancellation as disabled (`enabled=false`) and refused to continue. The dedicated Stable FSA workflow run also failed earlier at `cargo fmt --check`, before launching WebView2, so it provides no additional runtime evidence.
- **Production Stable compatibility remains NOT VERIFIED / BLOCKED.** The only complete three-picker runtime proof is Preview Canary 162. Preview success cannot be promoted to production Stable.

## Canary 162 — x64

- Workflow run: https://github.com/lmacrifilho-prog/Capri/actions/runs/52853567798
- Job: `163617030125` — success.
- Commit: `3140513d7a496a99b37571cdd46c1fcb945d4873`.
- Runtime: Microsoft-signed WebView2 Preview 162.0.4496.0, x64.
- Artifact: `capri-browser-mode-handshake-canary162`, ID `18286872892`, 260,379 bytes; SHA-256 `0a7d391c178ab35f16c4430fd52922102365124243cd632620e8aa7c10976ea9`.
- Artifact evidence: `capri-browser-session-canary162-mode-handshake.png.fsa-picker-probes.txt`, embedded runtime identity, file-chooser event, external CDP event, isolated browser screenshot, and application screenshot.
- FSA evidence:
  - `showOpenFilePicker` → `type=openFile` → `AbortError`.
  - `showSaveFilePicker` → `type=saveFile` → `AbortError`.
  - `showDirectoryPicker` → `type=directory` → `AbortError`.
  - All events had `mode=selectSingle`, no `backendNodeId`, no `requestId`, and source `CapriApplicationHandler`.
  - Passive observer confirmed application-owned cancellation; observer interception was disabled and no second interception policy was installed.
  - A third CDP session could not enable legacy interception while Capri's app-owned `mode=cancel` session remained active.
  - HTTPS CONNECT traversed the DNS-pinned proxy; isolated profile was removed after WebView2 closed; process exited cleanly.

## Canary 162 — native Windows 11 ARM64

- Workflow run: https://github.com/lmacrifilho-prog/Capri/actions/runs/52853293665
- Job: `163616129200` — success.
- Commit: `57925b8a0e530cc38ce189f7acdd8d6a89201588`.
- Runtime: Microsoft-signed WebView2 Preview 162.0.4496.0, ARM64.
- Artifact: `capri-browser-windows11-arm64-canary162`, ID `18288215186`, 250,033 bytes; SHA-256 `d4c6847ba48bf870ba322a8a3e5fae3134e77b940661e49aae4f9267c98782ed`.
- Artifact evidence: `capri-browser-session-canary162-windows11-arm64.png.fsa-picker-probes.txt`, runtime identity, chooser event, screenshots, metrics and proxy marker.
- All three pickers emitted their typed browser-process event and rejected with `AbortError`. Passive observer remained read-only. The native ARM64 GUI path and isolated profile cleanup passed.
- Infrastructure unit/test summaries in this job include 135 passing infrastructure tests and one passing skill-catalog import test; all are on Preview 162 diagnostic commit, not the PR #32 head.

## Dev 161 — native Windows 11 ARM64

- Workflow run: https://github.com/lmacrifilho-prog/Capri/actions/runs/52847356061
- Job: `163596015452` — failure, intentionally fail-closed.
- Commit: `4e9ffa19682f99a69fab78657cd879e1abd4e1ea`.
- Runtime: WebView2 Dev 161.0.4465.0, ARM64.
- Artifact: ID `18287268370`, 216,176 bytes; SHA-256 `472111ad08846e8cde98b72441855a608e3fa47715120df2ab704d524f1301e2`.
- The runtime advertised `mode=cancel`; Capri configured its own mode and received an initial `openFile` event. The passive FSA observer then received `{"frameId":"798F222DB9094EF0E18264656F584D10","mode":"selectSingle"}` for `showOpenFilePicker`, without a `type` field. The assertion required `type=openFile`; it failed closed.
- This result shows that protocol capability/command acceptance alone is insufficient. The emitted event schema and all three API Promise outcomes must be verified.

## Evergreen Stable 159 — Windows 11 ARM64

- Integrated PR workflow run: https://github.com/lmacrifilho-prog/Capri/actions/runs/52844690388
- GUI job: `163586881665` — failure at the Browser feature gate; the rest of the GUI fixture runs (native window, skill review, Agents recovery and MCP discovery) passed.
- Runtime version confirmed by CI: `159.0.4402.78`.
- The Browser session reported `enabled=false` and the script stopped before treating it as a usable Browser session. It did not fall back to legacy renderer interception.
- Separate dedicated Evergreen Stable FSA run: https://github.com/lmacrifilho-prog/Capri/actions/runs/52852566002; job `163613619552` failed at `cargo fmt --check` before WebView2 launch. Its 536-byte artifact contains runtime identity only; it is not a picker runtime test.
- This matrix therefore classifies Stable 159 as **observed fail-closed / FSA unavailable**, not as a successful browser-process picker test.

## Official runtime release context

Microsoft Edge Stable release notes list Stable 159.0.4402.78 (December 21, 2026) as the latest Stable update as of the date of this matrix. Microsoft release scheduling lists Stable 160 for the week of January 7, 2027, while Stable 162 is planned for February 4, 2027. This explains why Preview Canary 162 is not equivalent to a production Evergreen runtime on December 30, 2026.

- Stable release notes: https://learn.microsoft.com/en-us/deployedge/microsoft-edge-relnote-stable-channel
- Release schedule: https://learn.microsoft.com/en-us/deployedge/microsoft-edge-release-schedule
- WebView2 Runtime release notes: https://learn.microsoft.com/en-us/microsoft-edge/webview2/release-notes/runtime

## Acceptance impact

- The protocol implementation is **proven on Preview Canary 162 x64 and ARM64** for all three FSA APIs.
- Runtime gating is **proven to fail closed** on Dev 161 (missing event type) and Stable 159 (browser-process capability unavailable).
- FR-014 remains Must and **OPEN / NOT READY** until an approved production-runtime plan exists and an Evergreen Stable runtime supports the required app-owned browser-process cancellation event for all three picker APIs.
- Do not treat command acceptance, an initial synthetic HTML `input[type=file]` event, or an untyped event as proof.
- Do not switch to legacy renderer interception or enable navigation when capability proof fails.
- No requirement, baseline, permission, dependency, production code, PR, or release was changed by this matrix.


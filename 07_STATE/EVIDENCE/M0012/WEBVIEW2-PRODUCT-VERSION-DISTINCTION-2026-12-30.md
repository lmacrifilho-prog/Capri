# WebView2 product/version identity audit — 2026-12-30

## Finding

Microsoft publishes separate release-note streams for Microsoft Edge Stable and the WebView2 Runtime. The pages available on 2026-12-30 list:

- Microsoft Edge Stable 159.0.4402.78 — Edge browser update dated Dec. 21, 2026.
- Microsoft WebView2 Runtime release notes list 159.0.4402.55 — Runtime release dated Dec. 15, 2026.

These are distinct product documentation streams. The fact that the version string appears in Edge release notes does not prove that an app is using the WebView2 Runtime; conversely, the Runtime release-notes page listing .55 does not override a verified installation artifact showing a later Evergreen Runtime version.

Official references:
- WebView2 Runtime release notes: https://learn.microsoft.com/en-us/microsoft-edge/webview2/release-notes/runtime
- Runtime 159 release notes: https://learn.microsoft.com/en-us/microsoft-edge/webview2/release-notes/runtime/159
- Edge Stable release notes: https://learn.microsoft.com/en-us/deployedge/microsoft-edge-relnote-stable-channel

## Direct artifact reconciliation

The earlier Stable diagnostic artifacts were downloaded and inspected:

- Windows 11 ARM64 host / x64 app and runtime — run #52576479329, artifact #18168109480.
- Windows Server 2022 native x64 — run #52577051498, artifact #18170355539.

Both artifacts contain an explicit runtime identity record:
- Product=Microsoft WebView2 Evergreen Runtime
- RuntimeVersion=159.0.4402.78
- Architecture=x64
- Runtime executable under `C:\Program Files (x86)\Microsoft\EdgeWebView\Application\159.0.4402.78\msedgewebview2.exe`
- Runtime and installer Authenticode signatures valid and signed by Microsoft Corporation.
- The runtime version was read from the WebView2 Runtime registration key and matched against the exact executable's file version and x64 PE machine.

The embedded-process CDP schema files independently report RuntimeVersion=159.0.4402.78. Both hosts exposed `enabled,cancel` only, no `mode`, and emitted the legacy renderer-shaped event with `backendNodeId`, without `type`. The external observer's accepted `mode=cancel` command does not change the embedded schema result and is not an app-owned cancellation proof.

Therefore the existing matrix's Stable 159.0.4402.78 value is verified as the actual Evergreen WebView2 Runtime version in those two test environments. Do not relabel it as Edge-only. The discrepancy is that the Runtime release-notes page currently surfaced lists .55 while the Microsoft Evergreen installer delivered a registered, Microsoft-signed .78 Runtime in the inspected CI artifacts. Record the artifact as the direct test-environment evidence and the documentation discrepancy separately.

## CI installation audit

The new isolated Stable diagnostic workflow `.github/workflows/m0012-webview2-evergreen-legacy-cancel-fsa.yml` installs the official Evergreen x64 Runtime bootstrapper, reads the WebView2 Runtime registration key, locates `msedgewebview2.exe`, and requires its file version to match the registered Runtime version. It also verifies Microsoft Authenticode signatures and PE machine x64 before setting `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER`.

The new Stable diagnostic run #52841866580 is still queued at the time of this record; no new runtime version or picker outcome is inferred from that queued run.

The Dev 161 diagnostic is explicitly a preview-runtime test installed through the Microsoft Edge Dev ARM64 MSI. Its report distinguishes Edge browser and WebView2 executable versions and verifies signatures and ARM64 PE architecture. It remains preview-only evidence.

## Decision

R6 remains OPEN / BLOCKED. No PASS promotion, production fallback to Edge Preview, merge, or change to `main` is authorized by this audit.

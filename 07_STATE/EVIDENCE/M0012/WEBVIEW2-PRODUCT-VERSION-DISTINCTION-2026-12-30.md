# WebView2 product/version identity audit — 2026-12-30

## Finding

Microsoft publishes separate release-note streams for Microsoft Edge Stable and the WebView2 Runtime. The current official pages surfaced on 2026-12-30 identify:

- Microsoft Edge Stable 159.0.4402.78 — Edge browser update dated Dec. 21, 2026.
- Microsoft WebView2 Runtime 159.0.4402.55 — Runtime release dated Dec. 15, 2026.

These are distinct products, even though WebView2 shares code and binaries with Edge. A version observed in an Edge browser install must not be recorded as the Evergreen WebView2 Runtime version without checking the WebView2 Runtime registration and the exact embedded msedgewebview2.exe path.

Official references:
- WebView2 Runtime release notes: https://learn.microsoft.com/en-us/microsoft-edge/webview2/release-notes/runtime
- Runtime 159 release notes: https://learn.microsoft.com/en-us/microsoft-edge/webview2/release-notes/runtime/159
- Edge Stable release notes: https://learn.microsoft.com/en-us/deployedge/microsoft-edge-relnote-stable-channel

## CI installation audit

The isolated Stable diagnostic workflow `.github/workflows/m0012-webview2-evergreen-legacy-cancel-fsa.yml` installs the official Evergreen x64 Runtime bootstrapper, reads the WebView2 Runtime registration key, locates `msedgewebview2.exe`, and requires its file version to match the registered Runtime version. It also verifies Microsoft Authenticode signatures and PE machine x64 before setting `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER`.

This is the correct identity strategy for the new Stable diagnostic. Its run #52841866580 is still queued at the time of this record; no runtime version or picker outcome is inferred from the queued run.

The Dev 161 diagnostic is explicitly a preview-runtime test installed through the Microsoft Edge Dev ARM64 MSI. Its report distinguishes Edge browser and WebView2 executable versions and verifies signatures and ARM64 PE architecture. It remains preview-only evidence.

## Required reconciliation

The existing runtime matrix records Stable 159.0.4402.78. That value must be treated as provisional until the exact artifact from the earlier CI runs is re-opened and its runtime identity file is checked. If the artifact proves the embedded runtime was actually 159.0.4402.55, correct the matrix and any references that conflate Edge Stable .78 with WebView2 Runtime .55. If it proves another registered Runtime version, record that exact value and the source artifact.

Do not infer WebView2 Runtime support from standalone Edge protocol schema. Only the schema served by the exact embedded WebView2 browser process and the app-owned cancellation test count for FR-014-BROWSER.

## Decision

R6 remains OPEN / BLOCKED. No PASS promotion, production fallback to Edge Preview, merge, or change to `main` is authorized by this audit.

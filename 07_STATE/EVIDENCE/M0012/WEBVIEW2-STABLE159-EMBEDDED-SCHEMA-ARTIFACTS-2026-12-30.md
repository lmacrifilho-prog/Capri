# Evergreen Stable 159 embedded WebView2 artifact inspection — 2026-12-30

## Artifacts inspected

| Host | Workflow run | Artifact | Runtime identity |
|---|---:|---:|---|
| Windows 11 ARM64 host, x64 app/runtime | [#52576479329](https://github.com/lmacrifilho-prog/Capri/actions/runs/52576479329) | 18168109480 | Microsoft WebView2 Evergreen Runtime 159.0.4402.78, x64 |
| Windows Server 2022 native x64 | [#52577051498](https://github.com/lmacrifilho-prog/Capri/actions/runs/52577051498) | 18170355539 | Microsoft WebView2 Evergreen Runtime 159.0.4402.78, x64 |

Both artifacts were downloaded and inspected. Runtime identity records show the WebView2 Runtime registration version, exact `msedgewebview2.exe` path, Microsoft Authenticode signer, x64 architecture and installer SHA-256. The embedded-process schema file reports the same RuntimeVersion.

## Embedded CDP capability result

Both artifacts report:
- `Page.setInterceptFileChooserDialog` present.
- Parameters: `enabled,cancel`.
- `mode` parameter absent.
- `cancel` parameter present as boolean.
- An external observer could submit `mode=cancel`, but that does not establish support for app-owned cancellation.
- The observed `Page.fileChooserOpened` event contained `frameId`, `mode=selectSingle`, and `backendNodeId`; it omitted `type` and `requestId`.
- `BrowserProcessEventShape=false`.
- The application policy result remained `enabled=false`.

The Windows 11 ARM64 host and native Windows Server x64 result agree. This rules out ARM64 emulation as the explanation for the legacy event shape in these two tested environments.

## Interpretation

Stable Evergreen 159.0.4402.78 is directly verified as the embedded WebView2 Runtime in both artifacts. The release-notes page's currently listed Runtime 159.0.4402.55 is a documentation discrepancy, not evidence that the test used Edge browser instead of WebView2 Runtime.

The result remains fail-closed: the app did not authorize initial destination navigation. This is not a successful picker-cancellation test and does not satisfy M0012-R6.

## Next validation

The isolated Evergreen legacy `cancel=true` workflow #52841866580 must prove app-owned HTML picker cancellation and AbortError from all three File System Access APIs. The strict Dev 161 workflow #52842808678 is preview-only evidence and cannot satisfy production runtime acceptance. Both were queued at the time of this report.

## Decision

R6 / FR-014-BROWSER remains OPEN / BLOCKED. No criterion promotion, merge, production fallback, or change to `main`.

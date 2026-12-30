# WebView2 runtime compatibility and FSA evidence — 2026-12-30

## Purpose

Record the runtime compatibility boundary for FR-014-BROWSER / M0012-R6. This evidence does not close R6 or authorize Preview/Canary as a production runtime.

## Tested runtime matrix

| Channel/runtime | Host/architecture | Embedded CDP schema | Result |
|---|---|---|---|
| Evergreen Stable 159.0.4402.78 | Windows 11 ARM64 host, Capri/WebView2 x64 | enabled,cancel; no mode | FAIL CLOSED; legacy event contains backendNodeId |
| Evergreen Stable 159.0.4402.78 | Windows Server 2022 x64 | enabled,cancel; no mode | Same result; rules out ARM64 emulation as the cause |
| Edge Beta / WebView2 Preview 160.0.4443.35 | Windows 11 ARM64 native | enabled,cancel; no mode | FAIL CLOSED before navigation; FSA probes not run |
| Edge Dev / WebView2 Preview 161.0.4465.0 | Windows 11 ARM64 native | enabled,cancel,mode; enum handle,cancel | Initial diagnostic passed HTML + three FSA Promise probes; application-owned FSA revalidation queued |
| Edge Canary / WebView2 Preview 162.0.4494.0 | Windows 11 ARM64 native | mode=cancel available | Initial diagnostic passed HTML + three FSA Promise probes; application-owned FSA revalidation queued |

### Primary CI evidence

- [Stable 159 on Windows 11 ARM64 host, x64 runtime — #52576479329](https://github.com/lmacrifilho-prog/Capri/actions/runs/52576479329)
- [Stable 159 on native Windows Server 2022 x64 — #52577051498](https://github.com/lmacrifilho-prog/Capri/actions/runs/52577051498)
- [Beta 160 ARM64 — #52577826820](https://github.com/lmacrifilho-prog/Capri/actions/runs/52577826820)
- [Dev 161 ARM64 — #52580081738](https://github.com/lmacrifilho-prog/Capri/actions/runs/52580081738)
- [Canary 162 ARM64 — #52570200086](https://github.com/lmacrifilho-prog/Capri/actions/runs/52570200086)

The Stable 159 results are based on the schema served by the exact embedded WebView2 browser process, not the standalone Edge protocol reference. Both Stable hosts exposed only enabled,cancel; the observed event was renderer-shaped (backendNodeId present, type absent). Beta 160 reproduced the absence of mode on native ARM64.

Dev 161's inspected artifact records RuntimeVersion=161.0.4465.0, ModeEnum=handle,cancel, modern fileChooserOpened events without backendNodeId/requestId, and AbortError from all three APIs. However, that first diagnostic also configured mode=cancel in the external FSA observer session. Therefore its FSA results are preliminary, not the final proof that Capri's own session alone cancels all three pickers. Canary 162 has the same observer-isolation caveat.

## Integrated PR status

- PR #32 remains Draft/open and unmerged; main remains 4940282a88f95b113654cf379df26d96cdd484f2.
- On HEAD 1bf1cec577e7cd49bc6d09655b7787e09d6813c3, Windows x64 MSVC validation and RustSec/SBOM passed. The Windows 11 Browser smoke failed closed on Stable 159 at enabled=false; no destination navigation was started.
- The adapter remains isolated, with a fresh protected profile and the DNS-pinned proxy. The destination navigation gate remains fail-closed.

## Revalidation in progress

Two isolated workflows were dispatched and are still queued; no result is claimed yet:

- [Stable Evergreen legacy cancel=true + FSA diagnostic — #52841866580](https://github.com/lmacrifilho-prog/Capri/actions/runs/52841866580). The app itself configures interception and triggers the HTML probe; the harness never sets or disables interception. Each FSA Promise must settle as AbortError; a pending native picker causes a bounded timeout and failure.
- [Dev 161 app-owned mode=cancel + FSA diagnostic — #52842141250](https://github.com/lmacrifilho-prog/Capri/actions/runs/52842141250). The app owns the modern cancellation mode; the FSA observer is read-only and does not set Page.setInterceptFileChooserDialog.

## Decision

R6 / FR-014-BROWSER remains OPEN / BLOCKED until the Stable or other production-approved runtime passes an app-owned cancellation test for the HTML input and all three File System Access APIs. Preview/Dev/Canary is test evidence only and is not a production fallback. CR-0001 remains DRAFT / AWAITING HUMAN DECISION.

## DNS answer bound

PR #32 includes commit 1bf1cec577e7cd49bc6d09655b7787e09d6813c3, which caps unique MCP DNS answers at 32 before building the pinned client. The isolated Windows x64 validation [#52578593773](https://github.com/lmacrifilho-prog/Capri/actions/runs/52578593773) passed Rustfmt, Clippy, workspace tests and Release build; the integrated x64 job passed as well. This bounds answer collection but does not cancel the synchronous Windows system resolver. R2/R8 remain MITIGATED WITH RESIDUAL.

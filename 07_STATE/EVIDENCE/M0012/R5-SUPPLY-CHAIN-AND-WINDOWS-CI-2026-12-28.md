# M0012 — R5 supply-chain remediation and Windows CI evidence

Date: 2026-12-28 (BRT)
Branch: fix/M0012-gpui-skrifa-migration
PR: https://github.com/lmacrifilho-prog/Capri/pull/30

## Supply-chain result — CI #1705

Run: https://github.com/lmacrifilho-prog/Capri/actions/runs/52302619837
Validated HEAD: 9e3049cfa58938e4af331b8164215fb83579a727

- RustSec audit and CycloneDX SBOM job: SUCCESS.
- Active Windows x64 production dependency-path inspection: SUCCESS.
- Four CycloneDX 1.6 SBOMs generated and validated.
- cargo audit --file Cargo.lock --deny warnings: SUCCESS.
- SBOM artifact: https://github.com/lmacrifilho-prog/Capri/actions/runs/52302619837/artifacts/18052693893
- Cargo.lock contains 679 packages; paste and ttf-parser are absent; pastey is present.
- The vendored rav1e 0.8.1 retains the crates.io package version and records source archive SHA-256, upstream reference commit, exact patch scope, and validation in vendor/rav1e/CAPRI-PATCH.md.

The feature-graph diagnostic run #12 succeeded. It demonstrates that the ordinary Capri desktop feature graph does not activate the optional AVIF encoder. A separate opt-in feature compiles that dependency chain, so the maintenance backport is not hidden behind a permanently disabled or untested feature.

## Windows result — CI #1705

The Windows x64 and Windows 11 ARM64-host/x64-target jobs compiled the workspace, ran tests, and built the Release executable. Both stopped at the final native-window smoke preparation step, before the screenshot/lifecycle test, because the branch still used an older WebView2 loader script that fetched only the flat-container SHA-512 blob. NuGet returned BlobNotFound for the pinned SDK package version.

This was not a Rust compile or unit-test failure. The Windows jobs did not earn PASS because the GUI smoke and artifact were not produced.

## Corrective change

The branch now uses the validated loader preparation implementation from PR #23. It downloads the exact pinned WebView2 package; prefers the flat-container SHA-512 but falls back to official nuget.org package metadata when that companion blob is absent; validates package identity and version, SHA-512 algorithm, 64-byte digest, positive package size and downloaded-size match; compares the local package SHA-512; and checks the extracted DLL PE architecture and Microsoft Authenticode signature before and after copying.

No signature, hash, architecture, TLS, or supply-chain verification was weakened.

## Current validation — CI #1706

Run: https://github.com/lmacrifilho-prog/Capri/actions/runs/52312458696
HEAD: 3e1b0c7c096fb318b86be9d4bfb9109b79f783fc

The run is in progress on Windows x64 MSVC / Rust 1.100.1; Windows 11 Enterprise ARM64 host / x64 target with GUI smoke; and RustSec audit plus CycloneDX SBOM.

Do not mark R5 or the Windows GUI acceptance criteria PASS until all jobs complete successfully and the GUI artifacts are inspected.

## Governance

PR #30 remains Draft. No PR was merged and main was not changed. The separate Browser DNS-pinning work remains in PR #31; a combined integration candidate still needs to validate the complete stacked Browser chain with this corrected lockfile and supply-chain state.


## Revalidação integrada — CI #1741 / run 52352022681 (2026-12-28)

Branch `integration/M0012-browser-supply-chain`, HEAD `796b0715772c07461497fe0cd7f623f937e1fb29`, PR #32 Draft/open.
- Windows x64 e RustSec/SBOM SUCCESS; GUI FAILURE somente no gate Browser file chooser.
- `cargo audit --file Cargo.lock --deny warnings`: SUCCESS; `paste` e `ttf-parser` ausentes do lock/grafo.
- Quatro SBOMs CycloneDX 1.6: Desktop 456, Domain 58, Application 59, Infrastructure 154 componentes; artifact #18074432356.
- 25 ocorrências de expressões não-SPDX (22 Desktop, 3 Infrastructure) em quatro formas textuais. Quatro crates Capri internos seguem sem declaração de licença: domain, application, infrastructure e desktop.
- São pendências de metadados/licenciamento, não advisories RustSec. Revisar fonte/copyright por crate; não normalizar automaticamente nem atribuir licença. Licença Capri requer decisão expressa do titular.
- **Estado R5:** RustSec PASS; SBOMs emitidas; LICENSE REVIEW OPEN.

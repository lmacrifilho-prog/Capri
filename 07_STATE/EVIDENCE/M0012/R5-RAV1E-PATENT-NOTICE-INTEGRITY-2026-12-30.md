# R5 — rav1e vendoring and AOM patent notice integrity review

Date: 2026-12-30  
Scope: static comparison of the `vendor/rav1e` snapshot in PR #32 against the upstream `rav1e 0.8.1` release tag and the referenced upstream `pastey` maintenance PR. No source or dependency files were changed in this review.

## Repositories and immutable references

- Capri PR #32: https://github.com/lmacrifilho-prog/Capri/pull/32
- Vendored snapshot reviewed: branch `integration/M0012-browser-supply-chain`, `vendor/rav1e/`.
- Upstream release tag: `xiph/rav1e@v0.8.1`, commit `1fe82de02510767539e89b2ee6fa846920ae2686`.
- Referenced upstream change: `xiph/rav1e` PR #3442, “Migrate from paste to pastey”, closed without merge; head repository `pepa65/rav1e`, commit `33e4e15dff434475cee5b5f7b1fee5eada6ebd9c`.
- Capri vendor provenance note: `vendor/rav1e/CAPRI-PATCH.md`, blob `2bd66249de56ea347c604bf921011dbc1c062770`.

## Findings

### 1. Rust source backport is narrow and reproducible

Ten changed Rust source files were compared in full against the `v0.8.1` release tag. For every file, replacing only `pastey::item!` with `paste::item!` in the Capri vendor copy produced byte-for-byte identical source text to the release-tag file.

The exact 32 macro substitutions were found as follows:

| Source file | Substitutions |
|---|---:|
| `src/asm/aarch64/dist/mod.rs` | 1 |
| `src/asm/aarch64/transform/inverse.rs` | 4 |
| `src/asm/shared/transform/inverse.rs` | 1 |
| `src/asm/x86/cdef.rs` | 4 |
| `src/asm/x86/dist/mod.rs` | 3 |
| `src/asm/x86/mc.rs` | 6 |
| `src/asm/x86/transform/inverse.rs` | 4 |
| `src/cpu_features/aarch64.rs` | 2 |
| `src/cpu_features/x86.rs` | 2 |
| `src/test_encode_decode/mod.rs` | 5 |
| **Total** | **32** |

All ten resulting files also matched the corresponding files at the referenced `pepa65/rav1e@33e4e15dff434475cee5b5f7b1fee5eada6ebd9c` commit, including blob SHAs. The upstream PR #3442 changed 12 files overall (two Cargo files and these ten Rust source files). Its head is an unmerged fork change, so it is a reference implementation/backport source, not an upstream merged release.

The following additional vendored files were compared byte-for-byte with the release tag and match:
- `LICENSE`
- `README.md`
- `build.rs`

This supports the narrow source-code claim for the macro backport. It does not independently re-compute the crates.io archive SHA-256 recorded in `CAPRI-PATCH.md`.

### 2. The AOM patent notice is not byte-identical and contains damaged characters

The vendored `vendor/rav1e/PATENTS` was fetched as base64 bytes and compared to `xiph/rav1e/PATENTS` at `v0.8.1`.

| Measure | Capri vendor copy | Upstream v0.8.1 |
|---|---:|---:|
| Byte length | 5,729 | 5,730 |
| Unicode replacement characters U+FFFD | 14 | 0 |
| Lines with replacement characters | 7 | 0 |

The 14 U+FFFD characters occur on these lines of the vendored copy: **60, 63, 73, 82, 84, 101 and 105**. Each pair replaces the original opening/closing typographic quotation marks in definitions for Affiliate, Control, Final Deliverable, License, Licensee, Reference Implementation and Specification. The vendored file also differs by one trailing newline.

The current `vendor/rav1e/CAPRI-PATCH.md` says patent text was not intentionally changed. The byte comparison demonstrates that the checked-in notice nevertheless differs from upstream and is damaged. It must not be described as preserved or byte-identical until restored from the authoritative original.

### 3. This is a distribution-notice obligation, not merely an SPDX label

The vendored package declares `BSD-2-Clause` in its Cargo manifest and includes the AOM Patent License 1.0 text separately in `PATENTS`. CycloneDX normalization of Cargo license metadata does not by itself prove preservation or delivery of this separate patent notice.

AOM Patent License 1.0 section 1.2.1 states that the license must be reproduced with an Implementation: with source code, in the root source directory; for other forms (including binaries), in accompanying documentation, legal notices or written materials. Whether Capri's product distribution includes an AV1 Implementation must be evaluated against the actual feature and packaging configuration. The `ci-avif-encoder-smoke` feature activates the optional `image/avif` dependency chain for CI compilation; `image` remains optional in the infrastructure manifest. This static review does not claim that the ordinary default product binary currently ships an AV1 encoder.

## Required corrective action before closing R5

1. Restore `vendor/rav1e/PATENTS` byte-for-byte from the authoritative upstream `rav1e 0.8.1` release source or archive. Do not retype the notice or substitute guessed punctuation.
2. Re-fetch the corrected file through GitHub and compare its raw bytes to the upstream `v0.8.1` reference. Record the resulting SHA-256 and exact blob SHA in evidence.
3. Update `vendor/rav1e/CAPRI-PATCH.md` only after verifying the corrected provenance; it must explicitly state that the patent notice is preserved, not merely that it was not intentionally edited.
4. Confirm whether the release profile enables the AVIF/AV1 encoder. If it does, ensure the AOM patent notice accompanies binary artifacts in the legal notices/docs package, not just in the source tree.
5. Re-run the integrated supply-chain CI on the exact corrected commit: cargo audit with `--deny warnings`, four CycloneDX SBOMs, dependency graph/feature checks, AVIF smoke, Windows x64/ARM64 relevant builds. Inspect artifacts and record provenance.
6. Keep the four Capri-owned crate license decisions separate. This finding does not resolve those missing first-party license declarations.

## Decision

- `rav1e`'s 32-call-site source backport: **STATIC SOURCE COMPARISON PASS**.
- `LICENSE`, `README.md`, `build.rs`: **BYTE-IDENTICAL TO UPSTREAM TAG**.
- `PATENTS`: **FAIL — 14 U+FFFD CHARACTERS IN SEVEN LINES; RESTORE REQUIRED**.
- R5: **OPEN**. Do not declare full supply-chain/license closure on this evidence.
- No PR comment, source fix, manifest change, SBOM exception, legal conclusion, merge, or release was made in this review.

## Primary references

- Upstream release tag: https://github.com/xiph/rav1e/tree/v0.8.1
- Upstream patent notice: https://github.com/xiph/rav1e/blob/v0.8.1/PATENTS
- Referenced upstream change PR #3442: https://github.com/xiph/rav1e/pull/3442
- Referenced fork commit: https://github.com/pepa65/rav1e/commit/33e4e15dff434475cee5b5f7b1fee5eada6ebd9c
- AOM patent license text: https://aomedia.org/license/patent/
- Capri vendor patch note: https://github.com/lmacrifilho-prog/Capri/blob/integration/M0012-browser-supply-chain/vendor/rav1e/CAPRI-PATCH.md

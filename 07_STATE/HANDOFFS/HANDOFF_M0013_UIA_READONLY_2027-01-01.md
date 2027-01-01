# HANDOFF — M0013 — UIA read-only implementation started

Date: 2027-01-01 (America/Sao_Paulo)
Mission: M0013 — Computer Use — inspection only
Repository: https://github.com/lmacrifilho-prog/Capri
Branch: mission/M0013-uia-read-only-inspection
Base: PR #39 HEAD 858113c5adae7a53dbfdca0fe46e4270b92bd8e8

## Previous gate closed

- PR #39 / CI #1965 run 53213119464: completed success, 2/2 Windows jobs.
- x64: 307 workspace tests passed, 0 failed; fmt, Clippy -D warnings, architecture checks, forbid unsafe, Release build, Ollama real smoke 1/1, native window lifecycle passed.
- Windows 11: GUI build/test and artifact upload passed; artifact 18432106762.
- PR #39 remains Draft and unmerged.

## Work on new branch

- Added uiautomation = 0.25.1 under Windows deps with default-features = false.
- Added Application DesktopAdapterFailure::LimitExceeded.
- Started UIA inside the existing capri-observe-mta COM MTA worker using UIAutomation::new_direct.
- Implemented first read-only inspection pass: control-view TreeWalker, bounded element/depth traversal, password check before accessible name, bounded sanitized strings, opaque element IDs, bounds, offscreen property and HWND/PID/TID/process-start revalidation.
- No mutating UIA methods are called. No input, focus, click, patterns or scripts.
- capture_window remains Unsupported; OCR not started.

## Pending validation

- Cargo.lock has not been regenerated; it must be generated only by Cargo.
- Temporary workflow step added in .github/workflows/windows-ci.yml on this branch to run cargo check --workspace --all-targets on Windows x64, then emit a base64 copy of the Cargo-generated lockfile in the job log. After the exact generated lockfile is committed, remove the temporary workflow step and run normal locked CI.
- CI push #1984 / run 53217528273 is pending and has no jobs assigned as of this handoff.
- No code or local Cargo tests have completed validation yet; do not promote any AC.
- Main remains 4940282a88f95b113654cf379df26d96cdd484f2, unchanged. PRs #38/#39/#40 remain Draft; no merge.

## Next action

Poll run #1984. Extract the payload between CAPRI_LOCK_PAYLOAD_BEGIN and CAPRI_LOCK_PAYLOAD_END only after successful cargo check; update Cargo.lock with its exact decoded content, never manually edit it. Remove the bootstrap workflow step, then confirm the normal CI runs x64 and Windows 11. Fix only observed compiler/test failures and keep M0013 0/6 PASS, 6/6 NOT_VERIFIED until specific UIA criteria are evidenced.
# M0012 — GitHub Actions incident reconciliation
Date: 2026-12-30
Status: EXTERNAL_CI_DISPATCH_DELAY — existing Capri runs remain unstarted

## Important distinction between two incidents

The earlier GitHub incident **Delays in Actions runner group updates** is a separate event from the later **Run start delays for self-hosted and larger runners**.

- The runner-group update incident received an "Incident Resolved" announcement and a backfill-complete update. The GitHub community discussion records the incident as resolved.
- A second incident, **Run start delays for self-hosted and larger runners**, began at 20:05 UTC. GitHub's public updates:
  - 20:10 UTC — run-start delays reported for self-hosted and larger Actions runners; mitigation applied.
  - 20:53 UTC — GitHub confirmed similar impact to standard runners and attributed delayed runner assignment to a backlog of runner-update events awaiting processing. The earlier mitigation had increased event volume; the source was disabled at 19:36 UTC, and consumers were still catching up.
  - 21:27 UTC — GitHub said the cause was identified and a mitigation was being rolled out.
- The main status summary later showed the Actions component as Operational while the separate run-start-delay incident remained listed as Investigating in the incident feed. Do not interpret the component summary alone as proof that every older queued job was dispatched.

Official/current status sources consulted:
- GitHub Status: https://www.githubstatus.com/
- Second incident page: https://www.githubstatus.com/incidents/7tc25rmr251l
- First incident community thread (incident resolved): https://github.com/orgs/community/discussions/216795
- Independent report of the second incident timeline: https://github.com/actions/runner/issues/4970

## Capri run inspection

At this inspection, these existing runs still had no started job, no runner name and no artifacts:
- Canary 162 x64 FSA probes: run 52853567798, head `3140513d7a496a99b37571cdd46c1fcb945d4873`, status queued.
- Canary 162 native Windows 11 ARM64 FSA probes: run 52853293665, head `57925b8a0e530cc38ce189f7acdd8d6a89201588`, status queued.
- Evergreen Stable 159 FSA diagnostic: run 52852566002, head `573990e896dce62bf0f8473ad93f1fc943aa450e`, status queued.
- Dev 161 strict app-owned FSA diagnostic: run 52847356061, head `4e9ffa19682f99a69fab78657cd879e1abd4e1ea`, status queued.
- Integrated PR #32 validation: run 52844690388, head `be55c661c60d0ded69924678f06a30c4f02e7be7`, status pending; RustSec/SBOM, Windows 11 GUI and Windows x64 jobs remained queued.
- Integrated feature-graph diagnostic: run 52844690363, head `be55c661c60d0ded69924678f06a30c4f02e7be7`, status queued.

Community reports in actions/runner issue #4970 describe similar queued jobs with no runner assignment on standard GitHub-hosted runners as well as self-hosted runners. This is corroborating community evidence, not an official incident resolution notice.

## Operational handling

- Do not cancel and recreate queued runs only to obtain a new runner assignment.
- Do not push no-op commits or repeated changes that supersede queued runs.
- Continue polling the original run IDs. If GitHub dispatch recovers, inspect the original jobs and artifacts.
- A queued/pending job is NOT_RUN, never PASS or FAIL.
- Once started, diagnose any actual failure from its job logs and artifact contents.
- Keep code assertions and security gates unchanged.

## M0012 governance

This incident affects validation availability only. It does not change acceptance criteria:
- Seven PASS criteria remain restricted to the MCP slice.
- FR-014 Browser / R6 remains OPEN/BLOCKED pending production-approved runtime proof.
- R5 remains OPEN for explicit rights-holder licensing decisions on four Capri crates.
- R2/R8 retain the non-cancelable OS resolver residual pending a validated native Windows design.
- CR-0001 remains DRAFT / awaiting human decision; B-008 remains GATED.
- PR #32 remains Draft/open/unmerged; main remains unchanged.

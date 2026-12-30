# M0012 — External CI execution blocker: GitHub Actions runner assignment delays
Date: 2026-12-30 (UTC)
Status: EXTERNAL_SERVICE_DEGRADATION — no Capri test result inferred

## Official service incident

GitHub's official status page reported an active incident titled **Run start delays for Actions runners**.

Relevant official timeline:
- 20:05 UTC — GitHub investigating degraded Actions performance.
- 20:10 UTC — GitHub investigating delayed run starts for self-hosted and larger runners, with mitigation applied.
- 20:53 UTC — GitHub confirmed delayed runner assignment was caused by a backlog of runner-update events. A previous mitigation had increased event volume; consumers could not keep up until the source of the increased event production was disabled at 19:36 UTC. Event consumers were still catching up.
- 21:27 UTC — GitHub identified the cause and was rolling out mitigation.
- 22:21 UTC — GitHub reported that some Actions jobs could still experience delays before runners were assigned; a mitigation tested at small scale was being rolled out more broadly.

At the 22:21 UTC update, the Actions component was marked Degraded Performance.

Official source:
- https://www.githubstatus.com/
- Incident page linked by the status page: https://www.githubstatus.com/incidents/2cybvqg9d47c

## Capri runs affected at inspection time

The following jobs were still queued with no job start, logs or artifacts:
- Canary 162 x64 FSA probes — run 52853567798, created 22:31 UTC.
- Canary 162 native Windows 11 ARM64 FSA probes — run 52853293665, created 22:29 UTC.
- Evergreen Stable 159 FSA diagnostic — run 52852566002, created 22:24 UTC.
- Dev 161 strict app-owned FSA diagnostic — run 52847356061, created 21:51 UTC.
- Integrated PR #32 Windows toolchain / GUI / RustSec-SBOM — run 52844690388, created 21:35 UTC; its three jobs remained queued.
- Integrated PR #32 feature graph diagnostic — run 52844690363, created 21:35 UTC, queued.

The first 100 most recent repository workflow runs contained 11 queued runs and one pending run at inspection time. The affected work includes multiple independent workflows and runner labels, consistent with the provider-wide incident. This is not proof of a Capri code defect.

## Operational handling

- Do not cancel and recreate queued runs merely to seek a new runner assignment.
- Do not push no-op commits or repeated edits that would supersede the currently queued runs.
- Keep their exact run IDs and inspect the existing runs when GitHub reports recovery.
- Treat queued/pending as NOT_RUN, not PASS or FAIL.
- A failure after a runner starts must still be diagnosed normally from logs and artifacts.
- Do not change test assertions, skip browser gates, or weaken policy to work around an external CI delay.

## M0012 state and scope

This is an external CI availability issue only. It does not change the M0012 acceptance criteria or security gates:
- 7/7 AC PASS remains limited to the MCP slice.
- FR-014 Browser / R6 remains OPEN/BLOCKED pending production-approved runtime evidence.
- R5 remains OPEN for rights-holder licensing decisions on four Capri packages.
- R2/R8 retain the documented non-cancelable OS DNS resolver residual.
- CR-0001 remains DRAFT / awaiting human decision; B-008 remains GATED.
- PR #32 remains Draft/open/unmerged; main remains unchanged.

Resume by polling the existing run IDs after GitHub confirms the runner-assignment backlog has recovered. No new workflow dispatch is required for this recovery check.

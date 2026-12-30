# Windows DNS: deep audit of rama-dns 0.5.0

Date: 2026-12-30  
Scope: static source review of upstream `rama-dns` Windows resolver; no Capri dependency or production-code change.  
Upstream repository: https://github.com/plabayo/rama  
Reviewed source commit: `0e74a94ad9d8302b635a5f26a41678f46144b57`  
Reviewed Windows resolver blob: `05acfbd97666041ffb7baa4eda3cbf5fe7b9fd80`  
Reviewed bounded adapter blob: `421ee884e0a46d301c9324efd8a0722a8e6b8bd7`  
Reviewed manifest blob: `b4279ccddce077d223bc25ed930e563d04c03dd6`

## Decision

**Do not integrate `rama-dns 0.5.0` directly into Capri production code.** It is a technically serious Windows DNS implementation and its asynchronous FFI lifetime handling is substantially better than the archived `async-dns` candidate. However, the public resolver contract does not preserve Capri's required global concurrency lease until the native cancellation callback finishes, the parser has no in-process answer-count cap, and it does not force FQDN treatment. These are concrete integration gaps, not a general quality judgment.

A patched, isolated PoC may be reconsidered only after the requirements below are implemented and tested. This review does not authorize dependency adoption, changes to Cargo manifests/lockfiles, or a change in the Capri security baseline.

## Positive findings

1. The Windows resolver calls the native Windows DNS Client API `DnsQueryEx` with an asynchronous completion callback. `InFlightQuery` owns the request, result, cancellation handle, and UTF-16 query-name buffer at a stable heap address (`windows.rs:1333-1395`). Pending requests are retained through `InFlightBox` until callback completion (`1408-1450`).
2. The callback reclaims the raw `Arc<QueryState>`, parses the completed result, frees the DNS record list, and marks the query done (`1464-1500`; result handling at `801-910`). The implementation distinguishes synchronous completion from `DNS_REQUEST_PENDING` (`701-757`).
3. Dropping the query stream requests native cancellation and suppresses later results (`QueryCancelGuard::drop`, `1318-1331`). Its tests exercise cancellation races, delayed callbacks, and completion after cancellation (`3020-3075`, `3376-3511`).
4. The resolver uses the Windows DNS Client service rather than selecting an arbitrary public DNS server. Its default request has a null explicit DNS server list and interface index zero (`InFlightQuery::new`, `1366-1375`).
5. The crate exposes configurable `max_concurrency` and `burst_limit`; they are **unbounded by default** for Windows (`WindowsDnsResolver::default`, `179-186`; builder methods `232-280`). Its default timeout is five seconds.
6. The crate manifest's default feature set is empty; Hickory and Dial9 are optional. The package is a multi-crate Rama component, not a small single-purpose Windows wrapper.

## Blocking findings

### 1. Concurrency slot is not retained until the native callback after caller drop

- `limited_stream` acquires a `Slot`, stores it in the stream future, and releases it when that stream completes or is dropped (`350-374`).
- On stream drop, `QueryCancelGuard::drop` calls `request_cancel` and returns (`1322-1330`). `request_cancel` calls `DnsCancelQuery` (`759-785`).
- The Windows API contract explicitly states that `DnsCancelQuery` does **not** wait for query completion; the callback must still be tracked. The cancel handle remains valid through callback invocation and the cancel call (`DnsCancelQuery` documentation, Microsoft Learn).
- `InFlightBox` correctly retains the native request/result/cancel storage through callback completion, but the `Slot` is not part of `QueryState` or `InFlightBox`. When the public stream is dropped, the slot is released before the native callback necessarily runs.

**Impact:** configuring `max_concurrency(1)` does not prove that at most one native request remains pending during bursts of cancellation/abandonment. This fails Capri's requirement that the global DNS gate remain held until the native request reaches a terminal callback state. The current upstream tests establish important callback and lifetime properties, but do not establish this lease-retention invariant for a delayed real Windows callback after the caller has abandoned the stream.

### 2. Answer-count cap is downstream of parser allocation

- `parse_complete_record_set` appends every parsed record into a `Vec` (`877-890`).
- `walk_record_pointers` traverses the full native record linked list without an application record-count bound (`1201-1248`).
- The public `BoundedDnsResolver` documentation expressly says that it bounds stream consumption, **not** the wrapped resolver's internal allocation or work (`bounded/mod.rs:17-27`). It therefore cannot establish Capri's maximum-32-address memory/processing contract.
- The current parser properly rejects a malformed record set as a whole, but whole-set validation and a hard count cap are separate requirements.

**Impact:** an outer adapter can reject an RRset after the 33rd yielded address, but the native resolver may already have parsed and buffered the entire set. A production integration would need a parser-level limit that rejects the entire A/AAAA result when the 33rd relevant record appears, then frees the full native record list exactly once.

### 3. Query-name semantics are not restricted to FQDN

- `dns_name_from_domain` removes trailing root dots (`914-925`).
- `InFlightQuery::new` sets `QueryOptions` to `DNS_QUERY_STANDARD`, not `DNS_QUERY_TREAT_AS_FQDN` (`1366-1375`).
- The default resolver enables special local-computer-name handling (`179-186`); `local_hostname(false)` is configurable, but not the default.
- Unit tests intentionally submit single-label names to the Windows resolver (`other_names_are_sent_to_dns`, `3695-3709`; `unknown_single_label_name_is_empty_before_the_timeout`, `3889-3906`). The resolver also treats `intranet` and `intranet.` as the same name (`3190-3218`).

Microsoft's Windows DNS documentation states that single-label names may be expanded using the DNS suffix search list, primary DNS suffix, and connection-specific suffix; it documents `DNS_QUERY_TREAT_AS_FQDN` as preventing suffix attachment. Multi-label queries are treated as FQDNs and submitted with a terminating dot. Capri must still reject one-label input before the API call, including a one-label input with a trailing dot, and the native request should force FQDN treatment rather than depend on the caller's input form.

**Impact:** the upstream resolver is designed for general Windows name resolution, including local/search-domain semantics. That is broader than Capri's outbound public-host policy and must not be exposed without a strict adapter or a narrowly patched API.

## Required PoC corrections

A follow-up fork/patch could be evaluated only if all items below are met:

1. Move the global lookup lease into state owned by the native request and release it only after the synchronous result has been fully handled or after the asynchronous completion callback has finished. Dropping the public future must request cancellation but must not free the lease while the callback is pending.
2. Add a parser-level A/AAAA limit. The 33rd relevant address must invalidate the entire address set, with the native DNS record list freed once and no partial set emitted.
3. Force `DNS_QUERY_TREAT_AS_FQDN` and reject single-label, root-only, malformed, local, and non-canonical host names before entering the native API. Disable the optional own-host shortcut unless an explicit compatibility decision requires it.
4. Use one shared gate for MCP HTTP and Browser proxy resolution. Define whether A and AAAA consume one logical lookup lease or two native-query slots, then test concurrent exchanges, timeout, caller drop, callback delay, and shutdown.
5. Retain the existing SSRF contract: inspect the complete A+AAAA answer set; reject the whole set if any result is prohibited/private/reserved; cap the result count; pin every approved `SocketAddr` into the actual connection; never resolve again during connect.
6. Run Windows x64 and ARM64 tests against real `DnsQueryEx` on Windows 11, including callback delay/cancel races, HOSTS/cache behavior, NRPT, VPN/split DNS, multiple interfaces, DNS suffix policy, network changes, and both A and AAAA. Record exact runner, OS build, artifacts, and logs.
7. Resolve the dependency graph, features, RustSec audit, SBOM, license obligations, and MSRV against Capri's supported Rust toolchain before any adoption. Do not enable optional Hickory/Dial9 features unless separately reviewed.

## Relevant Microsoft API contract

- `DnsQueryEx` supports synchronous and asynchronous calls. For a pending request, Microsoft requires the request-owned result/cancel data to remain valid until the completion callback.
- `DnsCancelQuery` requests cancellation but does not wait for completion; the callback still has to be tracked.
- `DNS_QUERY_TREAT_AS_FQDN` (0x00001000) prevents suffix attachment. Windows documentation separately describes multi-label and single-label search behavior.

References:
- https://learn.microsoft.com/en-us/windows/win32/api/windns/nf-windns-dnsqueryex
- https://learn.microsoft.com/en-us/windows/win32/api/windns/nf-windns-dnscancelquery
- https://learn.microsoft.com/en-us/windows/desktop/DNS/dns-constants
- https://learn.microsoft.com/en-us/windows-server/networking/dns/queries-lookups
- https://github.com/microsoft/Windows-classic-samples/blob/main/Samples/DNSAsyncQuery/cpp/DnsQueryEx.cpp
- https://github.com/plabayo/rama/blob/0e74a94ad9d8302b635a5f26a41678f46144b57/rama-dns/src/client/windows.rs
- https://github.com/plabayo/rama/blob/0e74a94ad9d8302b635a5f26a41678f46144b57/rama-dns/src/client/resolver/bounded/mod.rs

## Capri status

- This was a **static upstream source audit**, not a Capri implementation or runtime test.
- No Cargo manifest, lockfile, production code, requirement, or risk acceptance was changed.
- `M0012-R2` and `M0012-R8` remain partially mitigated with residual risk. No cancellation or shutdown guarantee is promoted by this research alone.
- `M0012-R5` remains open pending full license/obligation review, including Capri-owned crate licensing decisions.
- `main` remains unchanged. PR #32 remains Draft/open. B-008 remains GATED.

# M0012 — Windows DNS API cancellation review
Date: 2026-12-30
Status: RESEARCH_ONLY — no implementation or risk closure

## Scope

Review candidate Windows APIs for replacing the synchronous `ToSocketAddrs` call used by the MCP transport's bounded DNS worker. The objective is to reduce or remove the non-cancelable resolver residual tracked by M0012-R2/R8 without bypassing Windows name-resolution policy or weakening IP validation and DNS pinning.

Current code remains unchanged:
- `resolve_endpoint_with_deadline` invokes `ToSocketAddrs` inside `spawn_blocking`.
- The waiter's deadline is 5 seconds.
- The global single-worker semaphore permit is owned by the blocking closure; a timeout does not release it while that worker remains alive.
- All returned addresses are validated and pinned into the subsequent HTTP client / Browser proxy path. No second hostname lookup is allowed for the actual connection.

Current result: bounded concurrency and timeout are validated; the operating-system resolver call is not forcibly canceled. R2/R8 remain PARTIALLY MITIGATED WITH RESIDUAL.

## Candidate A — GetAddrInfoExW / GetAddrInfoExCancel

Microsoft documents `GetAddrInfoExW` as a protocol-independent resolver that can select a namespace, including `NS_DNS`, and return a linked list of socket addresses. Its Windows 8+ Unicode interface supports asynchronous completion with an OVERLAPPED structure, completion routine/event and a cancellation handle.

Positive properties:
- `NS_DNS` can preserve the Windows DNS namespace rather than implementing an independent DNS client.
- Microsoft documents name resolution through DNS, a local HOSTS file and other namespace mechanisms.
- A specific namespace provider can be selected by GUID; leaving it unset aggregates providers in the selected namespace.
- The API has a completion path and `GetAddrInfoExCancel` operation, so Capri need not occupy a Rust blocking worker while waiting.

Hard limitation:
- Microsoft's `GetAddrInfoExCancel` documentation explicitly warns that many underlying operations, including legacy synchronous name-service providers, are not actually canceled. They continue running and consuming resources until those providers finish.
- Cancellation can signal the completion mechanism with `WSA_E_CANCELLED`, but it does not prove that all provider work stopped at the deadline.

Assessment: this is a better asynchronous integration boundary than `ToSocketAddrs`, and it preserves broader Windows resolver semantics, but it does not establish a hard cancellation guarantee. It cannot by itself close the current R2/R8 residual.

Official references:
- https://learn.microsoft.com/en-us/windows/win32/api/ws2tcpip/nf-ws2tcpip-getaddrinfoexw
- https://learn.microsoft.com/en-us/windows/win32/api/ws2tcpip/nf-ws2tcpip-getaddrinfoexcancel
- https://learn.microsoft.com/en-us/windows/desktop/api/ws2tcpip/nf-ws2tcpip-getaddrinfow

## Candidate B — DnsQueryEx / DnsCancelQuery

Microsoft documents `DnsQueryEx` as the asynchronous generic query interface to the DNS namespace. The request can identify record type and query options; `DNS_QUERY_REQUEST` also exposes an interface index and optional DNS server list. With a completion callback, an asynchronous request returns `DNS_REQUEST_PENDING`; completion is delivered through the callback. The caller may then request cancellation with the returned `DNS_QUERY_CANCEL` handle.

Important lifecycle requirements:
- The `DNS_QUERY_RESULT` and cancel structure must remain valid until the completion callback.
- The cancel handle remains valid until the callback and cancellation complete.
- `DnsCancelQuery` does not wait for query completion. The caller must track the pending request through its callback.
- `DnsQueryEx` can still complete synchronously in documented cases, including some local-machine queries, literal IPs or errors. The implementation must handle immediate success/error as well as `DNS_REQUEST_PENDING`; it must not assume the callback always runs.
- The DNS record list returned by the API must be freed with `DnsRecordListFree` after safely copying the A/AAAA data needed by Capri.

Useful flags to evaluate:
- `DNS_QUERY_NO_HOSTS_FILE` explicitly prevents consulting the HOSTS file. Do not set this flag unless a documented product decision intentionally excludes HOSTS behavior.
- `DNS_QUERY_TREAT_AS_FQDN` prevents suffixes from being appended. Evaluate it against the product's hostname canonicalization rules rather than toggling it casually.
- The default query options are `DNS_QUERY_STANDARD`; avoid hard-coded public DNS servers and do not introduce a separate resolver service as a workaround.

Open compatibility questions:
- Whether the exact DnsQueryEx configuration used by Capri preserves the required Windows NRPT, VPN, split-DNS, interface and search-suffix behavior on supported Windows configurations.
- Whether the Windows DNS client applies the expected HOSTS and policy behavior for the chosen query flags and A/AAAA request pattern.
- Whether CNAME chains, mixed answers, negative answers, truncation/retry and multiple interfaces are represented and handled as expected.
- Whether callbacks can be delivered inline/racing with cancellation for each supported Windows build, and how the wrapper keeps every callback-owned allocation alive until completion.
- The API allocates/returns a native DNS record list before Capri can enforce its post-completion answer cap. A cap of 32 copied addresses is necessary but does not prove a hard bound on allocations performed inside DNSAPI.

Assessment: `DnsQueryEx` is the stronger candidate for canceling a pending DNS-namespace query, but it is not automatically equivalent to `GetAddrInfoExW` or `ToSocketAddrs`. It is not yet approved for integration.

Official references:
- https://learn.microsoft.com/en-us/windows/win32/api/windns/nf-windns-dnsqueryex
- https://learn.microsoft.com/en-us/windows/win32/api/windns/nf-windns-dnscancelquery
- https://learn.microsoft.com/en-us/windows/win32/api/windns/ns-windns-dns_query_request
- https://learn.microsoft.com/en-us/windows/win32/DNS/dns-constants
- https://learn.microsoft.com/en-us/windows/desktop/api/windns/ns-windns-dns_query_cancel

## Security invariants for any prototype

A prototype must preserve all of the following:
1. Query only the OS-configured DNS namespace; do not add public resolver endpoints or DNS-over-HTTPS as an unapproved bypass.
2. Handle A and AAAA deterministically; canonicalize and deduplicate results.
3. Validate every returned address. If any answer is private, loopback, link-local, multicast, reserved, unspecified or otherwise non-public, reject the entire answer set (no mixed safe/unsafe subset).
4. Bound copied results to the existing maximum of 32 unique addresses and fail closed on overflow. Document that this does not cap allocations internal to DNSAPI.
5. Pin the validated `SocketAddr` set into the actual socket/proxy dial path; never resolve the hostname a second time.
6. Keep request/result/cancel/context memory alive until native completion. Never free callback-owned state merely because the Rust waiter timed out.
7. A single global permit must cover each live native request until its callback has completed and all API-owned results have been freed; timeout must not create unbounded outstanding queries.
8. Treat cancellation API success as a request to cancel, not proof of completion. Only the terminal callback closes the request lifecycle.
9. If callback/cancellation state becomes ambiguous, poison the permit and fail closed rather than reuse storage or release capacity prematurely.

## Required proof before replacing the current resolver

- A safe Rust boundary with no unreviewed `unsafe`, clear ownership of all native structures and callbacks, and an audited wrapper/library license.
- Deterministic unit tests for synchronous completion, pending completion, timeout, cancel-before-complete, complete-before-cancel, callback races, late callback, malformed records, duplicate records, answer overflow and permit retention.
- Windows CI on x64 and native Windows 11 ARM64, plus x64 target on ARM64 where supported.
- Runtime tests for HOSTS, suffix search, NRPT, VPN/split DNS, interface routing, A/AAAA, CNAME, negative response and unavailable DNS.
- Evidence that the request's cancellation reaches a terminal callback and that no detached resolver operation is left outside the concurrency bound.
- Full regression of DNS-pinned proxy, SSRF checks, redirects disabled, TLS/SNI, navigation policy and the existing end-to-end MCP/Browser smoke.

## Decision

No implementation change was made. The existing `ToSocketAddrs` worker-bound design remains in place and fail-closed. Neither candidate earns PASS, and neither candidate authorizes reducing R2/R8. The next step is a separately scoped prototype only after the ownership and safe-wrapper approach is established; it must remain separate from PR #32 until Windows runtime evidence exists.

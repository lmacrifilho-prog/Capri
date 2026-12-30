# Windows DNS cross-subsystem gate audit

Date: 2026-12-30  
Scope: static inspection of the integrated PR #32 source. This checks whether MCP Streamable HTTP and the Browser HTTPS proxy share one global DNS concurrency semaphore. No production source was changed and no runtime concurrency test was executed.

## Source identity

Repository: `lmacrifilho-prog/Capri`  
Branch inspected: `integration/M0012-browser-supply-chain`  
PR: #32 (Draft/open; not merged)

| File | Blob SHA | Relevant lines |
|---|---|---:|
| `crates/capri-infrastructure/src/mcp_streamable_http.rs` | `f79083957ca75c26ae369c38efb6df8556b872c3` | 38, 394–438, 494 |
| `crates/capri-infrastructure/src/browser_network_proxy.rs` | `74dbefe61e638140d8777bb75fe2ef4df11164f9` | 19, 377–428 |

## Findings

### 1. MCP owns its own semaphore

In `mcp_streamable_http.rs`:
- `MAX_CONCURRENT_DNS_RESOLUTIONS = 1` at line 38.
- `dns_resolution_gate()` declares a function-local `static GATE: OnceLock<Arc<Semaphore>>` at lines 394–398.
- `resolve_endpoint_with_deadline()` calls this module-local function at lines 400–408.
- `await_bounded_blocking_resolution()` keeps its acquired permit inside its `spawn_blocking` closure at lines 425–431 until `ToSocketAddrs` returns.

### 2. Browser proxy owns a second semaphore

In `browser_network_proxy.rs`:
- `MAX_CONCURRENT_DNS_RESOLUTIONS = 1` at line 19.
- `dns_resolution_gate()` declares a different function-local `static GATE: OnceLock<Arc<Semaphore>>` at lines 377–381.
- `resolve_target_with_deadline()` calls that Browser module-local function at lines 418–429.
- `run_bounded_dns_lookup()` keeps its acquired permit inside its own `spawn_blocking` closure, at lines 399 onward, until the OS resolver returns.

### 3. These are two different process-wide statics, not one shared gate

Rust statics are associated with their own defining item. The two `dns_resolution_gate` functions are separate functions in separate modules and each defines its own static `GATE`. They do not refer to a common exported static, shared resolver object, or injected `Arc<Semaphore>`.

Each subsystem therefore limits itself to one blocking operating-system resolver call, but the combined MCP + Browser process can have **two** such resolver calls active at the same time: one MCP and one Browser. Repeated timeouts can continue occupying both slots until each OS resolver call returns.

This is a cross-subsystem resource-bound gap. It does not remove the per-subsystem protection: each module still prevents unbounded accumulation of abandoned blocking resolver workers within that module.

### 4. Tests cover each gate separately, not the combined invariant

- MCP test `timed_out_dns_worker_keeps_global_slot_until_resolver_returns` around lines 849–900 checks that the MCP test gate is retained while its resolver worker is blocked.
- Browser test `dns_timeout_keeps_the_single_worker_permit_until_the_os_lookup_exits` around lines 736–800 checks the same property for the Browser test gate.
- No test in either file composes both production gate functions and attempts to saturate them simultaneously. The module-local private gate functions make the distinction particularly important.
- The test names and previous documentation referring to a “global” single slot overstate the guarantee. The tested property is one slot per module.

## Required correction

Before declaring the total DNS worker bound satisfied:

1. Move the semaphore to one shared infrastructure-level resolver gate, or inject the same `Arc<Semaphore>` into both adapters through their composition root. The shared object must be held by the blocking closure, not by the async waiter.
2. Ensure all system DNS calls used by MCP and Browser use this one gate, including timeout and cancellation paths.
3. Add a cross-subsystem regression test: block one MCP resolver worker; trigger a Browser resolution; assert that no Browser resolver worker starts while MCP owns the only permit; release MCP; then assert Browser proceeds. Repeat in reverse order and after caller timeout.
4. Verify that literal IPs, which do not call the OS resolver, do not consume DNS permits.
5. Preserve all existing constraints: deadline, bounded answer collection, reject whole result if any answer is prohibited, pin approved addresses into the actual socket, no second resolution, no DNS bypass.
6. Re-run Windows x64 and ARM64 builds/tests and inspect artifacts.

Do not “fix” this by raising a semaphore capacity or by letting the waiter own the permit. Do not make the resolver appear cancellable while the OS call is still running.

## Status impact

- MCP per-subsystem DNS worker cap: **STATIC PASS** (one worker per MCP module gate).
- Browser per-subsystem DNS worker cap: **STATIC PASS** (one worker per Browser module gate).
- Combined process-wide DNS worker cap of one: **FAIL — two independent gates exist**.
- Cross-subsystem mixed saturation test: **NOT VERIFIED**.
- R2/R8: remain partially mitigated with residual; the “one global slot” claim must be removed until a shared gate and mixed test exist.
- No production fix, Cargo change, PR edit, merge, or runtime test was performed in this audit.


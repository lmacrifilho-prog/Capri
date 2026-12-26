# M0012 — Browser network-boundary and DNS enforcement design — 2026-12-26

**Status:** `DESIGN_REQUIRED / NO_IMPLEMENTATION_APPROVED`  
**Scope:** threat analysis and design gates for FR-014 Browser.  
**Current branch inspected:** `mission/M0012-discovery-integration`, HEAD `e38b119ac9c9248cdc040594e0d8169dd34b9dac`.  
**Current runtime evidence:** PR #26 / CI #1650 passed the isolated WebView2 smoke on Windows 11 Enterprise ARM64 host / x64 target.  
**Do not interpret this document as a security acceptance or PASS.**

## 1. Executive finding

The Browser runtime smoke proves that a separate WebView2 window can open a known HTTPS page, complete top-level navigation, be captured and closed, and retain its profile with a verified protected DACL when WebView2 keeps files locked. It does **not** prove that all network requests made by page content are subjected to Capri's URL policy.

A second, more immediate coverage gap was found in the current event adapter:

- Capri calls `WebView::on_web_resource_requested("*", ...)` from `windows-webview 0.101.0`.
- The current upstream source for `windows-webview 0.101.0` contains a source-aware request-filter helper: it queries `ICoreWebView2_22` and, when available, calls `AddWebResourceRequestedFilterWithRequestSourceKinds` with resource context ALL and request source kinds ALL. However, it silently falls back to the deprecated `ICoreWebView2_2::AddWebResourceRequestedFilter` when QueryInterface for `ICoreWebView2_22` fails.
- Microsoft's current WebView2 reference marks the old `AddWebResourceRequestedFilter` as deprecated and says it only raises the event for the main frame and same-origin iframes; cross-origin iframes are not covered by that old filter.
- Microsoft's `ICoreWebView2_22` extension adds `AddWebResourceRequestedFilterWithRequestSourceKinds` specifically for service workers, shared workers and cross-origin iframe requests. The filter can be configured with `COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL`; it must be installed before the first navigation.

Therefore, the current Browser event filter is **conditionally source-aware but not fail-closed or runtime-proven**. When QueryInterface for `ICoreWebView2_22` succeeds, the wrapper registers source kinds ALL; if it fails, the wrapper silently falls back to the deprecated filter, and cross-origin iframe/worker paths can fall outside `BrowserNavigationPolicy::permits_web_resource_url`. CI #1650 did not include a cross-origin iframe/worker fixture and did not report which QueryInterface branch was used. Until the fallback is removed and coverage is tested, Browser network filtering cannot be treated as a proven enforcement boundary.

This is independent of DNS rebinding. Even a perfect DNS validator would not help a request that bypasses the callback entirely.

## 2. Evidence and API compatibility

### Current crate surface

The lockfile and upstream manifest identify `windows-webview 0.101.0`. It exposes two public event APIs:

```rust
on_web_resource_requested: FnMut(WebResourceRequest) -> Option<WebResourceResponse>
on_web_resource_requested_with_args: FnMut(WebResourceRequestedArgs)
```

The args API supports `WebResourceRequestedArgs::defer()` and later `set_response()`, with `Deferral::complete()` after dispatch back to the owning STA. The deferral primitive is already present; the previous design note incorrectly stated that the wrapper lacked it.

The upstream helper `protocol::add_requested_filter` first queries `ICoreWebView2_22`; when supported, it calls `AddWebResourceRequestedFilterWithRequestSourceKinds` using source kinds ALL and resource context ALL. If QueryInterface fails, it silently falls back to `ICoreWebView2_2::AddWebResourceRequestedFilter`, the deprecated filter. The current Capri adapter uses the synchronous convenience method, so it does not defer requests or provide a log/assertion proving which registration branch was selected.

The public `WebResourceRequest` currently exposes URI, method and headers. It does not expose native request source kind/resource context or request body; a host broker must either extend the wrapper or explicitly reject unsupported method/context combinations.

Sources inspected:
- `windows-webview 0.101.0` API reference: https://docs.rs/windows-webview/0.101.0/windows_webview/struct.WebView.html
- `WebResourceRequestedArgs` API reference: https://docs.rs/windows-webview/0.101.0/windows_webview/struct.WebResourceRequestedArgs.html
- Upstream request filter helper: https://github.com/microsoft/windows-rs/blob/master/crates/libs/webview/src/protocol.rs
- Upstream WebView request event APIs: https://github.com/microsoft/windows-rs/blob/master/crates/libs/webview/src/webview.rs
- Upstream manifest/version: https://github.com/microsoft/windows-rs/blob/master/crates/libs/webview/Cargo.toml

### Microsoft API contract

- Old `AddWebResourceRequestedFilter` is deprecated. Microsoft's Win32 API reference says it fires only for the main frame and same-origin iframes, and directs developers to the request-source-aware API for all iframes: https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2?view=webview2-1.0.4191.47
- `ICoreWebView2_22::AddWebResourceRequestedFilterWithRequestSourceKinds` adds filtering for service workers, shared workers and different-origin iframes; filters must be registered before main page navigation: https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2_22?view=webview2-1.0.4022.49
- Request source kinds include `DOCUMENT`, `SHARED_WORKER`, `SERVICE_WORKER`, and `ALL`: https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/winrt/microsoft_web_webview2_core/corewebview2webresourcerequestsourcekinds?view=webview2-winrt-1.0.3912.50
- The event supports deferral; the request remains blocked until the deferral is completed. A filter is required for the event to fire: https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/winrt/microsoft_web_webview2_core/corewebview2?view=webview2-winrt-1.0.4402.50
- WebView2 documents request interception as a low-level API with performance and HTTP semantics implications: https://learn.microsoft.com/en-us/microsoft-edge/webview2/how-to/webresourcerequested

### Implications

1. The immediate wrapper fix must remove the silent legacy fallback (or add a strict source-aware registration API), require `ICoreWebView2_22`, and register source kinds ALL + resource context ALL before initial navigation.
2. If QueryInterface for `ICoreWebView2_22` fails on the installed WebView2 Runtime, Browser startup must fail before navigation; it must not fall back to the deprecated filter.
3. The existing args/deferral API can support asynchronous decisions. A reviewed wrapper change is needed to make source-kind-aware registration strict (no legacy fallback), and to expose native source kind/context and request body (or to restrict supported methods and reject unsupported contexts under a deliberately limited browser profile).
4. Correct event coverage does not by itself pin DNS answers to the actual socket. A handler that resolves a hostname and then returns `None` still lets WebView2 perform its own later DNS/connect sequence. That is a time-of-check/time-of-use gap.

## 3. Security objective

For every outbound request caused by the isolated Browser, Capri must be able to prove all of the following:

- The request is observed before any external connection is made.
- The canonical URI, scheme, hostname, port, method, resource context and request source are evaluated under one versioned policy.
- All DNS CNAME traversal and all A/AAAA answers are resolved under a bounded timeout and maximum answer/chain count.
- Every candidate address is classified; if any answer is forbidden, mixed public/private answers are rejected rather than choosing only a public address.
- The transport connects to one exact approved `SocketAddr`; it does not perform a second hostname resolution.
- TLS SNI and certificate verification use the original canonical hostname, not the pinned numeric address. Certificate validation must remain enabled.
- Redirects create a new policy decision and a new resolution/pinning cycle. No redirect inherits the previous origin's approval.
- No WebView2 sub-process can bypass the controlled path via direct TCP, UDP, QUIC/HTTP/3, WebSocket, WebRTC/STUN, DNS-over-HTTPS, preconnect, service workers or alternate protocols.
- Any missing interface, unsupported source kind, broker timeout, malformed response, incomplete request context or enforcement failure rejects the request. There is no permissive fallback.

## 4. Candidate architectures

No architecture below is approved for production yet. The current evidence does not justify selecting one merely because it is technically possible.

### A. Host-mediated WebResourceRequested broker — candidate for prototype

Flow:
1. Before first navigation, register `AddWebResourceRequestedFilterWithRequestSourceKinds("*", ALL, ALL)` and retain the event registration.
2. On every request, take a WebView2 deferral immediately and capture all available request metadata. The current public wrapper only provides URI, method and headers; source kind, resource context, initiator/referrer and body access require wrapper extensions or a deliberately restricted method/context policy.
3. Perform policy evaluation and controlled DNS resolution outside the GPUI/UI thread.
4. Reject all forbidden/malformed/unhandled cases with a controlled response; do not let WebView2 perform a direct network request.
5. For approved requests, use a host HTTP transport that connects to the exact approved IP while performing TLS hostname/SNI and certificate validation against the original hostname.
6. Build a WebView2 response from the verified HTTP response and complete the deferral exactly once.
7. Keep memory, header count, body size, redirect count, decompression and total-time limits bounded.

Required engineering work:
- Extend or locally fork the current `windows-webview` wrapper so source-kind-aware filter registration is strict (no legacy fallback) and fail-closed. `GetDeferral`, event args and response creation already exist in `0.101.0`; extend metadata/request-body surfaces or reject methods that cannot be safely handled.
- Decide how the host transport preserves cookie handling, Set-Cookie, CORS, Origin/Referer, fetch metadata, compression, range requests, caching, credentials mode and redirects. The Browser must not silently invent browser semantics.
- Support methods and resource contexts deliberately. A first restrictive slice could allow only a documented subset (for example GET/HEAD and selected content types) and reject unsupported methods/features; it must not claim to be a general-purpose browser until coverage is complete.
- Define bounded response buffering or a COM-safe streaming `IStream` implementation. Unbounded in-memory buffering is not acceptable.
- Prove service-worker, shared-worker and cross-origin iframe coverage in the actual Evergreen Runtime.

Advantages: the transport doing DNS resolution is the same transport opening the pinned socket, avoiding a DNS TOCTOU gap. It does not depend on undocumented Chromium proxy flags.

Risks: WebResourceRequested is a low-level API; a host HTTP broker must preserve enough HTTP/browser behavior to avoid breaking websites or introducing new parser, cookie and CORS vulnerabilities. This is a substantial subsystem, not a one-line fix.

### B. Local CONNECT proxy plus operating-system egress enforcement — alternative requiring feasibility proof

Flow:
- WebView2 connects only to a per-session loopback proxy.
- The proxy validates DNS and pins the selected IP on the outbound socket while maintaining end-to-end TLS to the original hostname.
- Windows Filtering Platform or an equivalently strong OS boundary prevents WebView2 browser processes from making direct external TCP/UDP/DNS connections, so proxy bypass is not possible.

Open feasibility questions:
- A supported, per-environment production way to configure the WebView2 proxy has not yet been established.
- `CoreWebView2EnvironmentOptions.AdditionalBrowserArguments` accepts Chromium command-line arguments, but Microsoft explicitly warns WebView2 browser flags may be removed or altered and says production apps should not rely on them. Therefore `--proxy-server` cannot be the security boundary by itself.
- WinINET/system proxy mutation is not an acceptable default because it can affect other applications and creates restoration/race problems.
- WFP filtering must distinguish WebView2 browser subprocesses from the Capri broker, close all direct network paths, survive process restarts and be removed safely. No driver or privileged service should be introduced without a separate threat model and explicit approval.

This option must remain design-only until the supported proxy configuration mechanism and WFP process identity/coverage are demonstrated on Windows 10 22H2 and Windows 11.

### C. DNS validation followed by normal WebView2 navigation — rejected

Resolving a hostname, checking its A/AAAA answers and then returning control to WebView2 does not pin the later connection to those addresses. DNS can change between check and connect; WebView2 can independently resolve the name. This is a TOCTOU gap and does not stop rebinding. Do not implement this as the mitigation.

### D. Rely on the current wildcard filter — rejected

The current wrapper uses the older request filter. Microsoft says it does not correctly cover cross-origin iframes and must be replaced with source-kind-aware filtering. The current callback also lets WebView2 continue normal networking when it returns `None`. This cannot be called complete request interception or DNS protection.

## 5. Immediate remediation sequence

1. **Fail closed / document scope:** mark the current Browser network policy as incomplete. Until the event-filter gap is fixed, restrict the Browser feature to an explicit non-general-purpose test slice; do not claim arbitrary website browsing is safe. Any production disablement or UI scope change must be made in a reviewed implementation PR, not by silently changing documentation alone.
2. Add a lower-level wrapper API for source-kind-aware event filters using `ICoreWebView2_22`; no legacy fallback. Verify the deployed WebView2 Runtime version supports it (introduced in WebView2 1.0.2365.46) and reject startup otherwise.
3. Add tests with a deterministic local HTTP fixture:
   - main document and same-origin subresource;
   - cross-origin iframe and its script/image/font/fetch requests;
   - dedicated worker, shared worker and service worker;
   - redirects from allowed to loopback/private/reserved addresses;
   - A-only, AAAA-only, mixed A/AAAA, CNAME chain, CNAME loop and answer changes between lookups;
   - IPv4-mapped IPv6, link-local, loopback, RFC1918, CGNAT, multicast, unspecified, broadcast, documentation and reserved ranges;
   - IDN/punycode normalization, trailing dot, unusual ports, userinfo, encoded delimiters and IPv6 literals;
   - DNS rebinding between authorization and connection;
   - proxy bypass attempts, direct UDP/QUIC, WebRTC/STUN, DoH, preconnect and worker-originated requests.
4. Choose A or B only after proof-of-concept and performance/security review. Validate one enforcement path with packet capture or OS network telemetry proving there is no direct browser egress.
5. Add crash, timeout, cancellation, host shutdown, profile cleanup/retained-ACL and concurrent-session tests.
6. Update FR-014, AC traceability, risk register and closeout readiness only after repeatable evidence and independent review.

## 6. Gate posture

- `FR-014`: Must, not PASS.
- `M0012-R6`: OPEN — runtime smoke is partial; request-filter coverage and DNS enforcement remain blocking.
- `M0012-R2/R8`: OPEN — DNS resolver cancellation/timeout and Browser network lifecycle are not fully proved.
- `M0012-R5`: OPEN — RustSec advisories still fail the audit.
- `CR-0001`: DRAFT — awaiting human decision.
- Browser session is not approved for arbitrary untrusted-site browsing until the request boundary is demonstrably complete and DNS pinning is enforced.

## 7. References

- Microsoft, deprecated `AddWebResourceRequestedFilter` and iframe limitation: https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2?view=webview2-1.0.4191.47
- Microsoft, `ICoreWebView2_22::AddWebResourceRequestedFilterWithRequestSourceKinds`: https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2_22?view=webview2-1.0.4022.49
- Microsoft, request-source kinds `DOCUMENT`, `SHARED_WORKER`, `SERVICE_WORKER`, `ALL`: https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/winrt/microsoft_web_webview2_core/corewebview2webresourcerequestsourcekinds?view=webview2-winrt-1.0.3912.50
- Microsoft, `WebResourceRequested` deferral semantics: https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/winrt/microsoft_web_webview2_core/corewebview2?view=webview2-winrt-1.0.4402.50
- Microsoft, warning that browser flags are not for production: https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/webview-features-flags
- Docs.rs, `windows-webview 0.101.0` public request API: https://docs.rs/windows-webview/0.101.0/windows_webview/struct.WebView.html
- Microsoft/windows-rs upstream `windows-webview 0.101.0` source: https://github.com/microsoft/windows-rs/tree/master/crates/libs/webview


## Atualização de implementação do filtro source-aware — PR #27 — 2026-12-26

- PR #27 Draft/open, branch `fix/M0012-webview2-source-kind-fail-closed`, base `fix/M0012-webview2-package-hash`, HEAD atual `4a4c8c58f5bfec62480ce73bf3ea7efd91d6c764`.
- Vendor local do `windows-webview 0.101.0` no snapshot upstream `microsoft/windows-rs@cdb96e7fe28ed59414ae756b7f5bd627a6d6f189`; licenças MIT/Apache preservadas.
- A alteração em `protocol.rs` exige `ICoreWebView2_22` e usa `AddWebResourceRequestedFilterWithRequestSourceKinds` com source kinds ALL e resource context ALL; o erro QueryInterface agora propaga e não existe fallback para a API legada.
- CI #1657 / run `51966455977` demonstrou uma falha de configuração do vendoring: faltavam features `std` e `proc-macros` de `windows-core`, provocando macros `implement_decl_sta` ausentes e erros COM em cascata. Ajustado o manifest para ativar essas features e normalizado o lockfile. Também removido o diagnóstico temporário e restaurados os comandos `--locked`.
- CI #1658 / run `51967123207`, no HEAD atual, estava em execução nos jobs Windows x64, GUI ARM64/x64 e RustSec/SBOM na última consulta. Nenhum PASS do wrapper é reivindicado até compilar nos dois alvos e executar os testes.
- A mudança remove o fallback legado, mas não prova ainda que iframe cross-origin/service workers/shared workers chegam ao callback no Runtime efetivo. A CI #1650 anterior validou apenas a navegação top-level `example.com`.

## Atualização do teste de UI — PR #24 — 2026-12-26

- A inspeção dos testes GPUI mostrou que `debug_bounds` requer `debug_selector`; `.id(...)` sozinho não cria o seletor consultável pelo teste.
- O painel `mcp-isolated-browser-panel` e o botão `browser-open-session` agora têm seletores de depuração explícitos. O teste usa `runtime_with_reviewable_mcp_tools()`, o mesmo fixture da cobertura MCP que já passa, em vez do registro MCP vazio.
- PR #24 continua Draft/open. CI #1656 / run `51966208078`, HEAD `3dda0b5512dac9bc1f6389f721e6c21f437f44d7`, ainda estava executando os dois jobs Windows; RustSec/SBOM falhou pelos advisories já conhecidos.
- Não promover o teste de UI a PASS até que o teste `browser_launch_requires_explicit_click_and_delegates_typed_https_url` passe no x64 e no ARM64 host/x64 target.


## Evidência atualizada — PRs #24, #27 e #28 — 2026-12-26

- PR #24 / CI #1659: teste de abertura explícita por UI passou nos runners Windows x64 e Windows 11 ARM64 host/x64 target; 147 testes Application e 34 GPUI aprovados no runner GUI. O workflow só falha no audit RustSec.
- PR #27: vendor agora usa o commit VCS exato do pacote publicado windows-webview 0.101.0 (`ac9f713f12ba61f08ad93636c7b5d602988b8320`). A alteração exige ICoreWebView2_22 no registro de filtros e propaga falha sem usar API legada. CI #1663 já passou a GUI ARM64 no HEAD anterior; x64 foi cancelado por novo commit de estilo. CI #1665 revalida o HEAD limpo `63cd645091e7848cf8b0f21d3bab06b55b951f7a` nos dois ambientes.
- PR #28: fixture CI-only injeta iframe `https://example.org/` depois de carregar `https://example.com/`. O callback da policy cria marcador e responde HTML estático local; o PowerShell exige o marcador/URI exata. CI #1664 / run `51968734796` ainda estava em andamento na última consulta.
- A evidência do #1650 continua limitada à navegação top-level e lifecycle normal de janela em Windows 11 ARM64 host/x64 target. O fixture #28 é a primeira prova explícita de iframe cross-origin e ainda precisa passar.
- Mesmo com o filtro source-aware, DNS resolver/connection TOCTOU persiste enquanto a conexão final for resolvida independentemente pelo WebView2; DNS pinning e enforcement de todos os canais (workers, WebSocket, QUIC/UDP, DoH, preconnect) não estão implementados.


## Atualização de evidência — IPv6 literal e validação CI #1670 — 2026-12-26

A PR #29 / CI #1670 passou Windows x64 e Windows 11 ARM64 host/x64 target. Os logs de ambos os runners confirmam execução dos testes `browser_navigation_policy`; portanto os vetores adicionados para IPv4-compatible, Teredo/protocol assignment, 6to4, NAT64, site-local, discard-only e prefixos de documentação foram executados e passaram junto com os testes positivos IPv6 públicos. Essa prova restringe URLs com IP literal. Não modifica a conclusão arquitetural deste documento: domínio é aceito por sintaxe/classificação textual, DNS continua não resolvido/validado pelo policy e o WebView2 estabelece conexão independentemente. Nenhum pinning socket efetivo, proteção contra rebinding, ou enforcement para workers/WebSocket/QUIC/DoH/preconnect foi provado. Uma solução deve controlar a conexão real, idealmente por proxy local isolado com resolução e pinning por requisição, fail-closed, e cobrir redirecionamentos e todos os canais que possam sair da fronteira.

## Evidência Microsoft WebView2 — limites de proxy e interceptação — 2026-12-26

A leitura atual da documentação oficial Microsoft acrescenta duas restrições importantes à escolha da arquitetura:

1. **Proxy via Chromium flag não é uma fronteira de segurança aceitável.** A Microsoft diz explicitamente que browser flags não devem ser usados em aplicações de produção porque podem mudar ou desaparecer sem suporte de longo prazo. A flag `proxy-server` afeta somente requisições HTTP e HTTPS; `proxy-bypass-list` permite que hosts configurados usem conexões diretas. Logo, `--proxy-server` sozinho não prova bloqueio de egress de WebSocket/UDP/QUIC/outros caminhos e não pode ser o controle de segurança da Capri. Referência: https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/webview-features-flags (consultada em 2026-12-26).
2. **A API de interceptação permite deferral e resposta pelo host, mas exige relay real.** `CoreWebView2WebResourceRequestedEventArgs` oferece `GetDeferral()`, e a propriedade `Response` conclui a solicitação com resposta fornecida pelo host. A documentação também adverte que o objeto Request pode ainda não conter alguns headers acrescentados posteriormente pela network stack. Referência: https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/winrt/microsoft_web_webview2_core/corewebview2webresourcerequestedeventargs?view=webview2-winrt-1.0.4191.47 (última atualização 2026-08-28).
3. **O evento WebResourceRequested é mecanismo de interceptação HTTP de baixo nível, não comprovação automática de todos os protocolos.** A documentação descreve modificar/encaminhar a requisição ou fornecer resposta local, com complexidade de semântica HTTP e custo adicional. Referência: https://learn.microsoft.com/en-us/microsoft-edge/webview2/how-to/webresourcerequested.

### Consequência arquitetural atualizada

- Manter A (host-mediated broker/relay via source-kind-aware `WebResourceRequested`) como **primeiro protótipo controlável**, não como solução aprovada. Para cada requisição suportada, tomar deferral, negar por padrão e produzir resposta exclusivamente por transporte Capri com resolução + socket pinning na mesma operação. Nunca retornar `None` para pedido autorizado se isso devolver a conexão ao networking independente do WebView2.
- Antes de considerar A suficiente para um Browser geral, provar cobertura de source kinds (document, iframe cross-origin, dedicated/shared/service worker), redirects, streaming/body, cookies/CORS/auth e limites. Protocolos/canais fora do evento devem ser bloqueados por uma fronteira de egress separada ou desativados com prova mensurável.
- Rebaixar B (proxy Chromium local) a **mecanismo auxiliar de laboratório**, não fronteira de produção. Um proxy local só pode integrar uma solução final se houver enforcement OS-level que impeça o browser subprocess de sair diretamente; a flag `proxy-server` não satisfaz isso.
- A PR #27 implementa a exigência source-kind-aware `ICoreWebView2_22` sem fallback legado e passou CI #1665 nos dois alvos Windows, mas permanece Draft e não está incorporada à branch da PR #26. Portanto não promover a cobertura request-source-aware do runtime atual a PASS na M0012 até integração e smoke dedicado.

Esta análise é design/evidência, não uma decisão de produção. A decisão final requer protótipo, captura de tráfego/telemetria do SO, testes adversariais e review independente.
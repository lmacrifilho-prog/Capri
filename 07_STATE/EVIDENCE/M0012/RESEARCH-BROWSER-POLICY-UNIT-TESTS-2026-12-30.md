# Diagnóstico — regressão unitária das políticas de Browser em Windows x64 e ARM64 host/x64 target

**Data:** 2026-12-30  
**Classificação:** `PASS` de teste unitário de segurança/política — não é AC formal e não prova a execução integrada de Browser/FSA.

## Resultado

**PASS — 20 testes específicos de política Browser executaram sem falha em dois ambientes Windows.**

No CI [Run 52580734603](https://github.com/lmacrifilho-prog/Capri/actions/runs/52580734603), os dois jobs de compilação/teste foram concluídos com `success`:

- Windows Server 2022 x64 — job `162696700296`.
- Windows 11 ARM64 host com MSVC host `arm64` e target `x86_64-pc-windows-msvc` — job `162696700140`.

Cada job executou os mesmos 20 testes específicos do Browser, totalizando 40 execuções aprovadas (20 em cada ambiente), sem falhas.

## Cobertura específica (20 testes por ambiente)

### Navegação — 7 testes

- `insecure_schemes_and_malformed_urls_are_rejected`
- `initial_origin_requires_https_without_credentials`
- `local_and_reserved_destinations_are_rejected`
- `same_origin_navigation_and_redirects_are_allowed`
- `a_new_origin_requires_a_user_initiated_top_level_navigation`
- `cross_origin_redirects_are_rejected_even_after_another_origin_was_seen`
- `subresource_policy_allows_only_https_public_resources`

### Proxy/DNS/IP — 9 testes

- `connect_authority_requires_public_https_port_443`
- `every_dns_answer_must_be_public_and_unicast`
- `ipv4_and_ipv6_literals_are_pinned_without_dns`
- `request_header_rejects_body_transfer_encoding_and_host_mismatch`
- `loopback_proxy_denies_a_private_connect_target_before_dialing`
- `dropping_proxy_stops_accepting_new_loopback_connections`
- `proxy_listener_is_bound_to_ipv4_loopback`
- `dns_timeout_keeps_the_single_worker_permit_until_the_os_lookup_exits`
- `dns_answer_collection_deduplicates_and_stops_at_the_configured_limit`

### Protocolo e limpeza de perfil — 4 testes

- `recognizes_only_successful_protocol_command_responses`
- `accepts_only_browser_process_cancel_events`
- `retries_transient_sharing_violations_until_profile_is_removed`
- `does_not_retry_permission_errors`

## Evidência dos logs

Os logs dos jobs listam individualmente os 20 testes com sufixo `... ok`.

- Job x64: os testes aparecem no grupo de testes de infraestrutura iniciado em 2026-12-29 18:05:08 UTC; todos os resultados gerais dos grupos são `test result: ok`.
- Job Windows 11 ARM64 host / target x64: os mesmos testes aparecem em 2026-12-29 18:08:01–18:08:04 UTC; todos os resultados gerais dos grupos são `test result: ok`.
- O job x64 encerrou `success`.
- O job ARM64 host/target x64 também encerrou `success` no teste/build, embora o job GUI seguinte tenha terminado `failure` quando o WebView2 Evergreen 159 produziu o evento legado. A falha GUI não anula os testes unitários anteriores; também não é omitida nem reclassificada como sucesso.

## Correspondência com o código atual

Os três módulos testados foram comparados entre o commit da execução `1bf1cec577e7cd49bc6d09655b7787e09d6813c3` e o HEAD atual `be55c661c60d0ded69924678f06a30c4f02e7be7` da branch `integration/M0012-browser-supply-chain`. Os hashes são idênticos:

| Arquivo | Blob SHA-1 |
|---|---|
| `crates/capri-infrastructure/src/browser_navigation_policy.rs` | `22a4548a108cf40c3675970bf2195c1d93eea693` |
| `crates/capri-infrastructure/src/browser_network_proxy.rs` | `74dbefe61e638140d8777bb75fe2ef4df11164f9` |
| `crates/capri-infrastructure/src/browser_webview.rs` | `ab600e142b6257a555fc4d1e91df3ea722f132ec` |

Logo, o resultado continua aplicável a esses arquivos no snapshot atual da PR #32, sem inferir que os jobs pendentes já terminaram.

## Limites

Estes são testes unitários automatizados de componentes e invariantes selecionados. Não substituem:

- integração real com Evergreen/Canary WebView2;
- prova de cancelamento app-owned dos três FSA pickers;
- teste x64 Capri + x64 WebView2 em Windows 11 ARM64 com emulação;
- auditoria completa de supply chain/licenças;
- validação de todos os requisitos FR-014-BROWSER.

O resultado agregado do workflow 52580734603 permaneceu `failure` porque o job GUI identificou a ausência da capacidade browser-process no Evergreen 159 e a aplicação corretamente recusou a navegação. Essa falha deve continuar visível.

## Estado

`BROWSER-DIAG-03 = PASS` para os 20 testes unitários de política executados em dois ambientes Windows.  
`FR-014-BROWSER = OPEN`; M0012 permanece `IN_PROGRESS / NOT_READY_FOR_DONE`.

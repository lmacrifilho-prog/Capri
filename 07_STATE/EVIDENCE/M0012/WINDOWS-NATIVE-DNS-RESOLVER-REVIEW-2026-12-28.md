# M0012 — avaliação do resolvedor DNS nativo Windows (Rama DNS 0.5.0)

Data: 2026-12-28 (BRT)
Branch: `integration/M0012-browser-supply-chain`
PR: https://github.com/lmacrifilho-prog/Capri/pull/32

## Identificação da fonte

- Projeto: https://github.com/plabayo/rama
- Tag consultada: `rama-0.5.0`
- Commit fonte: `0e74a94ad9d8302b635a5f26a41678f46144b57f`
- Crate: `rama-dns 0.5.0`
- Licença declarada no workspace: `MIT OR Apache-2.0`
- MSRV declarada: Rust `1.97.0`; edição 2024. O MSRV é compatível em princípio com Capri/Rust 1.100.1.

Fonte auditada:
`rama-dns/src/client/windows.rs` no commit fixado acima.

## Capacidades confirmadas no código-fonte

O `WindowsDnsResolver` usa `DnsQueryEx` e o callback de conclusão do Windows, em vez de delegar cada resolução a um worker bloqueante de `ToSocketAddrs`.

O lifecycle da consulta inclui:
- `DnsCancelQuery` quando a future/stream é abandonada ou o timeout é atingido;
- bloco de consulta heap-allocated e estável, preservado até callback e término seguro do cancelamento;
- callback que assume exatamente uma referência `Arc` do contexto e libera registros via `DnsFree`;
- controle de corrida em que a consulta pode concluir antes ou durante o pedido de cancelamento;
- coalescência de consultas concorrentes para o mesmo nome e tipo de registro, dentro da instância do resolvedor.

Configuração disponível:
- timeout padrão de 5 s, configurável;
- `max_concurrency` configurável, mas ilimitado por padrão;
- `burst_limit` configurável, também ilimitado por padrão;
- opção de resolução local do hostname;
- resoluções A e AAAA através de chamadas separadas.

A suíte do próprio resolvedor inclui testes dirigidos a cancelamento:
- `cancel_after_completion_is_harmless`;
- `abandoned_lookups_are_cancelled`;
- `abandoned_shared_query_is_cancelled`;
- `dropping_pending_query_does_not_block_completion_callback`;
- `timed_out_query_parks_until_cancel_callback_fires`;
- `sibling_stream_drop_cancels_in_flight_query_without_hanging`.

Esses testes são evidência do projeto upstream, não testes executados na Capri.

## Limitações e custo de integração

Isto não é um wrapper pequeno em torno de `DnsQueryEx`. O manifesto `rama-dns/Cargo.toml` depende de:
- `rama-core`, `rama-net`, `rama-utils`;
- `moka`, `ahash`, `arc-swap`, `parking_lot`, `pin-project-lite`, `rand`, `tokio`;
- no Windows, `windows-sys 0.101` com APIs DNS/IpHelper/WinSock;
- build dependency `cc`.

O `Cargo.lock` da Capri não contém os crates Rama; a adoção acrescentaria um grafo transitivo substancial. Embora `windows-sys 0.101` já apareça no lockfile, isso não significa que o restante do grafo seja gratuito.

Limitação importante para segurança: `BoundedDnsResolver` limita a quantidade de respostas consumidas pela stream exterior, mas a sua própria documentação esclarece que não limita a alocação/trabalho interno do resolvedor. O código Windows atual constrói uma coleção de registros antes de expô-los. Portanto, esse wrapper sozinho não resolve uma exigência de limite de memória para respostas DNS enormes.

A fonte usa o DNS Client do Windows, mas a Capri ainda precisa validar o comportamento real com:
- DNS definido pelo Windows e cache/hosts;
- VPN, NRPT e split DNS;
- respostas A e AAAA, incluindo conjuntos mistos;
- cancelamento concorrente, timeout, callback tardio e encerramento do runtime;
- limite global de consultas e limite de respostas aplicado antes de qualquer alocação sem limite.

## Decisão técnica nesta etapa

**Candidato forte; integração NÃO aprovada nem implementada.**

Não foi adicionada dependência, alterado `Cargo.lock` ou copiado código unsafe para a Capri. O ambiente de execução desta tarefa não tem `rustc`/Cargo disponível nem acesso de rede para resolver o lockfile; portanto não seria responsável declarar compilação, auditoria de supply chain ou testes Windows sem execução real.

Próxima etapa de implementação, em ambiente Rust habilitado:
1. Criar branch isolada/commit de protótipo com `rama-dns = "=0.5.0"` apenas em dependências Windows e features mínimas.
2. Gerar `Cargo.lock` com Cargo 1.100.1; revisar `cargo tree`, licença de cada transitiva, RustSec e SBOM antes de reter a dependência.
3. Configurar explicitamente `timeout`, `max_concurrency` e `burst_limit`; não aceitar defaults ilimitados.
4. Construir adapter que colete A e AAAA, mantenha o hostname original para Host/SNI e encaminhe somente os IPs validados ao socket pinado.
5. Provar limites de resposta e memória; o atual `BoundedDnsResolver` pode ser insuficiente sem correção upstream ou camada nativa adicional.
6. Executar testes Windows de NRPT/VPN/split DNS, timeout, cancelamento, callback race, limite, peer-IP e cleanup. Manter fallback atual bloqueado se qualquer prova falhar.

## Risco

M0012-R2/R8 permanecem **PARTIALLY MITIGATED — RESIDUAL**. A arquitetura assíncrona nativa tem caminho técnico promissor, mas nenhuma redução de risco é creditada até o adapter, o lockfile, a auditoria e os testes Windows passarem.


## Avaliação adicional — Winsock GetAddrInfoExW e bindings Windows (2026-12-28)

## GetAddrInfoExW / GetAddrInfoExCancel

A documentação oficial da Microsoft confirma uma alternativa de resolução assíncrona pelo Winsock:

- `GetAddrInfoExW` aceita o namespace `NS_DNS` (identificador 12), `OVERLAPPED`, callback e handle de cancelamento. O uso de `NS_DNS` evita consultar todos os namespaces (`NS_ALL`); ainda assim, múltiplos provedores registrados em `NS_DNS` podem ter resultados agregados quando `lpNspId` é nulo.
- `GetAddrInfoExCancel` sinaliza cancelamento e aciona imediatamente o mecanismo de conclusão com `WSA_E_CANCELLED`. A própria Microsoft ressalva que operações subjacentes de alguns provedores, incluindo provedores legados síncronos, **não são efetivamente canceladas** e podem continuar consumindo recursos até terminarem.
- O exemplo oficial aguarda o callback de conclusão mesmo após pedir cancelamento, antes de liberar o estado Winsock. O handle e as estruturas associadas precisam permanecer válidos até a conclusão; portanto, timeout não autoriza liberar imediatamente o contexto assíncrono.
- A interface retorna uma lista vinculada `ADDRINFOEXW`, liberada com `FreeAddrInfoEx`. A documentação consultada não estabelece limite de cardinalidade ou de memória dessa lista. A aplicação teria de impor limite durante a travessia e provar o comportamento do provedor escolhido.

Fontes primárias:
- https://learn.microsoft.com/en-us/windows/win32/api/ws2tcpip/nf-ws2tcpip-getaddrinfoexw
- https://learn.microsoft.com/en-us/windows/win32/api/ws2tcpip/nf-ws2tcpip-getaddrinfoexcancel

## Disponibilidade das bindings já presentes no lockfile

O `Cargo.lock` atual contém `windows-sys` nas versões `0.52.0`, `0.61.2` e `0.101.0`. A documentação de `windows-sys 0.61.2` expõe bindings para `GetAddrInfoExW`, `GetAddrInfoExCancel`, `DNS_QUERY_REQUEST` e `PDNS_QUERY_COMPLETION_ROUTINE:

- https://docs.rs/windows-sys/0.61.2/windows_sys/Win32/Networking/WinSock/fn.GetAddrInfoExW.html
- https://docs.rs/windows-sys/0.61.2/windows_sys/Win32/Networking/WinSock/fn.GetAddrInfoExCancel.html
- https://docs.rs/windows-sys/0.61.2/windows_sys/Win32/NetworkManagement/Dns/struct.DNS_QUERY_REQUEST.html

Isso indica que a versão de bindings necessária já está no lockfile, mas não significa que ela esteja declarada como dependência direta do crate Capri. A integração exigiria habilitar features Windows específicas e revisar a fronteira FFI. O crate `capri-infrastructure` proíbe `unsafe_code`; não se deve contornar essa regra com uma exceção ampla ou copiar FFI sem isolamento e revisão de memória.

## Comparação e decisão

`GetAddrInfoExW` é um candidato experimental útil porque entrega endereços resolvidos sem exigir que Capri implemente seu próprio parser de DNS. Entretanto, a ressalva de provedores síncronos e a ausência de limite documentado da lista de resultados impedem creditar cancelamento completo ou memória estritamente limitada. `DnsQueryEx` continua sendo a API mais específica para DNS e também oferece cancelamento por callback, mas impõe lifecycle equivalente para `DNS_QUERY_RESULT`, `DNS_QUERY_CANCEL` e `DnsRecordListFree`; não documenta um teto de alocação da lista de registros.

**Decisão nesta etapa: nenhuma API foi integrada.** Não houve mudança em `Cargo.toml`, `Cargo.lock`, política DNS, validação de IP ou comportamento do proxy. R2/R8 continuam **PARTIALLY MITIGATED — RESIDUAL**. Próximo protótipo deve ser isolado e provar no runner Windows: uso do namespace/provider efetivo do DNS do sistema (incluindo hosts/NRPT/VPN/split DNS), cancelamento e callback tardio, encerramento sem contexto vivo perdido, limite explícito de resultados e conexão apenas aos `SocketAddr` validados.

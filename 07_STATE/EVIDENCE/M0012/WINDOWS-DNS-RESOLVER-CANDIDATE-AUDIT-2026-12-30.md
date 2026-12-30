# M0012 — Auditoria de candidatos para resolução DNS Windows
Data: 2026-12-30
Estado: RESEARCH_ONLY — candidato não aprovado; nenhuma alteração de produção

## 1. Objetivo e baseline

M0012-R2/R8 mantém um residual: o caminho integrado usa **ToSocketAddrs** em **spawn_blocking**, com deadline de cinco segundos e um permit global mantido pelo worker até a chamada do resolvedor do SO terminar. O waiter pode atingir timeout, mas não encerra a resolução nativa à força.

A implementação atual também preserva controles que não podem ser perdidos:
- valida todos os endereços retornados e rejeita conjuntos mistos com qualquer endereço proibido;
- limita os endereços únicos consumidos a 32;
- fixa os SocketAddr aprovados na conexão real, sem uma segunda resolução do hostname;
- mantém redirects/proxies automáticos desabilitados e as verificações TLS/SSRF existentes.

Este documento compara alternativas. Não altera código, Cargo.toml, Cargo.lock, política, PR #32 ou main.

## 2. Resultado resumido

| Alternativa | Resultado desta auditoria | Motivo |
|---|---|---|
| Windows DnsQueryEx direto | Viável tecnicamente, mas exige uma fronteira FFI isolada e lifecycle nativo rigoroso | A crate de infraestrutura proíbe unsafe; callback, cancelamento e memória precisam permanecer válidos até conclusão terminal |
| async-dns 0.1.1 | REJEITADO | Repositório arquivado; lifecycle de cancelamento não espera callback terminal; consulta AAAA somente quando não há resultado A |
| xdns 0.1.3 + hostnet 0.1.3 | CANDIDATO PARA PoC ISOLADO, NÃO APROVADO | Bom modelo async e integração explícita com configuração de rede/NRPT, mas não reproduz toda a semântica do Windows DNS Client e mantém fallback local via ToSocketAddrs |

A decisão não é baseada em estrelas ou popularidade. Baseia-se em código-fonte, contratos de API, testes e gaps observáveis.

## 3. Windows DnsQueryEx: requisitos de ownership

A API documentada pela Microsoft suporta dois caminhos que precisam ser tratados de forma distinta:
- conclusão síncrona: o resultado é retornado pela própria chamada; não se deve esperar um callback que não virá;
- DNS_REQUEST_PENDING: a chamada tornou-se assíncrona e o callback entrega o resultado terminal.

Para a chamada pendente, o contexto, o DNS_QUERY_RESULT, o handle de cancelamento e os dados de consulta precisam continuar vivos até o callback. DnsCancelQuery solicita cancelamento, mas não espera a conclusão. O chamador precisa acompanhar o callback e somente então liberar o estado associado. A lista de registros retornada precisa ser liberada com DnsRecordListFree.

O exemplo oficial da Microsoft mantém o contexto e usa contagem de referências para manter as estruturas nativas vivas depois do pedido de cancelamento. Isso é o padrão mínimo a imitar.

Referências oficiais:
- https://learn.microsoft.com/en-us/windows/win32/api/windns/nf-windns-dnsqueryex
- https://learn.microsoft.com/en-us/windows/win32/api/windns/nf-windns-dnscancelquery
- https://learn.microsoft.com/en-us/windows/win32/api/windns/ns-windns-dns_query_request
- https://learn.microsoft.com/en-us/windows/win32/api/windns/ns-windns-dns_query_result
- https://learn.microsoft.com/en-us/windows/win32/DNS/dns-constants
- Exemplo oficial C++: https://learn.microsoft.com/en-us/windows/win32/dns/querying-for-records

A crate capri-infrastructure contém #![forbid(unsafe_code)]. Portanto, uma integração FFI direta não deve ser introduzida nesse crate. Se a opção for retomada, exige uma abstração segura, independente e estreita (crate Windows interna ou wrapper de terceiro auditado), com ownership/callbacks demonstrados e sem unsafe espalhado pela infraestrutura.

## 4. async-dns 0.1.1: rejeição

Fonte auditada:
- Repositório: https://github.com/notgull/async-dns
- Revisão consultada: ae259408d48861f92ebdb4f6d5c24ec4292b4c98
- Repositório arquivado; última atualização de código anterior ao estado atual do projeto.
- Manifesto Windows usa windows-sys 0.52, enquanto o grafo atual de Capri já usa windows-sys 0.61.2.

Problemas concretos no backend Windows async-dns/src/windows.rs:
1. lookup() consulta A e só consulta AAAA se o resultado A estiver vazio. Um hostname dual-stack com A e AAAA não recebe ambos os conjuntos.
2. O estado QueryResultsSlot(MaybeUninit<DNS_QUERY_RESULT>) pertence à pilha/futuro que aguarda a resposta.
3. No Drop do futuro, o guard chama DnsCancelQuery, mas não espera o callback terminal.
4. A API não aguarda o fim da consulta em DnsCancelQuery; logo o callback pode ocorrer depois que o futuro e o armazenamento local foram descartados. Isso viola o lifecycle exigido pela API e cria risco de acesso a estado já liberado.
5. O backend ainda usa unsafe impl Send + Sync manual para esse slot.

Decisão: não adicionar async-dns ao workspace. A implementação não satisfaz o padrão de ownership exigido para uma fronteira de segurança.

## 5. xdns 0.1.3 + hostnet 0.1.3: achados

Versões e revisões consultadas:
- xdns 0.1.3, commit e63e7a78f7e0047fe19732bb767e0df1e739071d, MIT, MSRV 1.88.
- xdns-wire 0.1.1, mesma origem e licença MIT.
- hostnet 0.1.3, commit badd6f867e81c074a2e225713b2d5f1427399ed9, MIT, MSRV 1.88.
- Os manifests fixam Rust edition 2024; o toolchain de Capri (Rust 1.100.1) excede o MSRV declarado.

### 5.1 Propriedades favoráveis

- As features padrão de xdns são tokio e hostnet; DoT, DoH, DoQ e HTTP/3 são opcionais e não devem ser habilitadas como atalho.
- Resolver::lookup_ip consulta A e AAAA na mesma operação.
- O motor de resolução é separado do transporte. Ao descartar a consulta, o estado do motor cancela os exchanges associados; o driver usa futures abortáveis e o transporte UDP/TCP é baseado em sockets assíncronos.
- hostnet expõe resolvers por interface, índice de interface, suffixes e domínios de escopo. O socket de consulta pode ser associado ao índice de interface; o backend Windows usa IP_UNICAST_IF / IPV6_UNICAST_IF.
- xdns acompanha a configuração de host via watcher hostnet, e a implementação relê o arquivo HOSTS do Windows periodicamente.
- O codec xdns-wire usa #![forbid(unsafe_code)], valida comprimentos/compressão e limita cada mensagem DNS a 65.535 bytes.

### 5.2 Limitação crítica: não é o Windows DNS Client

Para consultas DNS normais, xdns implementa cliente DNS próprio e fala diretamente com os endereços de resolver obtidos da configuração do host. Isso é diferente de chamar GetAddrInfoW ou DnsQueryEx para cada hostname. Portanto, não se deve afirmar equivalência automática com todo o comportamento do serviço DNS do Windows.

O backend Windows de hostnet foi inspecionado:
- GetAdaptersAddresses fornece resolvers por adaptador e DnsSuffix; o índice de interface acompanha o servidor.
- A leitura de NRPT procura SOFTWARE\Policies\Microsoft\Windows NT\DNSClient\DnsPolicyConfig e SYSTEM\CurrentControlSet\Services\Dnscache\Parameters\DnsPolicyConfig.
- A regra lida exige GENERIC_SERVERS; regras marcadas como DIRECT_ACCESS são ignoradas.
- rule_servers só conserva servidores que são endereços IP literais. Um servidor DNS nomeado por hostname é descartado pelo parser.
- A lista de resolvers de interface cria o search entry a partir de row.DnsSuffix. A função GetInterfaceDnsSettings aparece no caminho de captura/restauração de settings, não na enumeração principal de resolvers. A lista completa de search domains e políticas globais precisa ser comprovada separadamente.
- O código acompanha mudanças de chaves do Registro, mas isso não prova por si só equivalência com o serviço DNS Client, cache DNS nativo, LLMNR, NetBIOS, DirectAccess, NRPT avançada ou todos os cenários VPN/split DNS.

A regra unitária Windows a_rule_is_for_the_domains_and_the_resolvers_it_names testa parsing de nomes e endereços. O teste de host the_resolvers_of_the_host_are_listed verifica enumeração e watcher. Não há, na evidência examinada, um fixture Windows que instale NRPT sintética e demonstre em runtime o roteamento real de consultas xdns através dessa regra.

### 5.3 Limitação crítica: caminho local ainda usa ToSocketAddrs

O trait xdns::io::Runtime tem um método host(). A implementação padrão xdns::io::host cria uma thread dedicada e chama ToSocketAddrs. O futuro recebe o resultado por oneshot; abandonar o future não cancela a thread já iniciada.

O motor pode usar esse caminho para nomes confinados à rede local e nomes de um único rótulo. Por isso, embora as consultas DNS de FQDN por UDP/TCP sejam abortáveis, o pacote não elimina o residual R2/R8 para todos os tipos de nome.

Uma eventual integração Capri teria de:
- aceitar apenas FQDNs absolutos e compatíveis com a política de destino público;
- rejeitar nomes de um rótulo, suffixes locais, .local, home.arpa, localhost e nomes reservados antes de chamar xdns;
- garantir que esses caminhos nunca acionem Runtime::host;
- testar explicitamente esse bloqueio e o cancelamento de uma consulta DNS em andamento;
- manter o gate global de Capri até a operação ser encerrada, sem liberar o permit apenas porque o waiter expirou.

### 5.4 Cache e stale answers

Os defaults de xdns::Options incluem:
- cache de 16 MiB;
- TTL máximo de um dia;
- serve-stale por até um dia;
- stale wait de 1,8 s e TTL stale de 30 s;
- prefetch habilitado.

Não é aceitável transportar esses defaults sem decisão de política. Uma PoC de Capri deve desabilitar armazenamento/cache e stale behavior (por exemplo, cache.size = 0, cache.stale = Duration::ZERO, cache.prefetch = false) para preservar a semântica de resolução fresca. O cap de 32 endereços e a validação de todas as respostas continuam obrigatórios depois da consulta.

### 5.5 Cancelamento e limite de concorrência

Para consultas DNS de FQDN:
- Asking::drop remove a consulta do motor;
- o driver consome os IDs cancelados e aborta os futures de transportes correspondentes;
- o UDP usa socket conectado ao peer DNS e o socket é fechado quando o future de exchange é descartado;
- a consulta A e a AAAA são iniciadas em paralelo; a engine pode avançar por várias scopes/servidores conforme as regras de busca e tentativas.

Uma PoC tem de demonstrar que a combinação de gate global do Capri e cancelamento do driver impede crescimento ilimitado de consultas sob timeouts, mudanças de rede e fallbacks. Não presumir que um único lookup_ip equivale a um único pacote DNS.

## 6. Evidência de CI pública upstream

### xdns

Run #48824994301:
- commit: e63e7a78f7e0047fe19732bb767e0df1e739071d;
- Windows Server 2025 job #150123682528: SUCCESS;
- demais jobs Linux/macOS/ARM e lint/documentação também SUCCESS.

Limite importante: o workflow ci.yml define LOCAL para testar lib, engine, loopback, encrypted, stack, threaded e descriptors. O job Windows não executa tests/host.rs; portanto, não prova o caminho xdns + hostnet lendo NRPT/search policy real do Windows.

Run: https://github.com/kirklin/xdns/actions/runs/48824994301

### hostnet

Run #52307275919, commit badd6f867e81c074a2e225713b2d5f1427399ed9:
- Windows 11 ARM64 job #161768722177: SUCCESS;
- Windows Server 2022 job #161768722293: SUCCESS;
- Windows Server 2025 job #161768722212: SUCCESS;
- nenhum job Windows falhou;
- OmniOS r151056 job #161768722374 falhou no teste específico a_socket_that_is_set_apart_goes_by_a_route_that_names_no_interface, fora do escopo Windows/DNS.
- No Windows 11 ARM64, o log mostra 53 testes de unidade, 16 testes de host não ignorados, 7 doctests e 15 testes de host marcados ignored executados explicitamente, todos passando. O teste de configuração de DNS de interface the_resolvers_of_an_interface_are_set_and_put_back passou.

Run: https://github.com/kirklin/hostnet/actions/runs/52307275919

Isto valida partes importantes do adaptador Windows isoladamente. Não valida a composição xdns+hostnet no Windows nem o comportamento completo de NRPT/DirectAccess/search list no contexto Capri.

## 7. Contrato obrigatório para uma PoC isolada

Uma PoC só poderá avançar se demonstrar:

1. FQDN absoluto; rejeição prévia de nomes locais/relativos e qualquer entrada que acione Runtime::host/ToSocketAddrs.
2. Sistema hostnet habilitado, sem substituição por DNS público codificado, DoH ou DoT.
3. Regras documentadas de NRPT, DNS por interface, suffix search, HOSTS e mudanças de interface validadas no Windows.
4. Cache e serve-stale desabilitados; sem reuse de resposta além da operação.
5. Consulta A + AAAA com coleta limitada; qualquer resposta privada/reservada/loopback/link-local rejeita o conjunto inteiro.
6. Até 32 SocketAddr aprovados, fixados no socket final, sem segunda resolução.
7. Timeout do Capri cancelando os exchanges pendentes, com o gate global mantido até os futures terminarem.
8. Testes com timeout/cancel, host file, suffix, NRPT genérica, DirectAccess, VPN, split DNS, múltiplas interfaces, A/AAAA, CNAME, respostas mistas e overflow.
9. CI nativa Windows x64 e Windows 11 ARM64, mais regressão do proxy DNS-pinned, TLS/SNI, política de navegação e transporte MCP.
10. cargo audit, SBOM, licença de cada dependência transitiva e avaliação de manutenção/versão antes de qualquer mudança de manifesto.

## 8. Decisão

- async-dns: REJEITADO.
- xdns + hostnet: manter como candidato de pesquisa para uma PoC separada; não integrar agora.
- DnsQueryEx direto: manter como alternativa nativa, condicionada a wrapper seguro com lifecycle provado.
- Implementação atual Capri: permanece inalterada, limitada e fail-closed.
- R2/R8: PARTIALLY MITIGATED — RESIDUAL. Nenhuma mitigação adicional ou PASS é concedido por este documento.
- PR #32 e main: intocadas.

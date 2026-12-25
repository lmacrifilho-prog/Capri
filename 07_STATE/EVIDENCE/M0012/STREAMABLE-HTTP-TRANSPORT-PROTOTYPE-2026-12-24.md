# M0012 — Protótipo de preparação do transporte Streamable HTTP

**Data:** 2026-12-24 (America/Sao_Paulo)  
**Branch:** `mission/M0012-external-browser-mcp`  
**PR:** #14 (Draft, aberta; sem merge)  
**Escopo:** preparação do cliente MCP Streamable HTTP; sem autenticação, descoberta ou execução remota ativa.

## Implementado

- `crates/capri-infrastructure/src/mcp_streamable_http.rs` prepara `StreamableHttpClientTransport::with_client` com reqwest customizado.
- Para hostname, a resolução síncrona é executada em `spawn_blocking`. Todos os IPs são coletados, ordenados, deduplicados e validados por `McpServerEndpoint::validate_resolved_addresses`.
- O reqwest fixa o hostname ao conjunto exato de `SocketAddr` aprovados com `resolve_to_addrs`; o URL original preserva Host, hostname TLS e SNI.
- IP literal também passa pela política de endereço antes da construção do cliente.
- TLS Rustls com verificação de certificado e hostname e SNI habilitado.
- Redirects, proxies automáticos, retries automáticos e Referer desativados. Nenhum header de autenticação ou cookie store configurado.
- Timeouts HTTP: conexão 5 s e inatividade de leitura 60 s por operação de leitura. Não há deadline total reqwest: respostas SSE podem ser legitimamente long-lived, e `ClientBuilder::timeout` encerra a resposta quando o corpo termina ou excede o deadline. O limite absoluto de cada chamada MCP deverá ser imposto na camada chamadora/ToolDispatcher por timeout da policy e cancelamento cooperativo antes de habilitar execução remota. Pool ocioso por host: 1; cabeçalhos HTTP/1: máximo 64.
- RMCP: concorrência 1; control timeout 5 s; session recovery timeout 5 s; JSON até 1 MiB; evento SSE até 64 KiB; erro até 8 KiB; sem recuperação transparente de sessão expirada.
- Cadastro `Revoked` é recusado. Preparar o objeto de transporte não abre socket nem envia requisição.

## Dependências fixadas

- `rmcp = 3.17.0`, features cliente e Streamable HTTP reqwest; `default-features = false`.
- `reqwest = 0.13.5`, feature `rustls`; `default-features = false`.
- `tokio = 1.54.2`, features `rt-multi-thread`, `sync`, `time`; `default-features = false`.
- `Cargo.lock` regenerado pelo Cargo e persistido na branch auxiliar após compilação Windows.

## Evidência de compilação

- CI auxiliar #51660188651: `cargo check -p capri-infrastructure --all-targets` SUCCESS no commit auxiliar `bfb83bb6f9fc85f91a5c93069571b86a474edd65`.
- CI auxiliar #51660745916: resolução e validação também com `cargo check ... --locked`, SUCCESS; lockfile foi persistido na branch auxiliar.
- Artefato de lockfile da execução #51660188651: #17799280400.
- CI da M0012 no commit anterior #51658042223 (push) e #51658051366 (PR): SUCCESS após corrigir fixtures JSON; a CI PR validou Windows x64 e Windows 11 ARM64. Essa CI antecede a inclusão do adaptador.

**Limite:** `cargo check --all-targets` compila os test targets, mas não executa os testes. A execução dos novos testes depende da próxima CI completa da branch da missão.

## Não comprovado / fora do escopo deste slice

- Nenhum runtime Tokio gerenciado foi composto no bootstrap desktop nem houve teste de startup/shutdown.
- Nenhuma sessão RMCP foi inicializada; `tools/list` não foi chamada; `tools/call` continua bloqueada. O timeout absoluto por operação ainda precisa ser conectado à camada de chamada/ToolDispatcher antes de qualquer execução remota.
- Nenhum servidor externo, credencial, token OAuth ou perfil pessoal de browser foi conectado.
- O endereço é fixado no construtor reqwest, mas falta prova E2E do IP efetivamente alcançado pelo socket contra DNS rebinding.
- Redirect/downgrade, certificado inválido, resposta JSON/SSE acima do limite, read timeout, interrupção do servidor e prompt injection ainda exigem servidor local de teste e verificações negativas.
- Nenhuma ToolManifest foi registrada e nenhuma permissão foi concedida por metadados remotos.

**Aceitação:** AC-M0012-01..07 continuam `NOT_VERIFIED` (0/7 PASS). B-008 segue GATED; nenhum grant Sensitive/Destructive. `main` permanece inalterada.

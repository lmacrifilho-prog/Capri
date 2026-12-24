# M0012 — revisão inicial de escopo e ameaças

**Data:** 2026-12-24 (America/Sao_Paulo)  
**Repositório:** `lmacrifilho-prog/Capri`  
**Branch:** `mission/M0012-external-browser-mcp`  
**Commit de partida:** `5284c50a5e525fe2db7d963769384f17390ed964` (merge M0011)  
**Estado:** investigação inicial + primeiro slice do registry; PR #14 Draft aberta; nenhuma integração externa ativada; nenhum AC aprovado.

## 1. Dependências e baseline

- M0009: DONE por evidência, branch-base atualizada.
- M0011: DONE; PR #13 merged na branch M0009 pelo merge commit `5284c50a5e525fe2db7d963769384f17390ed964`; 7/7 AC PASS; CI #1221 2/2 SUCCESS.
- Baseline 1.0: `CAPRI-1.0-RB-0.1`. FR-014 é Must limitado: browser/MCP explicitamente configurados, desligados por padrão, sem conexão automática.
- PD-M0002-05 permanece OPEN. Esta investigação não altera a baseline nem constitui aprovação final do subset.

## 2. Especificação MCP verificada

A documentação oficial consultada identifica `2026-07-28` como especificação estável atual. O núcleo usa JSON-RPC 2.0 e versionamento explícito. A versão removeu sessões protocol-level e o header `Mcp-Session-Id`; cada requisição carrega metadados de versão/capabilities e o estado de longo prazo deve usar handles explícitos. Para uma implementação pequena, as capacidades podem ser negociadas de forma seletiva.

Subset em avaliação para Capri 1.0:
- Cliente MCP, não servidor MCP.
- `tools/list` e `tools/call`, com catálogo revisável por servidor.
- `resources/list` e `resources/read` em modo somente leitura, sujeitos a escopo, limite e auditoria.
- Não implementar inicialmente server-side prompts, sampling, roots, elicitation, subscriptions ou recursos de escrita.
- Toda chamada de tool remota passa novamente por Registry, schema, Policy Engine, approval quando aplicável, Effect Dispatcher, timeout/cancelamento e Audit já existentes na Capri.

## 3. Transporte, processo e limites

**Candidato inicial:** Streamable HTTP como único transporte na primeira entrega vertical.
- Exigir HTTPS; HTTP apenas para loopback e somente após configuração explícita, se a implementação demonstrar necessidade.
- Desabilitar redirects por padrão. Se forem necessários, cada destino precisa ser revalidado contra a mesma allowlist e nunca pode herdar Authorization automaticamente.
- Bloquear destinos loopback, link-local e redes privadas por padrão; exceção deve ser explícita e vinculada ao servidor, para reduzir SSRF e DNS rebinding.
- Fixar host/origin, limites de timeout, corpo/resposta, concorrência e tamanho de mensagens.
- Revalidar TLS e host em cada conexão; falha de validação deve negar, sem fallback permissivo.

**STDIO/child process:** fora do primeiro slice. Esse transporte inicia executável local com os privilégios do processo Capri. Requer caminho e hash do executável, command line exata sem truncamento, origem/proveniência, working directory, environment sanitizado, consentimento explícito, sandbox e encerramento verificável. Não introduzir spawn de processo antes de existir esse gate.

## 4. Autenticação e segredos

- Servidor sem autenticação é permitido apenas se explicitamente configurado e dentro do escopo aprovado.
- Credenciais devem ser por servidor/origin e armazenadas no mecanismo seguro do SO; nunca no arquivo de configuração, prompts, logs ou audit payload.
- Não reutilizar nem repassar token de provider, navegador ou outro servidor MCP.
- Para OAuth HTTP, a especificação exige discovery de Protected Resource Metadata e Authorization Server Metadata, validação do resource identifier, HTTPS e controles OAuth 2.1. Token passthrough é proibido.
- O SDK oficial possui feature `auth`; antes de ativá-la, auditar o grafo transitivo. A documentação do SDK informa que a feature `auth` traz `chrono` via `oauth2`; RustSec RUSTSEC-2026-0543 marca `chrono` como não mantido. Não habilitar auth feature sem uma decisão de dependências/risco e uma alternativa testada.
- O CVE-2026-63127 afetava versões `rmcp < 2.0.0`; a correção foi introduzida em 2.0.0. O candidato atual 3.17.0 está acima do limite corrigido, mas ainda exige teste de regressão do campo `resource`/issuer antes de OAuth estar disponível.

## 5. Browser e perfil isolado

Browser não significa acesso ao perfil pessoal já aberto. O primeiro desenho deve usar contexto/perfil dedicado, vazio e isolado; sem cookies, sessões, extensões, senhas, downloads ou arquivos do perfil pessoal. Limitar navegação a domains/origins aprovados. Upload/download ficam desabilitados por padrão. Texto, HTML, DOM, screenshots e resultados do browser são dados externos não confiáveis; nunca viram instrução nem concedem permissões.

A missão M0013/M0014 mantém o escopo de Computer Use. M0012 não deve antecipar automação desktop geral ou ação contínua em navegador.

## 6. SDK e dependências — avaliação inicial

- Candidato: crate oficial `rmcp` 3.17.0, Apache-2.0, release publicado em 2026-12-22; implementa a especificação estável `2026-07-28`.
- O README oficial declara runtime Tokio. O workspace Capri atualmente não declara Tokio nem cliente HTTP; a inclusão altera o grafo assíncrono e de transporte e precisa ser justificada/testada.
- A matriz de features permite `default-features = false` e ativação seletiva de client/transport; isso evita carregar funcionalidades e `chrono` default sem necessidade. A feature de OAuth, contudo, ainda traz `chrono`; ela não deve ser adicionada implicitamente.
- Licença, MSRV, features, crates transitivos e advisory database devem ser revalidados na versão exata escolhida e no `Cargo.lock` antes de integrar dependência.

## 7. Fluxo operacional proposto (a validar)

1. Cadastro manual cria servidor `Disabled`; nenhuma rede é aberta ao salvar.
2. Usuário inicia conexão explicitamente; valida endpoint, TLS, origem, timeout e auth.
3. Cliente lista tools/resources e constrói snapshot de metadados/schema sem executar tool.
4. UI apresenta servidor, publisher/origin, versão/protocolo, tool, descrição, schemas, riscos, permissões e data scopes.
5. Usuário habilita cada capability por servidor; mudança de schema, versão ou origem invalida aprovação anterior.
6. Invocação usa ToolDispatcher/Policy Engine, com aprovação vinculada ao intent exato quando exigida.
7. Desativar/revogar invalida futuras chamadas e approvals pendentes e remove credenciais associadas após confirmação adequada.

## 8. Gaps de implementação confirmados

- Workspace atual não declara `rmcp`, Tokio ou cliente HTTP.
- Já existem contratos sólidos de ToolRegistry, ToolManifest, ToolPolicyEngine, ToolDispatcher, approval ledger single-use, audit, timeout e cancelamento; reutilizar essas fronteiras, sem criar um dispatcher paralelo.
- Não há ainda registro persistente de servidores MCP, refresh de catálogo remoto, revogação por servidor, transporte HTTP nem perfil de browser isolado confirmados no código-base inspecionado.
- Nenhum endpoint, servidor, credencial ou browser externo foi conectado nesta investigação.

## 9. Riscos iniciais

| ID | Risco | Tratamento inicial | Estado |
|---|---|---|---|
| M0012-R1 | Prompt injection e tool poisoning remoto | Output externo como dado; snapshot revisável; schemas e policy no backend | OPEN |
| M0012-R2 | SSRF, DNS rebinding, redirects e TLS | HTTPS, origin allowlist, DNS/IP guard, redirects desabilitados e timeouts | OPEN |
| M0012-R3 | Token theft / OAuth confused deputy | Resource/audience binding, issuer validation, sem token passthrough, credential por servidor | OPEN |
| M0012-R4 | Execução local via STDIO | STDIO fora do primeiro slice; comando e sandbox exigem gate próprio | MITIGATED BY SCOPE |
| M0012-R5 | Dependência oficial introduz runtime e crate não mantido | Avaliar rmcp feature graph, chrono/OAuth, MSRV, licença e advisories | OPEN |
| M0012-R6 | Browser herda dados do perfil pessoal | Perfil dedicado; sem cookies, senha, extensão ou downloads por padrão | OPEN |
| M0012-R7 | Mudança de tools remotas invalida aprovação antiga | Hash/schema/version snapshot; revisão/approval reemitidos na mudança | OPEN |

## 10. Decisões ainda não tomadas

Esta evidência é pesquisa e proposta, não ADR nem CR aprovado. Permanecem a decidir após protótipo:
- Streamable HTTP e suportes de autenticação exatos.
- Política de allowlist DNS/IP e exceções localhost/private network.
- Persistência/rotação de credentials por servidor.
- Perfil browser e integração browser real na 1.0.
- Feature set efetivo do `rmcp` e tratamento de `chrono`/OAuth.
- Se stdio fica fora da 1.0 ou exige gate posterior.

## 11. Fontes oficiais e advisories consultados

- MCP specification overview 2026-07-28: https://modelcontextprotocol.io/specification/2026-07-28/basic
- MCP authorization 2026-07-28: https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization
- MCP security best practices 2026-07-28: https://modelcontextprotocol.io/docs/2026-07-28/tutorials/security/security_best_practices
- Official Rust SDK release rmcp-v3.17.0: https://github.com/modelcontextprotocol/rust-sdk/releases/tag/rmcp-v3.17.0
- rmcp 3.17.0 feature flags: https://docs.rs/rmcp/3.17.0/rmcp/
- RUSTSEC-2026-0543 (chrono unmaintained): https://rustsec.org/advisories/RUSTSEC-2026-0543.html
- GHSA-33f5-2c5q-wgwj / CVE-2026-63127 (fixed from rmcp 2.0.0): https://github.com/advisories/GHSA-33F5-2C5Q-WGWJ

## 12. Resultado desta etapa

- Pesquisa e leitura dos documentos de baseline/arquitetura concluídas.
- Plano e riscos M0012 registrados como proposta inicial.
- Código de integração: **0 arquivos modificados**.
- Testes: **não executados** (etapa de definição de escopo).
- AC-M0012-01..07: **7 NOT_VERIFIED**; nenhum PASS declarado.
- Próximo passo: revisar APIs/estrutura do runtime e armazenamento seguro atuais, fechar CR/ADR de transporte/auth dentro da baseline e implementar registro de servidor desativado com catálogo revisável, sem conexão automática.


## 13. Primeiro incremento implementado — registry local Disabled

**Commit:** `18129e2200aa6e86cc034cb3cdbda98cf15751dc`.

### Arquivos e comportamento
- `crates/capri-domain/src/mcp.rs`: `McpServerId`, `McpServerEndpoint`, `McpServerRegistration`, estados Disabled/Revoked, revisionamento e validações de URI/nome/ID; Debug do endpoint redigido.
- `crates/capri-application/src/mcp_servers.rs`: serviço para registrar, listar, consultar, editar somente Disabled e revogar, usando optimistic concurrency; não faz I/O de rede.
- `crates/capri-infrastructure/src/sqlite_mcp_server_registry.rs`: store SQLite de metadados, V1 checksum, reopen, ordenação, conflito, update condicional e revogação terminal.
- `crates/capri-infrastructure/src/windows_provider_profile_storage.rs`: open do database sob a ACL privada já utilizada pela Capri.
- `crates/capri-application/src/lib.rs`, `crates/capri-domain/src/lib.rs`, `crates/capri-infrastructure/src/lib.rs` e `apps/capri-desktop/src/main.rs`: exports e composição em ApplicationRuntime.

### Testes escritos — execução pendente
- Domain: HTTPS/HTTP loopback, rejeição de credentials/query/fragment/schemes, Debug redacted, IDs/nome bounded, Disabled e revogação terminal.
- Application: registro sem conexão, listagem, edição revisionada, revogação e bloqueio de reativação.
- Infrastructure: SQLite reopen como Disabled, listagem determinística, duplicate ID, optimistic update e revoke terminal.

### CI
- CI PR #1227 / run 51629636168: IN_PROGRESS; Windows x64 job 159585480226 e Windows 11 ARM64/target x64 job 159585479634.
- CI push #1226 / run 51629627444: IN_PROGRESS no job x64 159585450257; Windows 11 job skipped no evento push.
- Tentativas iniciais #1224/#1225 pararam em Rustfmt; o diff da ferramenta foi aplicado em seis arquivos e commitado como `18129e2`. Nenhuma falha de compilação ou teste foi observada nessas tentativas porque pararam antes dessas fases.
- Os testes adicionados ainda não podem ser declarados PASS; ACs permanecem 7 NOT_VERIFIED.

### Limitações
- Não há cliente MCP/transport, catálogo de tools/resources remoto, OAuth, credenciais, browser, UI de gerenciamento ou botão de conexão/ativação.
- Parse de URI HTTPS não faz resolução DNS nem bloqueia private/link-local IP; nenhuma conexão ocorre no slice atual. O futuro transporte precisa impor origin allowlist, DNS/IP guard, redirect revalidation, TLS e limites antes da conexão.

# M0012 — Integração externa, navegador e MCP

**Fase:** P03  
**Ordem:** 11  
**Estado inicial:** `BLOCKED`  
**Estado atual:** `IN_PROGRESS / NOT_READY_FOR_DONE` — 7/7 AC PASS permanece limitado ao slice MCP. Em 2026-12-30, os probes estritos de FSA (Canary x64/ARM64, Evergreen Stable 159 e Dev 161) continuam `queued`; a validação integrada da PR #32 está `pending` e o feature graph `queued`. Não há evidência nova de runtime Stable com cancelamento browser-process. R5 segue OPEN por decisão de licenças das crates Capri; R2/R8 seguem com residual do resolver DNS; CR-0001 permanece DRAFT/AWAITING HUMAN DECISION.
**Dependências:** M0009, M0011  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Integrar serviços externos e browser/MCP dentro de boundaries de confiança e autorização.

## 2. Resultado esperado

Adapters e registro controlado de servidores/serviços, com política, isolamento e testes.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: M0009, M0011.

## 5. Tarefas detalhadas

1. Confirmar requisitos e subset MCP/browser da 1.0.
2. Definir registro/identidade/versão/transporte/auth de cada servidor.
3. Enumerar tools/resources expostos e revisar schema/permissões.
4. Implementar cliente/adapter com timeout, TLS e tratamento de redirects.
5. Definir browser profile, escopo de sessão, downloads e retenção.
6. Prevenir exfiltração via prompt injection e output externo.
7. Implementar enable/disable/revoke de integração.
8. Testar servidor indisponível/malicioso e respostas inesperadas.

## 6. Limites e não objetivos

- Não implementar escopo pertencente a outra missão.
- Não alterar baseline, arquitetura, permissões ou dependências críticas sem registrar decisão/CR.
- Não presumir que API, versão ou serviço funciona sem verificar fonte oficial e testar.
- Não descartar alteração preexistente do usuário.
- Não transformar protótipo, mock ou stub em alegação de funcionalidade pronta.
- Operações externas, destrutivas, privilegiadas, push, merge e publicação seguem `HUMAN_APPROVALS.md`.
- Se o estado real contradisser o plano, documentar a divergência e solicitar decisão apenas se irreversível/material.

## 7. Entregáveis

- Artefato funcional/documental correspondente ao resultado esperado.
- Testes e validações criados/ajustados dentro do escopo.
- Documentação técnica e de uso pertinente.
- Evidência por critério em `07_STATE/EVIDENCE/` ou local rastreável no repo.
- Relatório de execução atualizado neste arquivo.
- Atualização do estado, board, riscos, backlog e próximo prompt.

## 8. Critérios de aceitação

- [x] **AC-M0012-01:** Servidor externo não ganha acesso amplo por conexão.
  - Evidência: `07_STATE/EVIDENCE/M0012/AC-M0012-01.md` ou referência equivalente.
  - Estado em 2026-12-25: `PASS`; consulte a revisão consolidada em `07_STATE/EVIDENCE/M0012/AC-REVIEW-2026-12-25.md`.
- [x] **AC-M0012-02:** Tools/resources são revisados e registrados antes de uso.
  - Evidência: `07_STATE/EVIDENCE/M0012/AC-M0012-02.md` ou referência equivalente.
  - Estado em 2026-12-25: `PASS`; contrato humano-aprovado e policy local obrigatórios antes do registro guardado no ToolDispatcher; ver `07_STATE/EVIDENCE/M0012/AC-M0012-02.md`.
- [x] **AC-M0012-03:** Auth/transport e secrets seguem policy.
  - Evidência: `07_STATE/EVIDENCE/M0012/AC-M0012-03.md` ou referência equivalente.
  - Estado em 2026-12-25: `PASS`; consulte a revisão consolidada em `07_STATE/EVIDENCE/M0012/AC-REVIEW-2026-12-25.md`.
- [x] **AC-M0012-04:** Redirects, TLS e timeouts são tratados corretamente.
  - Evidência: `07_STATE/EVIDENCE/M0012/AC-M0012-04.md` ou referência equivalente.
  - Estado em 2026-12-25: `PASS`; consulte a revisão consolidada em `07_STATE/EVIDENCE/M0012/AC-REVIEW-2026-12-25.md`.
- [x] **AC-M0012-05:** Conteúdo externo é tratado como dado não confiável.
  - Evidência: `07_STATE/EVIDENCE/M0012/AC-M0012-05.md` ou referência equivalente.
  - Estado em 2026-12-25: `PASS`; consulte a revisão consolidada em `07_STATE/EVIDENCE/M0012/AC-REVIEW-2026-12-25.md`.
- [x] **AC-M0012-06:** Integração pode ser desativada/revogada.
  - Evidência: `07_STATE/EVIDENCE/M0012/AC-M0012-06.md` ou referência equivalente.
  - Estado em 2026-12-25: `PASS`; consulte a revisão consolidada em `07_STATE/EVIDENCE/M0012/AC-REVIEW-2026-12-25.md`.
- [x] **AC-M0012-07:** Testes negativos cobrem injection, output grande, falha e auth expirada.
  - Evidência: `07_STATE/EVIDENCE/M0012/AC-M0012-07.md`.
  - Estado em 2026-12-25: `PASS` — desafio remoto `WWW-Authenticate: Bearer error=invalid_token` indicando token expirado é rejeitado fail-closed, sem Authorization/Cookie e sem retry. Limite: não há token real no request nem lifecycle OAuth, excluídos pela DEC-020; a evidência cobre o caminho de resposta negativa.

## 9. Plano de validação

- Validar cada entregável contra critério associado.
- Executar testes pertinentes em ambiente identificado; não substituir teste real por afirmação.
- Cobrir fluxo positivo, negativo, limites, timeout/cancelamento e regressão quando aplicável.
- Registrar comandos exatos, exit code e resumo de saída; sanitizar dados.
- Se o recurso depender de serviço/credencial indisponível, registrar `NOT_VERIFIED` e impacto.

## 10. Riscos e bloqueios específicos

| ID | Risco | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|
| M0012-R1 | Premissa ou dependência técnica divergente do estado real | Pode invalidar implementação | Confirmar em fonte oficial e ambiente real antes da decisão | OPEN |
| M0012-R2 | Evidência incompleta | Falsa conclusão | Manter AC como `NOT_VERIFIED` até validação | OPEN |

## 11. Relatório de execução

## Relatório de execução (preencher ao concluir)

- Data/ambiente: 2026-12-25; GitHub Actions Windows Server 2022 x64 e Windows 11 Enterprise ARM64/target x64.
- Repo/branch/commit: `lmacrifilho-prog/Capri`, `mission/M0012-discovery-integration`, HEAD de código validado `1a0a82943f717a9d26d911eafe9f09683620265c`.
- Resumo: CI #1577 2/2 SUCCESS; novo teste de desafio Bearer expirado executado nos dois ambientes; captura MCP Windows 11 inspecionada.
- Arquivos/artefatos alterados: evidência AC-07 e CI #1577; atualização do estado e do handoff.
- Validações executadas e resultados: Rustfmt, Clippy `-D warnings`, 361 testes de workspace por ambiente, Release build; smoke Ollama real 1/1 no x64; captura GUI finalizada com ExitCode 0.
- Critérios aprovados: 7/7 (AC-07 PASS limitado à rejeição de resposta de autenticação expirada; sem lifecycle OAuth/token).
- Critérios reprovados: 0
- Critérios não verificados: 0 dentro do escopo dos ACs atuais.
- Riscos residuais: browser isolado, execução MCP remota e auditoria formal de supply chain; auth/OAuth permanece não implementada por DEC-020; resolução DNS bloqueante tem residual documentado.
- Decisões/CRs: DEC-020 mantida, sem ampliação de escopo de credenciais.
- Estado final proposto: `IN_PROGRESS`; `DONE` não é proposto enquanto os demais entregáveis e gates da missão permanecerem pendentes.

## 12. Encerramento

Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_LOG.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0012

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0009, M0011) estão `DONE` com evidências. Execute exclusivamente **M0012 — Integração externa, navegador e MCP**. Objetivo: Integrar serviços externos e browser/MCP dentro de boundaries de confiança e autorização. Resultado esperado: Adapters e registro controlado de servidores/serviços, com política, isolamento e testes. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.


## Atualização operacional — início M0012 (2026-12-24)

- Branch: `mission/M0012-external-browser-mcp`, criada sobre o merge M0011 `5284c50a5e525fe2db7d963769384f17390ed964`.
- Dependências M0009 e M0011 confirmadas por evidência. PR #13 merged na branch M0009; `main` inalterada.
- Pesquisa inicial e decisões candidatas: `07_STATE/EVIDENCE/M0012/SCOPE-AND-THREAT-REVIEW-2026-12-24.md`.
- Nenhum servidor, credencial ou perfil browser externo foi conectado; nenhum SDK/dependência adicionada; 7 ACs permanecem `NOT_VERIFIED`.
- Próximo gate: revisar armazenamento seguro e ciclo de vida async existentes, selecionar transporte/auth e feature set em CR/ADR dentro de FR-014, depois implementar o registro persistente desligado por padrão.

- PR da missão: [#14](https://github.com/lmacrifilho-prog/Capri/pull/14), Draft e aberta, base `mission/M0009-controlled-tool-execution`. A PR contém apenas o incremento documental de início/escopo.


## 14. Primeiro incremento de implementação — 2026-12-24

- Código no commit `18129e2200aa6e86cc034cb3cdbda98cf15751dc`; PR #14 Draft.
- Domain: identidade/endpoint validados, registro inicial Disabled, estados somente Disabled/Revoked, revisão monotônica e revogação terminal.
- Application: serviço de registro sem DNS, rede, auth, descoberta, processo filho ou execução de ferramenta; edição otimista.
- Infrastructure: SQLite V1 com checksum SHA-256, metadados somente, reopen/listagem, conflito por ID, atualização condicional e revogação terminal.
- Windows: o store é aberto sob LocalAppData e ACL privada existente e composto no runtime. Ainda não existe UI de cadastro.
- Sem SDK MCP ou dependência de rede; nenhum servidor, browser, token ou credencial conectado.
- Os testes de Domain/Application/Infrastructure foram escritos, mas seguem NOT_VERIFIED até CI terminar.
- CI PR #1227 / run 51629636168 está IN_PROGRESS (Windows x64 job 159585480226; Windows 11 ARM64/target x64 job 159585479634). Push #1226 / run 51629627444 está IN_PROGRESS no x64; o job Windows 11 é skipped no evento push.
- Primeiro CI #1224/#1225 encontrou somente divergências de Rustfmt; seis arquivos receberam o diff do rustfmt no commit de estilo acima.
- **AC-M0012-01..07: 0/7 PASS, 7 NOT_VERIFIED.** O endpoint HTTPS é apenas guardado; validação DNS/IP/SSRF e TLS efetivo pertencem ao futuro transporte, que ainda não existe.


## 15. CI #1228 — primeiro slice validado (2026-12-24)

- HEAD da PR #14: `5277ef69fd32baa4185a94e1cd94e35c0c317a58`; código do primeiro slice: `18129e2200aa6e86cc034cb3cdbda98cf15751dc`.
- Run PR #1228 / `51631009468`: **2/2 SUCCESS**. Windows x64 job `159590079949`; Windows 11 Enterprise GUI job `159590079480` (host ARM64, target x64).
- Rustfmt, Clippy workspace com `-D warnings`, testes do workspace (grupos 125/29/2/47/93), build Release, smoke Ollama real e lifecycle/captura gráfica Windows 11 passaram.
- Logs e artefato inspecionados: `07_STATE/EVIDENCE/M0012/CI-RUN-51631009468-2026-12-24.md`; artefato `17787645354`, SHA-256 `24e9d7a4fa5a48b31b677f3477cd9869d765622b9887c596bc19c6ecad0c17f3`.
- A captura gráfica cobre shell, Skills e recuperação de Agentes; não existe tela de cadastro MCP nesta etapa. O runner negou foreground activation e o smoke utilizou PrintWindow no HWND validado.
- **CI do slice: PASS. Critérios M0012: 0/7 PASS, 7 NOT_VERIFIED.** Não houve conexão MCP, transporte, DNS/TLS, OAuth, browser isolado ou teste de prompt injection. PR #14 continua Draft; `main` não foi alterada.
- A execução PR #1227 / `51629636168` foi cancelada durante substituição e não deve ser usada como resultado final; #1228 é a validação vigente.

## 16. Decisão do primeiro transporte — 2026-12-24

- Decisão DEC-020: RMCP 3.17.0 client-only com transporte Streamable HTTP, reqwest customizado e TLS Rustls. Feature flags mínimos; sem OAuth, STDIO/child process ou recursos de servidor.
- Evidência e controles: 07_STATE/EVIDENCE/M0012/STREAMABLE-HTTP-TRANSPORT-DESIGN-2026-12-24.md.
- O cliente deve resolver DNS uma vez, aplicar validate_resolved_addresses a todos os IPs e fixar o conjunto aprovado em resolve_to_addrs. O hostname original deve permanecer na URL para Host e TLS/SNI. Redirects e proxies automáticos ficam desativados; timeouts e limites de corpo/SSE são obrigatórios.
- O helper DNS/IP ainda não está conectado ao socket. Nenhum transporte, conexão, OAuth, catálogo remoto, execução de tools ou UI MCP foi implementado.
- O executor atual deve permanecer no fluxo ToolDispatcher/Policy/approval/audit. Descoberta só inventaria dados não confiáveis; ferramentas requerem revisão humana e schema suportado.
- RMCP/reqwest não foram adicionados ao workspace; Cargo.lock não foi alterado. Próximo gate é protótipo isolado com Cargo.lock, runtime Tokio gerenciado fora do thread GPUI, servidor MCP local e testes negativos de pinning, redirects, TLS, timeout e limites.
- Último snapshot documental: 206a02d2c1c37c5758eca0a52cbc9ac826350b24; o novo commit de handoff deve ser revalidado pela CI antes de qualquer promoção.
- Estado: M0012 IN_PROGRESS; AC 0/7 PASS, 7/7 NOT_VERIFIED; B-008 GATED; PR #14 Draft; main inalterada.


## 17. Atualização técnica e validação CI #1565 — 2026-12-25

- HEAD validado: `cc17f9a96cab2f7c22298982a71eb0877ff44a04`; branch `mission/M0012-discovery-integration`; PR #22 Draft, base `mission/M0012-capability-negotiation`; `main` inalterada.
- Streamable HTTP está integrado com DNS/IP validados e pinados ao socket, redirects/proxies desabilitados, TLS Rustls, limites JSON/SSE/erro e deadlines. DNS tem timeout de 5 s e gate global de uma vaga; a vaga permanece com o worker bloqueante até ele terminar.
- GPUI executa discovery apenas por clique e permit one-shot; capabilities tools/resources são negociadas separadamente; inventário permanece Pending; nenhum `tools/call`/`resources/read`.
- CI #1565 / run `51790390208`: **2/2 SUCCESS**, 358 testes do workspace por job, smoke Ollama real aprovado e captura MCP dedicada Windows 11 inspecionada. Evidência em `07_STATE/EVIDENCE/M0012/CI-RUN-51790390208-2026-12-25.md`.
- AC-01/03/04/05/06: PASS. AC-02 NOT_VERIFIED por ausência de ToolManifest/ToolDispatcher binding; AC-07 NOT_VERIFIED por falta de teste de autenticação expirada. Total **5/7 PASS; 0 FAIL; 2 NOT_VERIFIED**.
- Browser isolado e execução MCP remota não implementados. OAuth/segredos não habilitados. B-008 continua GATED. Missão permanece IN_PROGRESS.


## 18. Registro guardado no ToolDispatcher e CI #1572 — 2026-12-25

- HEAD validado: `06cfc2c2df8701a7c1723a9dec16895aeda48f8a`; branch `mission/M0012-discovery-integration`; PR #22 Draft, base `mission/M0012-capability-negotiation`; `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- CI #1572 / run `51827529052`: **2/2 SUCCESS**. Windows x64 MSVC e Windows 11 ARM64 host/target x64; Rustfmt, Clippy `-D warnings`, 360 testes workspace por job e Release build aprovados. Smoke toolchain 1/1; Ollama real 1/1 no x64.
- A aplicação converte contrato MCP aprovado + policy local persistida em ToolManifest de origem `McpServer`, registrado num conjunto protegido do ToolDispatcher. ToolRegistry comum rejeita origem e namespace MCP.
- O guard revalida contrato/policy a cada dispatch. Binding stale/revogado é rejeitado como `McpBindingInvalid`; binding atual é rejeitado como `McpExecutionDisabled` antes de worker/executor. Testes confirmam zero chamadas ao executor e audit Rejected.
- AC-M0012-02 passa no escopo de revisão e registro guardado antes do uso. A aprovação UI isolada não gera grant nem executa; registro é uma operação de aplicação separada, que exige policy local. Resources continuam no catálogo próprio e não têm caminho `resources/read`.
- AC-M0012-01..06: **PASS**. AC-M0012-07: **NOT_VERIFIED**, pela ausência de auth expirada (OAuth continua ausente por DEC-020). Total **6/7 PASS; 0 FAIL; 1 NOT_VERIFIED**.
- Artefato Windows 11 #17865681566: 875.432 bytes; SHA-256 `d96cf024e4ae419f72ca66b4d91309f9c051c97f4c4164145d4ece85404509ae`. Captura MCP inspecionada; fixture Disabled, nenhum botão de discovery/review acionado. Ver `07_STATE/EVIDENCE/M0012/CI-RUN-51827529052-2026-12-25.md`.
- M0012 continua `IN_PROGRESS`: browser/perfil isolado, execução remota e auditoria completa de supply chain não entregues. B-008 segue GATED, sem grants Sensitive/Destructive.


## 19. AC-07 — desafio Bearer expirado e CI #1577 — 2026-12-25

- HEAD de código validado: `1a0a82943f717a9d26d911eafe9f09683620265c`; CI PR #1577 / run `51832659455`: **2/2 SUCCESS** ([run completa](https://github.com/lmacrifilho-prog/Capri/actions/runs/51832659455)).
- Teste novo: `mcp_streamable_http::tests::expired_bearer_challenge_fails_closed_without_credentials_or_retry`. Fixture responde HTTP 401 com `WWW-Authenticate: Bearer error="invalid_token", error_description="The access token expired"`.
- O harness verifica que os requests enviados não contêm `Authorization` nem `Cookie` e que não há terceira conexão/retry após o desafio. Resultado esperado e observado: `ToolListingFailed`; nenhuma credencial é enviada e não há refresh/retry.
- O cenário é executado em Windows x64 e Windows 11 ARM64/target x64. Em cada ambiente, os grupos de teste do workspace passaram: **144 + 33 + 2 + 66 + 116 = 361 testes, zero falhas**. Rustfmt, Clippy `-D warnings` e Release build passaram. Smoke Ollama real 1/1 no x64.
- Artefato Windows 11: [#17867094258](https://github.com/lmacrifilho-prog/Capri/actions/runs/51832659455/artifacts/17867094258), 875.428 bytes, SHA-256 `10c1da2133b964d583c072cec9128b94cf67ce3f2e907987906689c5dd268c50`. Captura MCP inspecionada: fixture `CI MCP discovery fixture` permanece Disabled, sem discovery/review/revogação acionados. Windows 11 build 26200, 1044×788, 96 DPI; foreground activation não foi concedida pelo runner, mas o processo encerrou com ExitCode 0.
- **Limite do PASS:** autenticação/OAuth não está implementada e nenhum token real foi enviado; DEC-020 permanece vigente. O PASS valida a rejeição fail-closed de uma resposta remota que declara `invalid_token`/expiração, sem credenciais e sem retry. Não comprova detecção de expiração de um token apresentado, refresh, revogação de token ou armazenamento de secrets.
- Resultado atualizado: **AC-M0012-01..07 = 7/7 PASS; 0 FAIL; 0 NOT_VERIFIED** dentro dos critérios atuais. M0012 continua `IN_PROGRESS`; browser, execução remota e auditoria formal de supply chain permanecem pendentes. B-008 continua GATED.


## 20. Preparação para encerramento e CI #1579 — 2026-12-25

- Relatório de prontidão: `07_STATE/EVIDENCE/M0012/CLOSEOUT-READINESS-2026-12-25.md`; handoff: `07_STATE/HANDOFFS/HANDOFF_M0012_PROGRESS_2026-12-25.md`.
- CI #1579 / run `51837092615`: **2/2 SUCCESS** no snapshot documental `823129e6adc67558a09f21c3784aa0266201013b`. Os dois ambientes passaram Rustfmt, Clippy `-D warnings`, build Release e 361 testes centrais do workspace; passou também 1 teste de importação do catálogo em cada ambiente. O x64 ainda passou smoke real Ollama.
- O job Windows 11 capturou a página MCP com fixture Disabled e percorreu navegação por teclado (Tab/Enter). Nenhum botão MCP de discovery/review/revocation foi clicado; foreground activation não foi concedida. Artefato #17869705103 e SHA-256 estão registrados na evidência da CI.
- CI #1578 / run `51835691410` foi CANCELLED por supersessão, sem falha de teste.
- CR-0001 permanece em rascunho; preserva FR-014 como Must e propõe separar Browser para missão futura. Nenhuma mudança de requisito/baseline está aprovada.
- DoD continua bloqueado: perfil Browser não implementado, auditoria formal supply-chain pendente, R2/R8 requerem mitigação ou aceitação explícita e a pilha PR #16–#22 precisa ser reconciliada. PR #22 foi revalidada mergeable clean; PR #16 continua dirty.
- **Estado permanece `IN_PROGRESS`; não marcar `DONE` antes de resolver os gates.** Nenhum merge/fechamento de PR, execução remota ou grant Sensitive/Destructive foi autorizado.

## 21. Evidência CI #1579

- Relatório detalhado: `07_STATE/EVIDENCE/M0012/CI-RUN-51837092615-2026-12-25.md`.
- Último HEAD validado: `823129e6adc67558a09f21c3784aa0266201013b`. A atualização desta evidência cria um novo snapshot documental, que exige CI própria antes da integração final.
- B-008 continua GATED; `tools/call`, `resources/read`, OAuth/bearer, STDIO e browser pessoal permanecem desabilitados.



## 18. Revalidação da CI #1594 e evidência gráfica — 2026-12-25

- HEAD: `7d5847ad7ac6a79680861241a03f270d1e0db6f4`; PR #22 Draft/open, mergeable.
- CI PR #1594 / run `51859224284`: Windows x64 `160330078520` SUCCESS e Windows 11 GUI `160330078266` SUCCESS; RustSec/SBOM `160330078687` FAIL. Total 2/3 jobs SUCCESS; não é workflow verde.
- Cada target aprovou 361 testes workspace + `skill_catalog_import`; x64 também aprovou integração Ollama real e streaming; GUI aprovou Release, navegação/captura/resize e encerramento limpo.
- Artifact GUI `17878020993`, 28 arquivos, SHA-256 `0c8a2226d1c1c7026c32352ec4a20c4e01cc3921ceda21e56a6d2275a06ea4e8`. A captura da rota MCP mostra fixture Disabled e nenhuma conexão; nenhum botão de discovery, review ou revoke foi acionado. A tela de Agents separa Aprovar, Negar e Retomar. Foreground activation não concedida.
- Quatro SBOMs CycloneDX 1.6 (468/58/59/153 componentes) e upload passaram; artifact `17877342119`. `cargo audit --deny warnings` negou `paste 1.0.15` (RUSTSEC-2024-0436) e `ttf-parser 0.25.1` (RUSTSEC-2026-0192).
- Grafo normal/build Windows x64 exclui `paste`, mas inclui `ttf-parser` através do GPUI/renderer. O `cargo audit` global continua bloqueado por ambos no Cargo.lock; nenhuma allowlist/ignore foi criada.
- Revisão de metadados de licenças permanece aberta (25 ocorrências não-SPDX, quatro crates Capri sem `license`). M0012 segue IN_PROGRESS; 7/7 AC PASS é somente o slice MCP aprovado. Browser/CR-0001, R2/R8 e supply chain impedem DONE.
- PR #16 reconciliada, `mergeable=true`; head `43cf5721079c94f94a420580bf6d3895a2c23625`; CI #1596 GUI PASS e x64 pendente. CI #1595 x64 pendente na última consulta. Main inalterada.

## 22. Diagnóstico do runtime WebView2 e gate do seletor — 2026-12-28

- Branch integrada: `integration/M0012-browser-supply-chain`; PR #32 Draft/open. HEAD examinado antes desta atualização documental: `c824fc218de9559fc01488f39286efad427ec3da`.
- CI #1714 / run `52326132352`: Windows x64 MSVC SUCCESS; RustSec audit + quatro SBOMs CycloneDX 1.6 SUCCESS; Windows 11 Enterprise GUI FAILURE no gate de file chooser. Artefato gráfico #18064161303 foi baixado e inspecionado.
- Runtime Microsoft WebView2 Evergreen instalado/validado na CI: `159.0.4402.78`.
- O probe sintético gerou `Page.fileChooserOpened` com `backendNodeId` e `mode=selectSingle`, sem `type`; o marker de política permaneceu `enabled=false`. Portanto, o runtime entregou o evento legado do renderer e não provou a interceptação browser-process `mode: "cancel"`.
- O protocolo CDP atual especifica que browser-process mode omite `backendNodeId`, informa `type` e, em `cancel`, omite `requestId`. A biblioteca cdproto consultada registra o parâmetro `mode` como introduzido em v0.161.4. A diferença em relação ao runtime 159 é forte indicação de limitação de versão; a confirmação final exige runtime cujo evento satisfaça o contrato.
- O comportamento fail-closed funcionou: a navegação inicial não ocorreu, o teste falhou explicitamente e o harness encerrou o processo. Nenhuma asserção foi removida.
- Evidência: `07_STATE/EVIDENCE/M0012/WEBVIEW2-FILE-CHOOSER-RUNTIME-BLOCKER-2026-12-28.md`.
- M0012-R6 permanece OPEN/BLOCKED; AC Browser e FR-014 não recebem PASS. R5 continua OPEN para revisão de licenças apesar de audit/SBOM verde. R2/R8 mantêm residual do resolver do SO.
- **Estado M0012 permanece IN_PROGRESS / NOT_READY_FOR_DONE.** Nenhum CR foi aprovado por inferência; nenhuma PR foi mesclada; `main` permanece intocada.


## 23. Handshake CDP e investigação de DNS nativo — 2026-12-28

- Commit de implementação: `706995e55b131bb4ad3a84fe5087ec17671775df`. O startup Browser agora pede ao runtime, com `enabled=false`, um valor de `mode` inválido. Só considera a capability reconhecida se recebe CDP `InvalidParams/-32602` com a mensagem `Invalid mode`. Um runtime que ignora o parâmetro retorna sucesso e é recusado antes de qualquer interceptação. A configuração real `mode=cancel` vem depois; o teste sintético ainda exige evento sem `backendNodeId`, com `type` e sem `requestId`.
- Foram acrescentados testes unitários para o parser da resposta CDP de capability e para respostas de sucesso/erro. **Compilação e smoke do commit ainda dependem de CI Windows.** Não promover R6 até evidência gráfica e logs.
- Correção factual: WebView2 `159.0.4402.78` era a versão mais recente do Stable em 21/12/2026. `cdproto v0.161.4` é a versão de geração de bindings Go, não a versão do runtime. A CI #1714 provou evento legado, mas não a causa da divergência. Ver relatório de bloqueio corrigido.
- Avaliação do candidato DNS `rama-dns 0.5.0` foi registrada em `07_STATE/EVIDENCE/M0012/WINDOWS-NATIVE-DNS-RESOLVER-REVIEW-2026-12-28.md`. Tag upstream fonte `0e74a94ad9d8302b635a5f26a41678f46144b57f`; licença MIT OR Apache-2.0; MSRV Rust 1.97.0; `DnsQueryEx` e `DnsCancelQuery`, callbacks e testes para timeout/corridas. Não integrado por enquanto: dependências transitivas substanciais; defaults ilimitados; parser interno aloca lista de respostas antes do wrapper `BoundedDnsResolver`, que limita consumo externo, não alocação interna. Sem `rustc`/Cargo local não foi possível resolver lockfile, auditar ou compilar com confiança.
- M0012-R2/R8 continuam PARTIALLY MITIGATED com residual; nenhuma mitigação creditada só por fonte upstream. R6 continua OPEN até CI validar handshake e evento. R5 revisão de licenças continua aberta.
- Estado M0012 **IN_PROGRESS / NOT_READY_FOR_DONE**. PR #32 Draft/open, não mesclada; `main` inalterada.


## 24. CI integrada #1741 e revalidação do Browser — 2026-12-28

- Branch `integration/M0012-browser-supply-chain`; HEAD `796b0715772c07461497fe0cd7f623f937e1fb29`; PR #32 Draft/open, sem merge.
- CI #1741: Windows x64 SUCCESS; RustSec/SBOM SUCCESS; Windows 11 GUI FAILURE no file chooser.
- Windows x64: 385 testes, Rustfmt, Clippy, Release, smoke toolchain e Ollama real /api/chat passaram.
- Supply chain: cargo audit --deny warnings passou; quatro SBOMs CycloneDX 1.6 validadas; paste e ttf-parser ausentes do lock/grafo. R5 continua OPEN por 25 ocorrências não-SPDX e quatro crates Capri sem declaração de licença.
- Windows 11: Runtime 159.0.4402.78; comando CDP válido não retornou erro, mas o evento real permaneceu legado (backendNodeId presente, type ausente); policy enabled=false; navegação não iniciada.
- Evidência: `07_STATE/EVIDENCE/M0012/CI-RUN-52352022681-2026-12-28.md`.
- A aceitação do comando isoladamente não basta; a prova exige evento real browser-process. R6 OPEN/BLOCKED; R5 OPEN; R2/R8 com residual; B-008 GATED. Main inalterada.


## 25. Atualização de evidências: DNS nativo, Browser e CI — 2026-12-30

- Branch documental de pesquisa: `research/M0012-app-owned-browser-cancel-proof`, HEAD `ad4318bfc894183a0bcf1119666e46cbf6ae3979`. Esta branch contém apenas evidência/documentação deste avanço; não substitui a branch integrada da PR #32.
- Auditoria aprofundada de `rama-dns 0.5.0`: https://github.com/lmacrifilho-prog/Capri/blob/research/M0012-app-owned-browser-cancel-proof/07_STATE/EVIDENCE/M0012/WINDOWS-DNS-RAMA-0.5.0-DEEP-AUDIT-2026-12-30.md.
- Resultado DNS: o upstream usa `DnsQueryEx` com callback e mantém request/result/cancel storage até a callback, mas não é apto para integração direta. A vaga de concorrência pertence ao future externo e é liberada quando o caller abandona o stream, antes de uma callback nativa atrasada; o parser acumula todos os registros em Vec antes do limite externo; o resolver envia nomes de uma etiqueta com DNS_QUERY_STANDARD e pode aplicar sufixos de pesquisa. R2/R8 não são promovidos. Uma PoC futura precisa manter a lease no estado nativo até callback final, limitar o RRset dentro do parser e forçar/restringir FQDN.
- A porta de cancelamento atual do DNS segue bloqueante em `ToSocketAddrs`, com deadline e gate global. Nenhuma dependência, FFI, manifest ou Cargo.lock foi alterado. A crate de infraestrutura mantém `#![forbid(unsafe_code)]`.
- Browser: o usuário pode encerrar uma sessão isolada fechando sua janela do sistema operacional; a janela finaliza WebView2, proxy e cleanup do perfil. O painel principal ainda não mantém um handle central de sessão nem oferece botão de parada/revogação centralizada. Não confundir ausência de gerenciador central com impossibilidade de encerramento manual.
- Browser FSA: Stable Evergreen conhecido segue em 159.0.4402.78; 160 estava em Preview, não deve ser tratado como runtime de produção. As execuções atuais em Canary/Dev são diagnósticas, não substituem a prova em Evergreen Stable.
- Execuções monitoradas na última consulta: Canary x64 `52853567798` QUEUED; Canary Win11 ARM64 `52853293665` QUEUED; Evergreen Stable 159 `52852566002` QUEUED; Dev 161 `52847356061` QUEUED; PR #32 integrated validation `52844690388` PENDING; feature graph `52844690363` QUEUED. Não reivindicar resultado para nenhuma delas.
- GitHub Status update 2026-12-30 22:56 UTC: incident "Run start delays for Actions runners" remains in Investigating / Actions Degraded Performance; mitigation is rolling out broadly and faster run starts are seen on pods where applied (official: https://www.githubstatus.com). This is service-level recovery only; Capri workflow runs last queried still had no status change since 22:31 UTC.
- PR #32 continua Draft/open, head `be55c661c60d0ded69924678f06a30c4f02e7be7`; `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`.
- R5: audit/SBOM de um run anterior passou, mas isso não fecha direitos/obrigações das 4 crates Capri sem metadados de licença. Nenhuma licença deve ser inferida. CR-0001 continua sem aprovação.
- **Conclusão:** M0012 continua `IN_PROGRESS / NOT_READY_FOR_DONE`. Não alterar requisito Must, não aceitar risco por inferência e não mesclar/fechar PR ou publicar release.

## 26. R5 — verificação de integridade do vendoring rav1e — 2026-12-30

- Backport de fonte: comparação integral de 10 arquivos Rust com `xiph/rav1e@v0.8.1`; após reverter somente `pastey::item!` para `paste::item!`, todos os dez arquivos ficam idênticos ao upstream. Foram confirmadas 32 substituições nos 10 arquivos. Os mesmos dez arquivos correspondem aos blobs do fork de referência no PR #3442, fechado sem merge.
- `LICENSE`, `README.md` e `build.rs` vendorizados são byte-idênticos à tag `v0.8.1`.
- **Defeito encontrado:** `vendor/rav1e/PATENTS` contém 14 caracteres U+FFFD em sete linhas (60, 63, 73, 82, 84, 101, 105) onde upstream tem aspas tipográficas. O arquivo não é byte-idêntico e não pode ser declarado como notice preservado. O texto separado do AOM Patent License 1.0 precisa ser restaurado da origem autoritativa e entregue em documentação/legal notices quando um AV1 Implementation for distribuído.
- A feature `ci-avif-encoder-smoke` ativa a cadeia opcional `image/avif` para teste de compilação; `image` permanece opcional no manifest de infraestrutura. Não foi demonstrado nesta revisão que a compilação padrão do produto distribui AV1.
- Evidência detalhada: https://github.com/lmacrifilho-prog/Capri/blob/research/M0012-app-owned-browser-cancel-proof/07_STATE/EVIDENCE/M0012/R5-RAV1E-PATENT-NOTICE-INTEGRITY-2026-12-30.md.
- Estado R5: **OPEN**. A correção do notice, prova de packaging e decisão de licença das quatro crates Capri continuam necessárias. A auditoria anterior não cobre automaticamente o grafo atualizado e as mudanças vendorizadas da PR #32.
- Nenhuma correção do arquivo vendorizado foi enviada nesta revisão, para não mover a branch integrada enquanto as execuções PR estão bloqueadas/em fila.


## 27. R2/R8 — verificação de limite DNS entre subsistemas — 2026-12-30

- A revisão estática encontrou dois semáforos independentes: um `OnceLock<Arc<Semaphore>>` no módulo `mcp_streamable_http.rs` (capacidade 1) e outro em `browser_network_proxy.rs` (capacidade 1). Os permits ficam retidos dentro do respectivo `spawn_blocking` até o resolver do SO retornar.
- Portanto, cada fluxo impede acumular workers abandonados dentro do próprio módulo, mas a aplicação pode ter **até dois workers DNS bloqueantes simultâneos**, um MCP e um Browser. O limite “uma vaga global” citado em registros anteriores estava incorreto.
- Os testes cobrem o timeout/retention de cada gate separadamente; não existe teste cruzado saturando MCP e Browser em conjunto.
- Evidência: https://github.com/lmacrifilho-prog/Capri/blob/research/M0012-app-owned-browser-cancel-proof/07_STATE/EVIDENCE/M0012/WINDOWS-DNS-CROSS-SUBSYSTEM-GATE-AUDIT-2026-12-30.md.
- A correção necessária é centralizar/injetar o mesmo `Arc<Semaphore>` na composição de infraestrutura, mantê-lo no closure bloqueante e criar teste de saturação cruzada em ambos os sentidos, incluindo timeout. Não aumentar capacidade nem liberar permit ao timeout.
- R2/R8 permanecem **PARTIALLY MITIGATED — RESIDUAL**. O pinning/validação de IP permanece; o limite global de worker não está satisfeito. Nenhum código foi alterado neste achado.


## 28. Matriz real de runtime FSA e compatibilidade — 2026-12-30

- Canary Preview 162.0.4496.0 foi aprovado como diagnóstico em x64 (run `52853567798`, job `163617030125`, artefato `18286872892`) e ARM64 nativo (run `52853293665`, job `163616129200`, artefato `18288215186`). Os três pickers emitiram evento browser-process com `mode=selectSingle` e tipo correto (`openFile`, `saveFile`, `directory`); todas as Promises rejeitaram `AbortError`; observador read-only sem policy própria; perfil isolado removido; processo terminou limpo.
- Dev Preview 161.0.4465.0 ARM64 (run `52847356061`) aceitou o modo `cancel` e emitiu um evento de capability `openFile`, mas no probe FSA o evento veio sem campo `type`. O assert falhou fechado; Dev 161 não é PASS.
- Evergreen Stable 159.0.4402.78 (run integrado PR #32 `52844690388`, job `163586881665`) passou pelos smoke tests não-Browser, mas o Browser reportou `enabled=false` e recusou continuar. Não houve fallback inseguro. A execução Stable dedicada `52852566002` falhou no `cargo fmt --check` antes de iniciar WebView2, portanto não conta como teste FSA.
- Microsoft lista 159.0.4402.78 como Stable atual em 21/12/2026; Stable 160 estava planejado para 07/01/2027 e Stable 162 para 04/02/2027. Portanto, o PASS de Canary 162 não pode ser promovido para Stable em 30/12/2026.
- Matriz e evidências: https://github.com/lmacrifilho-prog/Capri/blob/research/M0012-app-owned-browser-cancel-proof/07_STATE/EVIDENCE/M0012/BROWSER-FSA-RUNTIME-COMPATIBILITY-MATRIX-2026-12-30.md.
- R6/FR-014 continua **OPEN / Must / BLOCKING** até prova equivalente no Evergreen Stable de produção ou decisão formal válida que preserve o requisito Must para uma missão futura. Não desativar gate nem aceitar modo legado.

## 29. R5 — resultado de correção experimental de RustSec zbus — 2026-12-30

- CI integrado da PR #32 (`52844690388`, job `163586881331`) gerou SBOMs CycloneDX 1.6 (456 + 58 + 59 + 154 = 727 componentes), mas `cargo audit --deny warnings` falhou por `RUSTSEC-2026-0740` em `zbus 6.9.0` (CVSS 5.5, publicado 29/12/2026).
- A árvore reversa confirma a origem Linux do GPUI: `zbus` ← `ashpd`/`notify-rust`/`oo7` ← `gpui_platform_linux`; `cargo tree --target x86_64-pc-windows-msvc --invert zbus` produziu árvore vazia. O pacote é do grafo Linux no lockfile, não do caminho de execução Windows.
- Teste isolado run `52864356034`, commit `725fee1badf4aa39eac2f7f766d561569f5a66f8`, executou `cargo update --package zbus --precise 6.11.1`, subiu `zbus 6.9.0 -> 6.11.1`, `zbus_macros 6.9.0 -> 6.11.1`, `zbus_utils 6.2.0 -> 6.2.2`, `zocket 0.2.1 -> 0.3.0`, `zoter 0.3.0 -> 0.3.1`, `zruntime 0.2.5 -> 0.3.1`; `cargo audit --file Cargo.lock --deny warnings` terminou SUCCESS sem advisories. Artefato `18288745685`, SHA-256 `b0a8bdd876936806ee1af908dd4cf7dcf71305cafa5b4e51d9e574f4778cf488`.
- Isto é uma prova de atualização possível, ainda não uma correção aplicada no branch da PR #32. O lock da PR permanece em `zbus 6.9.0`; R5 continua OPEN. A atualização final deve passar audit, SBOM, x64/ARM64 build e review do grafo/atribuições de licença.
- O aviso RustSec não deve ser suprimido. A atualização de lockfile é a solução proposta.


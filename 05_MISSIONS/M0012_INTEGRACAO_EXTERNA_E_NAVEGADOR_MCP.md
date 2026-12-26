# M0012 — Integração externa, navegador e MCP

**Fase:** P03  
**Ordem:** 11  
**Estado inicial:** `BLOCKED`  
**Estado atual:** `IN_PROGRESS / NOT_READY_FOR_DONE` — slice MCP com 7/7 AC PASS apenas no escopo delimitado. Browser permanece parcial: CI #1650/PR #26 comprovou janela WebView2 independente, navegação inicial, captura, fechamento e DACL protegida do perfil retido em Windows 11 ARM64 host/x64 target. Ainda faltam DNS pinning/rebinding de sub-recursos, cleanup físico/crash recovery e validação Browser em Win10 22H2. PR #24/CI #1651 valida teste GPUI após reposicionar o painel; R5 RustSec segue FAIL. CR-0001 continua pendente; FR-014 segue Must.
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

## 22. Revisão parcial do Browser e validação pendente — 2026-12-26

- A revisão estática de `07_STATE/EVIDENCE/M0012/BROWSER-IMPLEMENTATION-REVIEW-2026-12-26.md` identifica no HEAD `e38b119ac9c9248cdc040594e0d8169dd34b9dac` uma implementação parcial: port Application, ação explícita na UI, adapter WebView2, diretório novo com ACL privada e modo privado, negação de popups/downloads/permissões e policy de navegação HTTPS.
- Essa inspeção corrige descrições antigas de “nenhum código Browser”, mas não promove FR-014 ou ACs de Browser para PASS. O filtro de sub-recursos não resolve DNS nem fixa IPs no socket; DNS rebinding permanece risco aberto. A CI #1650 abriu a janela WebView2 separada e comprovou navegação/captura/fechamento em Windows 11 ARM64 host/x64 target; o perfil ficou retido por arquivos bloqueados, mas ACL foi verificada. Cleanup físico, crash recovery, Win10 22H2 e DNS continuam NOT_VERIFIED.
- PR #23: fallback do SHA-512 WebView2 com metadados do NuGet oficial, hash/size/arquitetura/Authenticode fail-closed e filtro de CI para PRs empilhadas sobre `fix/**`. HEAD `8f8e3a524a1a65837e7071d89f7ff049c0308320`; CI #1634/run `51937057660` em execução na última consulta.
- PR #24: teste GPUI Windows para comprovar que renderização, endereço vazio e whitespace não iniciam; clique explícito com HTTPS aparada em uma chamada ao port recorder. Não abre browser real. HEAD `095816de4d75b16507a04e83c3e935bd91841bc1`; CI #1637/run `51937298104`: job RustSec/SBOM FAIL pelos mesmos dois advisories; quatro SBOMs geradas (artifact `17908242046`). Jobs Windows ainda estavam em execução na última consulta. CI #1636 falhou antes de compilar/executar testes por Rustfmt; estilo corrigido no HEAD atual.
- Ambas as PRs estão Draft e abertas; nenhuma foi mesclada. `main` continua em `4940282a88f95b113654cf379df26d96cdd484f2`.
- M0012 permanece `IN_PROGRESS / NOT_READY_FOR_DONE`. CR-0001 segue pendente; R5 e R2/R8 continuam bloqueios; B-008 GATED. Não habilitar execução MCP remota, OAuth, STDIO, browser pessoal ou grants Sensitive/Destructive.

## Estado atualizado das PRs e CI — 2026-12-26

| PR | Branch | HEAD | Base | Estado |
|---|---|---|---|---|
| #22 | mission/M0012-capability-negotiation | e38b119ac9c9248cdc040594e0d8169dd34b9dac | branch M0012 anterior | Draft/open |
| #23 | fix/M0012-webview2-package-hash | 228b95695a488d9967de312311a25ff2c0ecb857 | mission/M0012-discovery-integration | Draft/open, mergeable |
| #24 | test/M0012-browser-ui-explicit-launch | f6964aefed04d463d886ea8eee9d889bf595e509 | mission/M0012-discovery-integration | Draft/open, mergeable |
| #25 | docs/M0012-browser-implementation-audit | 8cee03fdc8d89ce4621150aa65f37d15bca51932 | mission/M0012-discovery-integration | Draft/open, mergeable |
| #26 | test/M0012-browser-runtime-smoke | b19195f0dbb73da4ed48fce91b698b3f67dfc57b | fix/M0012-webview2-package-hash | Draft/open, mergeable |

A branch main permanece em SHA 4940282a88f95b113654cf379df26d96cdd484f2. Não houve merge, fechamento ou mudança de Draft para Ready.

### Novas validações

- **#1638 / run 51937937750**, PR #23, HEAD 228b95695a488d9967de312311a25ff2c0ecb857: RustSec/SBOM FAIL pelos advisories paste 1.0.15 e ttf-parser 0.25.1; jobs Windows x64 e Windows 11 ARM64/target x64 ainda in_progress.
- **#1644 / run 51939185954**, PR #24, HEAD f6964aefed04d463d886ea8eee9d889bf595e509: jobs Windows x64, Windows 11 GUI ARM64/target x64 e RustSec/SBOM in_progress na última consulta. O teste UI agora usa viewport normal 1600x1800 e content_scroll.scroll_to_bottom() antes de exigir o painel e o botão Browser.
- **#1643 / run 51938790851**, PR #26, HEAD b19195f0dbb73da4ed48fce91b698b3f67dfc57b: RustSec/SBOM FAIL pelos advisories conhecidos; jobs Windows x64 e GUI ARM64/target x64 in_progress na última consulta. O job GUI precisa executar -BrowserSession, capturar a janela WebView2 isolada, fechá-la e validar remoção ou DACL protegida do perfil.
- A saída de logs de jobs ainda in_progress pode não estar disponível. Não inferir sucesso por ausência de log nem de status final.

### Escopo da PR #26

A feature ci-browser-session-smoke e variável CAPRI_CI_BROWSER_SESSION_SMOKE fazem o composition root solicitar a abertura de uma sessão https://example.com/ somente no build/runner CI. O script identifica o HWND pelo título “Capri — Navegador isolado” e pelo PID, captura essa janela separadamente, envia WM_CLOSE, verifica que a janela principal continua ativa e aguarda cleanup do diretório Session-*. Se persistir, só aceita DACL protegida com usuário atual, SYSTEM e Administrators; não remove manualmente nem amplia permissões.

Esse smoke não valida DNS pinning/rebinding, conteúdo da página, autenticação, cookies nem crash recovery. A PR #24 continua responsável pelo teste UI→Application via recorder. FR-014 e Browser continuam sem PASS até resolver residual DNS e concluir os testes runtime.



## Snapshot live — 2026-12-26 — PRs #23–#26

Estado consultado no GitHub:
- PR #23 Draft/open, base `mission/M0012-discovery-integration`, HEAD `228b95695a488d9967de312311a25ff2c0ecb857`, mergeable. CI #1638 / run `51937937750`: **Windows x64 SUCCESS; Windows 11 ARM64 host / x64 target SUCCESS; RustSec/SBOM FAIL**. Os dois jobs Windows completaram. O log ARM64 confirma SHA-512 por metadados NuGet oficiais e DLL WebView2 x64 preparada com validação PE/Authenticode. Smoke da janela principal terminou ExitCode 0. O gate total permanece vermelho por RustSec.
- PR #24 Draft/open, base M0012, HEAD `bdd3b3d71c5d55afc0e8d783d0c4f3f394b6c1dc`, mergeable. CI #1649 / run `51939990235` estava `in_progress`; audit R5 já falhou pelos advisories, e os dois jobs Windows ainda estavam ativos. O teste GPUI foi atualizado para fazer primeiro draw, scroll-to-bottom, segundo draw e então conferir painel/botão Browser. A falha #1644 (viewport/scroll sem primeiro layout) permanece no histórico, não como resultado do HEAD atual.
- PR #25 Draft/open, base M0012, HEAD documental `ce5e18eacadea30c329bb93f20d53d939812b6cc`, mergeable. Contém revisão estática, correções factuais, handoff e prompt de continuidade; continua apenas documental.
- PR #26 Draft/open, base `fix/M0012-webview2-package-hash`, HEAD `a696003658b1f41965212eb8ec06bd5d0899ee53`, mergeable. CI #1650 / run `51940109284` estava `in_progress`; RustSec/SBOM já falhou e os dois jobs Windows estavam ativos. O fixture exige janela WebView2 separada, NavigationCompleted success, origem HTTPS example.com/, título Example Domain, captura, WM_CLOSE sem encerrar janela principal e cleanup ou DACL protegida de perfil.
- Main SHA `4940282a88f95b113654cf379df26d96cdd484f2`; nenhuma PR foi mesclada/fechada ou marcada Ready.

### Gate de dependências R5

O audit global continua bloqueado por RUSTSEC-2024-0436 (`paste 1.0.15`, unmaintained) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`, unmaintained). O lockfile associa `paste` ao grafo AVIF `rav1e`/imagem; `ttf-parser` está no grafo de renderização/fontes GPUI e outros renderizadores. Nenhuma allowlist, waiver ou redução de `--deny warnings` foi feita. Sem correção upstream compatível ou decisão humana formal, R5 permanece OPEN.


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



## Atualização posterior — 2026-12-26 — Browser runtime #1650 e correção do teste UI

### PR #26 — evidência runtime confirmada

CI #1650 / run `51940109284`, HEAD `a696003658b1f41965212eb8ec06bd5d0899ee53`:
- Job Windows 11 ARM64 host / x64 target: **SUCCESS**.
- Job Windows x64 MSVC: **SUCCESS**.
- Log: `PASS: WebView2 NavigationCompleted success; source=https://example.com/; title=Example Domain.`
- Captura separada da janela Browser produzida.
- WM_CLOSE fechou a janela Browser; processo principal saiu com ExitCode=0.
- O perfil permaneceu no disco após o fechamento; script validou DACL protegida com apenas usuário atual, SYSTEM e Administrators. Isso comprova ACL segura, não cleanup efetivo.
- Artifact GUI: https://github.com/lmacrifilho-prog/Capri/actions/runs/51940109284/artifacts/17909895653
- RustSec/SBOM permanece FAIL; quatro SBOMs CycloneDX foram geradas e publicadas.

### PR #24 — correção do teste GPUI

- CI #1644 e #1649 falharam na asserção de que `mcp-isolated-browser-panel` estava montado; o teste tentava trocar de rota depois do primeiro render e depender de scroll/layout.
- O teste agora inicializa `CapriRootView` diretamente em `AppRoute::McpServers`, desenha a árvore inicial e testa o contrato de lançamento explícito, sem pretender validar navegação lateral.
- HEAD atual: `013149aa5155f1aca53082c187e24be0d3efd3be`.
- CI #1659 / run `51967334595` foi criada para esse HEAD e estava queued na última consulta. Não declarar PASS até concluir os jobs Windows e inspecionar o teste específico.

### Segurança e governança

- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- PRs #23–#26 continuam Draft; nenhuma mesclagem/Ready foi feita.
- PR #26 comprova navegação top-level em runner, mas não DNS pinning/rebinding de sub-recursos, redirects adversariais, autenticação ou crash recovery.
- R5 continua bloqueado por RUSTSEC-2024-0436 (`paste 1.0.15`) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`); não criar allowlist/waiver nem enfraquecer audit.
- FR-014 e Browser não podem ser promovidos a PASS global antes da resolução do DNS residual e dos critérios de lifecycle/segurança.


## Snapshot live — UI PASS ARM64, release fork exata e teste cross-origin — 2026-12-26

- **PR #24** Draft/open, HEAD `013149aa5155f1aca53082c187e24be0d3efd3be`, base `mission/M0012-discovery-integration`. CI #1659 / run `51967334595`: GUI Windows 11 ARM64 host/x64 target **SUCCESS**. Logs confirm `147 passed` Application tests and `34 passed` GPUI tests; o teste `browser_launch_requires_explicit_click_and_delegates_typed_https_url` passou. Artifact GUI #17919577207, 28 arquivos, SHA-256 `da9221192f04e9dea0f351c89440d5afb81e055fa5d96d486fa0af48b85ba761`. Job Windows x64 ainda `in_progress`; RustSec/SBOM FAIL pelos dois advisories.
- **PR #27** Draft/open, HEAD `f729cfaac9ac5fce18e87d1cd57e2755efd3b9c7`, base `fix/M0012-webview2-package-hash`. O fork foi substituído pela fonte exata do pacote publicado `windows-webview 0.101.0`, upstream commit `ac9f713f12ba61f08ad93636c7b5d602988b8320` (VCS metadata .cargo_vcs_info.json). Só `protocol.rs` altera comportamento: exige `ICoreWebView2_22` e source kinds ALL + resource context ALL; QueryInterface failure não cai no filtro legado. CI #1663 / run `51968279917`: RustSec/SBOM FAIL; jobs Windows x64 e GUI ARM64/x64 ainda `in_progress` na última consulta. Não existe PASS do wrapper até as duas compilações encerrarem.
- **PR #28** Draft/open, HEAD `6fa7eae51715bc970d59be33dc729124389159d3`, base `fix/M0012-webview2-source-kind-fail-closed`. CI #1664 / run `51968734796` estava em progresso. O fixture injeta iframe para `https://example.org/` depois da navegação inicial `example.com`; o handler aplica BrowserNavigationPolicy, registra marcador local e responde HTML estático. PowerShell exige a URI exata, provando que a requisição cross-origin alcançou o callback sem ir à rede externa.
- **PR #26** permanece Draft/open, HEAD `a696003658b1f41965212eb8ec06bd5d0899ee53`; CI #1650 já passou os dois jobs Windows e comprovou navegação top-level, captura e fechamento. O perfil foi retido com DACL protegida.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; nenhuma PR foi mesclada ou marcada Ready.
- Browser ainda não fecha FR-014: o novo teste #28 cobrirá iframe cross-origin se passar, mas workers, DNS pinning/rebinding, host x64 Browser, Windows 10 22H2, cleanup físico e crash recovery continuam sem prova. R5 permanece aberto por paste/ttf-parser.


## Atualização live — UI PASS, source-kind fail-closed e fixture cross-origin — 2026-12-26

- **PR #24 / CI #1659** — HEAD `013149aa5155f1aca53082c187e24be0d3efd3be`: Windows x64 PASS; Windows 11 ARM64 host/x64 target PASS; teste `browser_launch_requires_explicit_click_and_delegates_typed_https_url` PASS. GUI runner: 147 testes Application e 34 GPUI aprovados. Artifact `17919577207`, 28 arquivos, SHA-256 `da9221192f04e9dea0f351c89440d5afb81e055fa5d96d486fa0af48b85ba761`. RustSec/SBOM FAIL apenas pelos advisories transitivos; PR permanece Draft.
- **PR #27 / CI #1663** — HEAD anterior `f729cfaac9ac5fce18e87d1cd57e2755efd3b9c7`: GUI Windows 11 ARM64 host/x64 target SUCCESS com build release e smoke da janela principal; o job x64 foi cancelado por um novo commit que remove warnings redundantes. O log mostrou que o wrapper compilou e a API source-kind-aware passou no GUI runner. HEAD atual `63cd645091e7848cf8b0f21d3bab06b55b951f7a` remove dois blocos unsafe redundantes no cast COM; CI #1665 / run `51969538585` está ativa nos dois jobs Windows e RustSec.
- **PR #28 / CI #1664** — HEAD `6fa7eae51715bc970d59be33dc729124389159d3`, base #27: fixture injeta iframe cross-origin para `https://example.org/`, marca localmente o evento source-aware e responde HTML estático, sem rede externa. O PowerShell exige a URI exata no marcador. CI #1664 / run `51968734796` estava em andamento nos jobs Windows; RustSec/SBOM já havia falhado pelos advisories conhecidos.
- **Fonte do fork #27:** pacote publicado `windows-webview 0.101.0`, VCS commit `ac9f713f12ba61f08ad93636c7b5d602988b8320`; somente o helper de registro do filtro em `protocol.rs` é alterado para exigir `ICoreWebView2_22` sem fallback legado. A primeira tentativa com master posterior foi descartada por incompatibilidade de macros; não é a base atual.
- **Segurança ainda aberta:** o fixture #28 prova somente iframe cross-origin. Service workers/shared workers continuam por testar. DNS rebinding/TOCTOU e pinning ao socket não foram implementados. Runtime smoke #1650 mantém prova top-level e lifecycle em Windows 11 ARM64/x64, mas perfil físico ficou retido com DACL protegida. Win10 22H2, host x64 Browser, crash recovery e cleanup físico seguem pendentes.
- **R5:** cargo audit continua FAIL por RUSTSEC-2024-0436 (paste 1.0.15) e RUSTSEC-2026-0192 (ttf-parser 0.25.1). Nenhuma allowlist/waiver ou relaxamento do gate.
- Todas as PRs #22–#28 permanecem Draft/open. Main continua `4940282a88f95b113654cf379df26d96cdd484f2`. M0012 segue `IN_PROGRESS / NOT_READY_FOR_DONE` e FR-014 continua Must.


## Atualização de execução e lifecycle — 2026-12-26

- **PR #24 / CI #1659 / run 51967334595:** encerrada. Windows x64 MSVC e Windows 11 ARM64 host / x64 target **SUCCESS**. O teste `browser_launch_requires_explicit_click_and_delegates_typed_https_url` passou; o runner GUI registrou 147 testes Application e 34 GPUI aprovados. O único job vermelho foi RustSec/SBOM, pelos dois advisories listados abaixo. PR permanece Draft.
- **PR #27 / CI #1665 / run 51969538585:** Windows x64 e GUI ARM64 host / x64 target **SUCCESS**; RustSec/SBOM falhou apenas no passo de audit. A alteração exige `ICoreWebView2_22` e mantém o filtro source-kind-aware sem fallback legado.
- **PR #28 / CI #1664 / run 51968734796:** Windows x64 e GUI ARM64 host / x64 target **SUCCESS**; RustSec/SBOM falhou apenas no audit. O smoke confirma que o iframe cross-origin `https://example.org/` alcança o callback source-aware e recebe resposta HTML local; não prova DNS pinning, service workers ou shared workers.
- **PR #23 / branch `fix/M0012-webview2-package-hash`:** HEAD atualizado para `e712ae532254444bdf27a891104f3e1e574035d7`. Adicionada limpeza de perfil WebView2 com até nove tentativas, intervalo de 250 ms, somente para os erros Win32 32/33 (sharing/lock violation); NotFound é idempotente. Erros de ACL/permissão não são repetidos, a DACL não é alterada e o fallback mantém o diretório protegido em caso de falha. Incluídos testes unitários para retry transitório e falha imediata de permissão.
- **Validação da limpeza:** CI #1666 / run 51988170787 falhou apenas porque `cargo fmt --check` apontou uma linha em branco adicional; isso foi corrigido no commit `e712ae5`. CI #1667 / run 51988312526 foi disparada no HEAD corrigido e está **IN_PROGRESS** nos dois jobs Windows e no audit RustSec/SBOM. Não declarar PASS antes do encerramento.
- **PR #26 / CI #1650 / run 51940109284:** smoke de runtime WebView2 segue comprovado para navegação top-level em `https://example.com/`, título `Example Domain`, captura da janela isolada e WM_CLOSE sem encerrar a janela principal. O perfil ficou retido com DACL protegida; o novo helper de retry ainda precisa de comprovação no smoke Browser real. PR permanece Draft.
- **R5 / dependências:** `ttf-parser 0.25.1` é alcançado pelo GPUI 0.3.0 e o advisory RUSTSEC-2026-0192 não lista versão corrigida; `paste 1.0.15` aparece por uma cadeia opcional de AVIF (`image → ravif → rav1e`) e não aparece no grafo de dependências normal/build Windows x64 verificado, embora continue no lockfile auditado. O cargo-audit continua com `--deny warnings`; não adicionar waiver, allowlist ou exclusão artificial. Tratar remoções/upgrades somente com substituição compatível e validação completa.
- **Estado de fechamento:** M0012 continua `IN_PROGRESS / NOT_READY_FOR_DONE`; FR-014 permanece Must e Browser permanece parcial. DNS rebinding/TOCTOU e pinning ao socket, redirects adversariais, workers, crash recovery, cleanup físico no Browser runtime e cobertura adicional de plataformas ainda não estão comprovados. CR-0001 continua DRAFT — AWAITING HUMAN DECISION.
- **Governança:** todas as PRs continuam Draft/open; nenhuma mesclagem foi feita. `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`.


## Atualização de continuidade — 2026-12-26 (18:28 UTC)

- **PR #23 / CI #1668 / run 51988850828:** HEAD `a2432abe8d40a36840a37d5da512141892ced9f0`. O cleanup usa retry limitado para Win32 32/33, NotFound idempotente e falha imediata em ACL/permissão. A etapa RustSec terminou FAIL apenas no audit; SBOM foi gerada, validada e enviada. Os dois jobs Windows permanecem IN_PROGRESS na etapa de validação/build. O HEAD precisa completar Windows x64 e ARM64 host/x64 target antes de ser considerado validado.
- **PR #26 — Browser runtime smoke:** HEAD atualizado a `0764f0ab7f9dd1b0ded4cb51d3af4514d4e92a2c` com o mesmo helper e os testes unitários, preservando a instrumentação BrowserSession. Nenhuma nova execução CI foi associada ao SHA nas consultas; portanto a remoção física do perfil WebView2 ainda não foi comprovada neste HEAD. CI #1650 do HEAD anterior segue evidência válida de navegação top-level, screenshot, WM_CLOSE e DACL restrita, mas o perfil persistiu.
- **PR #29 / CI #1670 / run 51989459600:** HEAD atual `f78ea94416e82401c031d58ff809e10547f404aa`. A primeira tentativa #1669 foi cancelada quando o commit seguinte corrigiu uma divergência de Rustfmt; o HEAD anterior não chegou aos testes funcionais. A execução #1670 está IN_PROGRESS nos dois jobs Windows e no audit. O incremento rejeita literais IPv6 de transição/especiais (IPv4-compatible, 6to4, Teredo/protocol-assignment, NAT64, site-local, discard-only e documentação), e adiciona vetores negativos/positivos; **não resolve DNS nem fixa IP no socket**.
- **R5:** o audit no #1668 permanece vermelho por RUSTSEC-2024-0436 (`paste 1.0.15`) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`). Os avisos são de crates não mantidos, sem versões corrigidas indicadas; `ttf-parser` é dependência ativa via GPUI, enquanto `paste` está no lockfile pela cadeia AVIF opcional e fora do grafo Windows x64 normal/build inspecionado. Manter `cargo audit --deny warnings`; sem waiver, allowlist ou ocultação.
- **Segurança Browser:** o gate DNS rebinding/TOCTOU com pinning ao socket permanece aberto; também pendem redirects adversariais, service/shared workers, crash recovery, cobertura de Win10 22H2/host x64 Browser e cleanup real do perfil no BrowserSession após o novo helper.
- **Governança:** PRs #23–#29 permanecem Draft/open. Nenhum merge foi executado. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`. M0012 permanece `IN_PROGRESS / NOT_READY_FOR_DONE`; FR-014 continua Must; CR-0001 continua DRAFT — AWAITING HUMAN DECISION.


## Atualização pós-CI #1668 e #1670 — 2026-12-26

- **PR #23 / CI #1668 / run [51988850828](https://github.com/lmacrifilho-prog/Capri/actions/runs/51988850828):** HEAD `a2432abe8d40a36840a37d5da512141892ced9f0`. Windows x64 e Windows 11 ARM64 host / x64 target concluíram com SUCCESS. No job GUI, os testes `browser_webview::profile_cleanup_tests::does_not_retry_permission_errors` e `retries_transient_sharing_violations_until_profile_is_removed` passaram. O job RustSec/SBOM falhou apenas na etapa de auditoria; geração, validação e upload das SBOMs concluíram.
- **PR #29 / CI #1670 / run [51989459600](https://github.com/lmacrifilho-prog/Capri/actions/runs/51989459600):** HEAD `f78ea94416e82401c031d58ff809e10547f404aa`. Windows x64 e Windows 11 ARM64 host / x64 target concluíram com SUCCESS. Os logs dos dois jobs executaram os testes `browser_navigation_policy`, incluindo rejeição dos literais IPv6 especiais/de transição e aceitação dos IPv6 públicos de teste. RustSec/SBOM permaneceu como único job com conclusão failure.
- **PR #26:** HEAD atualizado para `c6626b5d5a3589a2a49e63ee3f681e2ffdbc5bde`, acrescentando testes de diretório ausente idempotente e limite máximo de nove tentativas para lock persistente. Não há run de CI associada a esse SHA. A CI #1650 continua evidência válida somente para o HEAD anterior: navegação top-level, captura, WM_CLOSE e DACL protegida; o perfil permaneceu no disco. Cleanup físico no novo HEAD continua NOT_VERIFIED.
- **R5 — revisão upstream:** RustSec continua sem versões corrigidas para `paste` e `ttf-parser`. Para `paste`, `pastey 0.2.3` declara substituição drop-in e `macro_paste 1.1.34` também se apresenta como alternativa mantida; ambas permanecem candidatas a teste isolado de compatibilidade, sem patch/override aplicado. O GPUI publicado `0.3.0` ainda depende de `ttf-parser ^0.25`; `skrifa` é uma migração de parser/font stack, não substituição drop-in demonstrada. Não alterar o grafo sem prova funcional e revisão de licenças.
- **Estado da missão:** R5 continua OPEN; DNS rebinding/TOCTOU com pinning ao socket, redirects adversariais, service/shared workers, crash recovery e matriz Windows pendem. FR-014 continua Must, CR-0001 aguarda decisão humana e M0012 permanece `IN_PROGRESS / NOT_READY_FOR_DONE`.

## Atualização operacional PR #26 — 2026-12-26 23:32 UTC

- A divergência da PR #26 foi reconciliada sem descartar histórico: commit de sincronização `f1991bc666c3a7368ba93c13626ea7961b5cda7f` tem como pais a base #23 (`a2432abe8d40a36840a37d5da512141892ced9f0`) e o antigo head #26 (`c6626b5d5a3589a2a49e63ee3f681e2ffdbc5bde`). O diff da base confirmou que os três commits pendentes alteravam somente o callback tipado no helper de cleanup, já presente na árvore #26. A PR voltou a `mergeable=true`, sem merge.
- CI #1671 / run `52025075462` cancelada após branch avançar; revelou falha exclusiva de `cargo fmt --check` no espaçamento de `browser_webview.rs`. Correção aplicada no commit `9f8459e94fa45f555020bca475be543b8880690b`.
- CI #1672 / run `52025228369` cancelada quando a branch avançou novamente. CI #1673 / run `52025293874` valida o HEAD atual `7beddce1045a92380130376fce5897b361d8ac50`; no último snapshot, os três jobs estavam em execução. Não declarar resultado antes da conclusão.
- A source-kind-aware fix da PR #27 continua Draft separada e não está incorporada na árvore #26. O Browser atual permanece parcial enquanto a integração/execução conjunta não for provada.
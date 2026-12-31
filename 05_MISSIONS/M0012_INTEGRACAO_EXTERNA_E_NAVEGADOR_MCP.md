# M0012 — Integração externa e MCP (slice controlado)

> **Estado vinculante — DEC-022 (2026-12-30): `DONE`, 7/7 PASS, escopo exclusivamente MCP (`FR-014-MCP`). M0012 não será reaberta.** Toda implementação, correção e validação de Browser pertence exclusivamente à M0017A; riscos R2/R5/R8 pertencem à auditoria M0017. Este aviso prevalece sobre registros históricos abaixo que descrevem o estado anterior à aprovação.


**Fase:** P03  
**Ordem:** 11  
**Estado atual:** `DONE` — escopo MCP exclusivamente, conforme CR-0001 aprovada pela DEC-022.  
**Critérios:** 7/7 PASS (`AC-M0012-01..07`) no slice MCP; não representam entrega Browser.  
**Dependências:** M0009, M0011 — DONE por evidência.  
**PR:** #32 permanece aberta/Draft, sujeita a revisão e autorização de merge independentes.  
**Regra de encerramento:** M0012 não será reaberta. Qualquer trabalho de Browser pertence a M0017A; auditoria de licenças e riscos DNS pertence a M0017.

## 1. Objetivo

Concluir o primeiro slice MCP controlado dentro de boundaries de confiança e autorização. A entrega Browser foi formalmente desmembrada e não faz parte do aceite desta missão.

## 2. Resultado esperado

Adapter MCP Streamable HTTP e registro controlado de servidores/serviços, com política, isolamento, revisão do catálogo e testes.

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

1. Confirmar requisitos e subset MCP da 1.0 conforme CR-0001/DEC-022.
2. Definir registro/identidade/versão/transporte/auth de cada servidor.
3. Enumerar tools/resources expostos e revisar schema/permissões.
4. Implementar cliente/adapter com timeout, TLS e tratamento de redirects.
5. Browser, perfil WebView2 e navegação não são entregáveis desta missão; ficam atribuídos à M0017A, com comportamento inativo/fail-closed até lá.
6. Prevenir exfiltração via prompt injection e output externo.
7. Implementar enable/disable/revoke de integração.
8. Testar servidor indisponível/malicioso e respostas inesperadas.

## 6. Limites e não objetivos

- Não implementar escopo pertencente a outra missão; especificamente, não ampliar M0012 para concluir Browser.
- Não alterar baseline, arquitetura, permissões ou dependências críticas sem registrar decisão/CR.
- A CR-0001/DEC-022 determina que M0012 nunca seja reaberta. Novas correções Browser, licenças ou DNS devem ocorrer nas missões M0017A/M0017, sem editar esta missão.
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

Por CR-0001/DEC-022, todos os sete critérios abaixo se aplicam exclusivamente ao slice MCP. O resultado Browser não está incluído e é rastreado separadamente por FR-014-BROWSER/M0017A.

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
- Riscos transferidos: Browser/R6 para M0017A; licenças internas/R5 e resolver DNS/R2/R8 para M0017. OAuth/bearer e execução remota permanecem fora do primeiro slice por DEC-020. Nenhuma transferência representa aceite.
- Decisões/CRs: DEC-020 mantida, sem ampliação de escopo de credenciais.
- Estado final: `DONE` limitado a FR-014-MCP, por CR-0001/DEC-022. Browser permanece pendente em M0017A; riscos R5/R2/R8 permanecem abertos para auditoria M0017.

## 12. Encerramento

Aplicar DoD ao escopo MCP, que está 7/7 PASS. Por DEC-022, o risco Browser/R6 e os riscos de supply chain/DNS foram formalmente transferidos para missões específicas, sem aceite: M0017A e M0017. Esta missão está DONE em seu escopo e não será reaberta. Atualizações futuras de Browser, R5 ou R2/R8 devem ocorrer exclusivamente nas missões responsáveis, sem editar esta ficha.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0012

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0009, M0011) estão `DONE` com evidências. Execute exclusivamente **M0012 — Integração externa e MCP (slice controlado)**. Não implemente nem amplie Browser nesta missão. M0012 está encerrada e não deve ser reaberta; Browser pertence a M0017A, licenças/DNS à auditoria M0017. Objetivo: concluir o slice MCP dentro de boundaries de confiança e autorização. Resultado esperado: Adapters e registro controlado de servidores/serviços, com política, isolamento e testes. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.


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


## Atualização factual — Canary 162 / CI #52383561174 (2026-12-28)

- Branch de pesquisa isolada: `research/M0012-webview2-mode-handshake`; commit validado `6426ced30758ae7819e60ce1625ca05a8f3cc01d`.
- Runner Windows Server 2022 x64: Rust 1.100.1, MSVC x64 e Microsoft Edge Canary / WebView2 Preview Runtime `162.0.4482.0` instalados; assinatura Authenticode Microsoft validada. `cargo fmt --check`, Clippy `-D warnings`, testes do workspace e build Release passaram.
- O diagnóstico foi simplificado: não usa mais handshake com parâmetro inválido; envia o comando real `Page.setInterceptFileChooserDialog {"enabled":true,"mode":"cancel"}` e aciona um `input[type=file]` sintético.
- Marcador de capability: `page-enable=accepted`, `mode-cancel=accepted`, `probe=triggered`. Isso prova somente aceitação do comando e disparo do probe, não a aplicação do modo.
- Evento observado: `{"backendNodeId":2,"frameId":"AFDE141D3B49CC34A54A4E2FADD611CA","mode":"selectSingle"}`. O evento não contém `type` nem `requestId`, e contém `backendNodeId`; portanto permanece renderer/legado e não prova interceptação browser-process.
- Policy marker: `enabled=false`; trigger: `triggered=true`. O harness falhou deliberadamente em `scripts/dev/test-window-lifecycle.ps1:542`, encerrou o processo e não iniciou navegação ao destino. O screenshot mostra a shell Capri; o proxy só registrou tráfego de configuração `config.edge.skype.com:443`.
- Artefato CI: [capri-browser-mode-handshake-canary162 #18087646814](https://github.com/lmacrifilho-prog/Capri/actions/runs/52383561174/artifacts/18087646814), SHA-256 `d5be5e57113d369c1b1c43d6d2b1a4197f7d9a97b1ab5b245aa9d3acfd12f44c`.
- Conclusão: R6/FR-014-BROWSER continua OPEN/BLOCKED. Não inferir que o runtime suporta o modo a partir da resposta vazia do comando. Não habilitar navegação nem relaxar as asserções.
- Escopo restante: mesmo uma futura prova browser-process para HTML `input[type=file]` não fechará FSA sem probes individuais de `showOpenFilePicker`, `showSaveFilePicker` e `showDirectoryPicker` em contexto seguro e com user gesture.
- O branch integrado e a PR #32 não receberam código experimental. PR #32 permanece Draft/open/não mesclada; `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`.

## Pesquisa DNS independente — estado de validação

- Branch: `research/M0012-dns-worker-bound`; código `b1728bfce958111599375fceb2043ca401586faa`; workflow dedicado acrescentado no commit `31bd78238628d3fa59d7686db24899c6a5aac2dc`.
- A alteração extrai o helper `run_bounded_dns_lookup` e acrescenta teste determinístico para verificar que um timeout do waiter não libera o único permit enquanto o worker `spawn_blocking` continua ativo; uma segunda resolução não inicia e a vaga só volta após o worker terminar.
- CI Windows x64 run `52384996971` estava em execução no último registro; não promover resultado nem reduzir R2/R8 até fmt/Clippy/test/build passarem e os testes serem inspecionados.
- O teste não afirma cancelamento do resolvedor do SO. O resolvedor atual continua sem cancelamento forçado; o objetivo é provar contenção de workers e evitar fan-out após timeout.


## Evidência nova — contenção DNS e validação complementar — 2026-12-29

- Evidência detalhada: `07_STATE/EVIDENCE/M0012/DNS-WORKER-BOUND-2026-12-29.md`.
- A pesquisa isolada DNS passou no Windows x64 (Rust 1.100.1/MSVC): fmt, Clippy `-D warnings`, testes workspace e Release build. O teste prova que o permit único permanece dentro do worker bloqueante após timeout, bloqueando o início de uma segunda resolução até o worker terminar.
- O mesmo helper foi extraído para o caminho integrado, sem mudar o contrato de deadline/permit, e o teste foi adicionado à branch `integration/M0012-browser-supply-chain` no commit `f41fdf669ec8fdd0480bdb1e4eec29b6e609cd49`. A CI integrada #52527529907 ainda estava em execução; a integração não recebe PASS até terminar.
- O diagnóstico de feature graph #52527530000 passou e não encontrou caminhos para `paste`, `ravif` ou `rav1e` no grafo efetivo analisado. Isso não substitui o audit global nem a decisão de licença dos quatro pacotes Capri.
- Limite preservado: o resolver do SO continua não cancelável à força. R2/R8 mantêm risco residual; nenhuma aceitação humana foi inferida. PR #32 permanece Draft; `main` permanece inalterada.


## Atualização técnica — Canary 162 e File System Access / 2026-12-29

- CI integrada PR #32 [#1752 / run 52528250615](https://github.com/lmacrifilho-prog/Capri/actions/runs/52528250615), HEAD `2e93fa2d64288d09b18619e9d6f66435f1926780`: Windows x64 PASS; RustSec/SBOM PASS; Windows 11 GUI FAIL no gate do seletor (`enabled=false`). Falha fechada.
- Pesquisa isolada `research/M0012-webview2-fsa-picker-probes`, commit `60187eb25013209d3009a6e4cf93458c119ce54a`, [CI #52565732733](https://github.com/lmacrifilho-prog/Capri/actions/runs/52565732733) SUCCESS em Windows Server 2022 x64 com Microsoft Edge/WebView2 Preview 162.0.4494.0.
- Evento browser-process real (`type=openFile`, sem `backendNodeId`/`requestId`); ownership de cancelamento verificado; os três FSA pickers foram acionados em origem segura com gesto de usuário e terminaram em `AbortError`. Proxy DNS-pinado, cleanup e encerramento passaram.
- Artifact #18165615174, SHA-256 `9847c4ccba083f1ed01ecca90c5a2c7ff74dd109e28d2708e4ea7c125094a953`; relatório `07_STATE/EVIDENCE/M0012/CI-RUN-52565732733-CANARY162-FSA-PICKERS-2026-12-29.md`.
- Limite: apenas Preview 162 / Windows Server 2022 x64. Não comprova Windows 11 ARM64/target x64 nem Evergreen/Stable de produção. R6/FR-014 Browser permanece OPEN/BLOCKED.
- Próxima etapa: repetir em workflow isolado Windows 11 ARM64 com WebView2 x64 Canary 162. Preservar inalterado o gate Evergreen e não liberar navegação quando a prova falhar.
- M0012 IN_PROGRESS; 7/7 AC PASS apenas no slice MCP. R5 OPEN; R2/R8 residual DNS; CR-0001 aguarda decisão humana; B-008 GATED; sem merge.

## 26. Matriz WebView2 e revalidação app-owned — 2026-12-30

A matriz de canais e os limites da prova estão registrados em 07_STATE/EVIDENCE/M0012/WEBVIEW2-RUNTIME-MATRIX-AND-FSA-EVIDENCE-2026-12-30.md. Stable Evergreen 159.0.4402.78 foi confirmado sem o parâmetro mode tanto em Windows 11 ARM64 host/target x64 quanto em Windows Server 2022 x64. Beta 160.0.4443.35 ARM64 também não anuncia mode. Dev 161.0.4465.0 e Canary 162.0.4494.0 anunciam mode=cancel; os primeiros probes FSA passaram, mas o harness também habilitava cancelamento em uma sessão externa. Por isso esses resultados não são tratados como prova final de propriedade da política pela Capri.

Foram iniciadas duas revalidações isoladas: CI #52841866580 para Stable cancel=true e as três APIs FSA; CI #52842141250 para Dev 161 com a Capri como único configurador de mode=cancel. Ambas estavam QUEUED na última consulta; não atribuir PASS nem alterar os critérios até a conclusão.

A CI integrada #52580734603, no HEAD 1bf1cec, passou Windows x64 e RustSec/SBOM, mas falhou no Browser smoke Windows 11 com Evergreen Stable 159 em enabled=false. A navegação permaneceu bloqueada. R6/FR-014-BROWSER continua OPEN / BLOCKED; PR #32 Draft, main inalterada.

O limite DNS MAX_DNS_ANSWERS=32 foi backportado à branch integrada no commit 1bf1cec após CI isolada #52578593773 passar fmt, Clippy, testes e Release. A alteração limita respostas DNS únicas antes de construir o cliente; não cancela ToSocketAddrs à força. R2/R8 permanecem com residual.


## 27. Atualização integrada — DNS compartilhado, Browser e supply chain / 2026-12-30

### 27.1 DNS compartilhado e testes

- HEAD de integração em validação: 64885e35dceb7f81f04e47c5d415131ff70b99a9; os commits DNS da branch trazem o mesmo shared_dns_resolution_gate() para MCP Streamable HTTP e Browser proxy. O singleton contém um permit por processo; o worker spawn_blocking mantém a permissão até a resolução nativa terminar, mesmo após timeout do waiter.
- Teste global mcp_and_browser_share_one_process_wide_dns_slot verifica que os dois consumidores compartilham a mesma instância e não iniciam duas resoluções simultâneas. O Browser também cobre resposta vazia, deduplicação/ordenação, aceitação de 32 respostas únicas e rejeição na 33ª. Nenhuma dependência nova foi adicionada.
- Feature graph #52870521647 SUCCESS. CI principal #52870521707 estava em execução na última consulta: Windows x64, Windows 11 GUI/Evergreen e RustSec/SBOM.
- R2/R8 seguem mitigados com residual: ToSocketAddrs não pode ser cancelado à força; um resolver preso retém o único slot; a aplicação do limite 32 ocorre na iteração dos endereços retornados pelo SO e não controla eventual alocação interna do resolver. Não promover para PASS.

### 27.2 Evidência WebView2 e investigação do modo legado

- CI #52853293665 SUCCESS em Windows 11 ARM64 nativo com WebView2 Canary/Preview 162.0.4496.0: Browser isolado, HTTPS CONNECT via proxy DNS-pinado, evento browser-process moderno, showOpenFilePicker, showSaveFilePicker e showDirectoryPicker cancelados com AbortError, cleanup e ExitCode 0. Evidência: 07_STATE/EVIDENCE/M0012/CI-RUN-52853293665-CANARY162-WINDOWS11-ARM64-2026-12-30.md, artifact #18288215186.
- Escopo limitado a Preview/Canary: não prova Evergreen/Stable. A tentativa #52852566002 instalou/verificou Stable 159.0.4402.78, mas parou em cargo fmt --check antes do probe funcional. O formato foi corrigido na branch isolada; revalidação #52870849641 em execução.
- A análise do Chromium upstream distingue o parâmetro legado cancel=true no InspectorPageAgent (renderer) do mode="cancel" no PageHandler (browser process). O schema Stable 159 observado não anuncia mode. Referências: [InspectorPageAgent](https://chromium.googlesource.com/chromium/src/+/main/third_party/blink/renderer/core/inspector/inspector_page_agent.cc), [PageHandler](https://chromium.googlesource.com/chromium/src/+/main/content/browser/devtools/protocol/page_handler.cc) e [Page.pdl](https://chromium.googlesource.com/chromium/src/+/main/third_party/blink/public/devtools_protocol/domains/Page.pdl). Esta análise orienta os testes; não substitui a prova do runtime específico. Não tratar o cancelamento legado como equivalente ao browser-process nem liberar navegação por fallback.
- R6/FR-014 Browser continuam OPEN/BLOCKED. Nenhum AC é promovido.

### 27.3 Supply chain — zbus

- A CI #52869045330 atualizou zbus e zbus_macros para 6.11.1; cargo audit --deny warnings passou e quatro SBOMs CycloneDX 1.6 foram validadas/publicadas no artifact #18290675358.
- A validação Windows x64 com o exato lockfile auditado e a compilação do smoke AVIF ainda estavam em execução. Não copiar/integrar Cargo.lock antes de esses gates passarem.
- R5 permanece OPEN: licenças dos quatro crates internos Capri não foram presumidas; decisão do titular continua necessária.

**Estado:** M0012 IN_PROGRESS / NOT_READY_FOR_DONE; PR #32 Draft/open; CR-0001 aguarda decisão humana; B-008 GATED; main inalterada. Nenhum risco/AC foi fechado artificialmente.


## 27.4 Supply chain — conclusão da remediação zbus / 2026-12-31

- Workflow [#52869045330](https://github.com/lmacrifilho-prog/Capri/actions/runs/52869045330) terminou SUCCESS em 3/3 jobs. O audit RustSec passou com `zbus`/`zbus_macros` 6.11.1; quatro SBOMs CycloneDX 1.6 passaram (456/58/59/154 componentes).
- O job Windows x64 passou fmt, Clippy, testes de workspace, build Release, 139 testes de infraestrutura, smoke real Ollama, lifecycle de janela e compilação do caminho AVIF `ci-avif-encoder-smoke`. Warnings deprecados em `vendor/rav1e` e warning de dependência opcional `image` foram observados, sem falha de build.
- Commit de origem [`5c7334c3`](https://github.com/lmacrifilho-prog/Capri/commit/5c7334c3bf31fd801bc8df414d7ea72be4b0c12c) altera somente `Cargo.lock`. Blob SHA `068c3f5d38cdfa1ea320cf9e70643ae2eb13d904`; `zbus` e `zbus_macros` agora 6.11.1.
- O conteúdo exato do blob validado foi aplicado à branch integrada pelo commit `40f2f04d7f76ec2473d2255af3e14bed7ef73257`; sem merge da branch de remediação, cujo restante está divergente.
- Evidência detalhada: `07_STATE/EVIDENCE/M0012/ZBUS-LOCKFILE-REMEDIATION-2026-12-31.md`.
- CI integrada sobre esse HEAD: [#52872680126](https://github.com/lmacrifilho-prog/Capri/actions/runs/52872680126), feature graph [#52872680241](https://github.com/lmacrifilho-prog/Capri/actions/runs/52872680241). Resultado ainda pendente no momento deste snapshot.
- R5 permanece OPEN: SBOM/audit de terceiros não decide licença dos quatro crates internos Capri. Não alterar Cargo.toml license fields sem decisão do titular.

## 27.5 Diagnóstico Evergreen Stable 159 — escopo real do teste

- Workflow isolado [#52870849641](https://github.com/lmacrifilho-prog/Capri/actions/runs/52870849641) instala e verifica Evergreen Stable 159.0.4402.78, compila Capri x64 e executa o harness com `Page.setInterceptFileChooserDialog { enabled=true, cancel=true }` configurado pela própria sessão CDP da Capri.
- A segunda sessão CDP é read-only: usa apenas `Page.enable(enableFileChooserOpenedEvent=true)` para receber eventos e não configura nem desativa a interceptação.
- O harness dispara HTML `input[type=file]` e, individualmente, `showOpenFilePicker`, `showSaveFilePicker`, `showDirectoryPicker` com `userGesture=true`. Para cada FSA picker exige evento com `frameId + mode=selectSingle`, sem `backendNodeId`, `requestId` ou `type`; exige Promise `AbortError` e mensagem exata `Intercepted by Page.setInterceptFileChooserDialog().`.
- No último estado observado, o job ainda estava em fmt/lint/test/build; o step funcional não começou. Não há resultado Stable funcional ainda.
- Mesmo um PASS deste diagnóstico prova cancelamento legado no renderer e nas APIs testadas, não equivalência a `mode=cancel` browser-process. R6/FR-014 não recebe PASS automático; qualquer aproveitamento requer análise de arquitetura/segurança e atualização do requisito/decisão aprovada.

## Encerramento imutável — DEC-022

M0012 está encerrada como DONE no escopo FR-014-MCP, com os sete ACs existentes em PASS. A missão não inclui Browser. **Não reabrir M0012 por qualquer motivo relacionado a Browser, licenças ou DNS.** O Browser será entregue por M0017A; os riscos de supply chain/licenciamento e DNS nativo serão auditados por M0017. Transferência de riscos não significa aceite. A PR #32 continua sujeita à revisão e aprovação de merge separadas; não há autorização de merge nem release nesta decisão.

# M0012 — Integração externa, navegador e MCP

**Fase:** P03  
**Ordem:** 11  
**Estado inicial:** `BLOCKED`  
**Estado atual:** `IN_PROGRESS` — core validado pela CI #1349 (2/2 SUCCESS); AC-M0012-05 e AC-M0012-06 = PASS (2/7); probe, descoberta de tools e revisão humana do catálogo em PRs empilhadas #17–#19, validação em andamento.  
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

- [ ] **AC-M0012-01:** Servidor externo não ganha acesso amplo por conexão.
  - Evidência: `07_STATE/EVIDENCE/M0012/AC-M0012-01.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0012-02:** Tools/resources são revisados e registrados antes de uso.
  - Evidência: `07_STATE/EVIDENCE/M0012/AC-M0012-02.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0012-03:** Auth/transport e secrets seguem policy.
  - Evidência: `07_STATE/EVIDENCE/M0012/AC-M0012-03.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0012-04:** Redirects, TLS e timeouts são tratados corretamente.
  - Evidência: `07_STATE/EVIDENCE/M0012/AC-M0012-04.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [x] **AC-M0012-05:** Conteúdo externo é tratado como dado não confiável — **PASS**, restrito à fronteira de catálogo/revisão.
  - Evidência: `07_STATE/EVIDENCE/M0012/AC-M0012-05.md`; CI PR #14 / run #1349, 2/2 SUCCESS.
  - Limite: descoberta MCP via rede e armazenamento real do inventário ainda aguardam CI na PR #18.
- [x] **AC-M0012-06:** Integração pode ser desativada/revogada — **PASS** (revogação terminal, invalidação de permissões pendentes, persistência SQLite e confirmação GPUI).
  - Evidência: `07_STATE/EVIDENCE/M0012/AC-M0012-06.md`; PR #16 / CI run #1407, 2/2 SUCCESS.
  - Limite: revalidação durante handshake remoto permanece no probe da PR #17, ainda pendente de CI.
- [ ] **AC-M0012-07:** Testes negativos cobrem injection, output grande, falha e auth expirada.
  - Evidência: `07_STATE/EVIDENCE/M0012/AC-M0012-07.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.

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

- Data/ambiente: pendente
- Repo/branch/commit: pendente
- Resumo: pendente
- Arquivos/artefatos alterados: pendente
- Validações executadas e resultados: pendente
- Critérios aprovados: 2/7
- Critérios reprovados: 0
- Critérios não verificados: 5
- Riscos residuais: pendente
- Decisões/CRs: pendente
- Estado final proposto: `IN_REVIEW` ou `BLOCKED`; `DONE` somente se DoD completo.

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


## Atualização operacional — AC-M0012-05 e CI do core (2026-12-24)

- **AC-M0012-05: PASS**, limitado ao tratamento de metadados remotos como dados inertes e à revisão humana vinculada à revisão/fingerprint. Evidência individual: `07_STATE/EVIDENCE/M0012/AC-M0012-05.md`.
- CI PR #14 / run #1349 (`51686290280`): **2/2 SUCCESS** — Windows x64 e Windows 11 ARM64. Formatação, Clippy `-D warnings`, testes do workspace, build Release, smoke Ollama real e ciclo de vida da janela passaram.
- A suíte inclui teste de prompt injection em descrição remota, schema fail-closed, fingerprint, invalidação por alteração de conteúdo e bloqueio de inventário/revisão após revogação.
- **Estado de aceitação: 1/7 PASS; 6 NOT_VERIFIED.** Não inferir que o sucesso do core prova a integração completa.
- PR #16 (tela de inventário/revogação), #17 (probe com handshake limitado e revalidação pós-handshake) e #18 (descoberta limitada de tools em `Pending`) permanecem Draft e empilhadas; nenhuma foi mesclada.
- Sem recursos/prompts remotos, sem `tools/call`, sem grants de execução, sem OAuth/credenciais e sem browser profile externo. B-008 permanece GATED; `main` inalterada.


## Atualização operacional — AC-M0012-06 (2026-12-25)

- **AC-M0012-06: PASS.** Evidência individual em `07_STATE/EVIDENCE/M0012/AC-M0012-06.md`.
- PR #16 / run #1407 (`51689471900`): **Windows x64 + Windows 11 ARM64 = 2/2 SUCCESS**. O teste GPUI de revogação por cliques reais, os testes de invalidação de permissões, revogação terminal no Domain e persistência SQLite passaram.
- Estado de aceitação: **2/7 PASS; 5 NOT_VERIFIED** (AC-05 e AC-06).
- PR #17 mantém probe MCP com handshake limitado e revalidação posterior; PR #18 mantém descoberta limitada em `Pending`; PR #19 acrescenta revisão humana visível. Permanecem Draft, sem merge.
- `main` segue inalterada; B-008 GATED; nenhum grant de execução remota foi emitido.

# M0009 — Registro e execução controlada de ferramentas

**Fase:** P03  
**Ordem:** 08  
**Estado atual:** `IN_PROGRESS` — iniciada em 2026-12-22 na branch `mission/M0009-controlled-tool-execution`, baseada no HEAD validado da M0008 (`33010bb3da264a47e8fe7f4fe561cd3f95c86992`). PR #7 (M0008) e PR #8 (M0009, empilhada sobre M0008) permanecem abertas/Draft e sem merge; `main` não foi alterada.  
**Dependências:** M0003, M0008  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Implementar contratos e pipeline de execução de tools com validação e policy autoritativa.

## 2. Resultado esperado

Registry, schemas, dispatcher, autorização, aprovação, timeout, cancelamento e audit.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: M0003, M0008.

## 5. Tarefas detalhadas

1. Definir manifesto tipado de tool e versionamento.
2. Implementar registry determinístico, descoberta e validação de nomes/IDs.
3. Validar schema de input/output e limitar payload.
4. Implementar Policy Engine com deny-by-default e níveis de risco.
5. Vincular approval a ação/alvo/parâmetros exatos e validade.
6. Implementar dispatcher com timeout/cancelamento/limites.
7. Sanitizar output e auditar operação.
8. Criar tools de demonstração seguras e testes adversariais.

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

- [ ] **AC-M0009-01:** Tool desconhecida/schema inválido é rejeitado antes de executar.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-01.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0009-02:** Nenhuma permissão implícita é concedida ao modelo/agent.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-02.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0009-03:** Ação sensível requer approval válido vinculado à operação.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-03.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0009-04:** Backend revalida permissão independentemente da UI.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-04.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0009-05:** Timeout, cancelamento e limites são aplicados.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-05.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0009-06:** Output inválido/excessivo é bloqueado ou truncado com status.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-06.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0009-07:** Audit event registra operação sem vazar secrets.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-07.md` ou referência equivalente.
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
| M0009-R1 | Premissa ou dependência técnica divergente do estado real | Pode invalidar implementação | Confirmar em fonte oficial e ambiente real antes da decisão | OPEN |
| M0009-R2 | Evidência incompleta | Falsa conclusão | Manter AC como `NOT_VERIFIED` até validação | OPEN |

## 11. Relatório de execução

### Progresso parcial — 2026-12-22

- Repo: `lmacrifilho-prog/Capri`.
- Branch: `mission/M0009-controlled-tool-execution`.
- PR #8: Draft, empilhada sobre `mission/M0008-conversation-context-history`; PR #7 continua Draft; nenhuma mesclada.
- HEAD registrado nesta evidência: `733a4f252cb101701ed15acc5d6b03e6a1dc14f1`; commits posteriores de documentação podem avançar o HEAD sem alterar o código descrito.
- `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`.
- Implementados contratos Domain, registry, policy deny-by-default, approval ledger de uso único, dispatcher, timeout/cancelamento/limite de workers, audit SQLite, ferramenta read-only `text-metrics` e ponto de composição `ApplicationRuntime::dispatch_tool`.
- Factory de infraestrutura para `text-metrics` criado; grant de `ReadConversation` permanece explícito. Adaptador de aprovação humana conectado à UI e bootstrap real desktop ainda pendentes.
- Evidência técnica: `07_STATE/EVIDENCE/M0009/PROGRESS-APPLICATION-PIPELINE-2026-12-22.md`.
- CI #542 falhou por dois erros de compilação (derive Debug conflitante e API atômica obsoleta); correções aplicadas em `11440f045789ad9f23a90cee67331fb6a5bd74a5`.
- CI #544 passou `cargo fmt --check`, iniciou Clippy e foi cancelada por push posterior antes de concluir. Runs #545 e #546 também canceladas por pushes posteriores. Ainda não existe validação completa não cancelada para o HEAD atual; GUI Windows 11 ainda sem evidência.
- Validações locais não executadas nesta sessão. Não afirmar fmt/Clippy/test/build PASS no HEAD atual.
- Critérios aprovados: 0/7.
- Critérios reprovados: 0.
- Critérios não verificados: 7.
- Estado proposto: `IN_PROGRESS`.

### Lacunas antes de encerrar

1. Obter CI completa e não cancelada no HEAD da PR #8; corrigir erros reais de Clippy, compilação e testes.
2. Implementar adaptador/broker de aprovação humana e fluxo de confirmação na UI; `ToolApprovalPort` é apenas o contrato nesta etapa.
3. Compor o factory de tool e sink SQLite no bootstrap real de Infrastructure/Desktop; testar invocação por `ApplicationRuntime`.
4. Validar persistência SQLite em arquivo, reopen e falhas; executar smoke GUI Windows 11 e revisar artefatos.
5. Criar evidência individual para cada AC. Não promover critérios com base apenas na existência de código/testes.

## 12. Encerramento

Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_LOG.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0009

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0003, M0008) estão `DONE` com evidências. Execute exclusivamente **M0009 — Registro e execução controlada de ferramentas**. Objetivo: Implementar contratos e pipeline de execução de tools com validação e policy autoritativa. Resultado esperado: Registry, schemas, dispatcher, autorização, aprovação, timeout, cancelamento e audit. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.

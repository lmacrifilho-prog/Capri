# M0009 — Registro e execução controlada de ferramentas

**Fase:** P03  
**Ordem:** 08  
**Estado atual:** `IN_PROGRESS` — iniciada em 2026-12-22 na branch `mission/M0009-controlled-tool-execution`, baseada no HEAD validado da M0008 (`33010bb3da264a47e8fe7f4fe561cd3f95c86992`). PR #7 permanece aberta/Draft e sem merge; `main` não foi alterada.  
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

### Abertura da missão — 2026-12-22

- Repo: `lmacrifilho-prog/Capri`.
- Branch: `mission/M0009-controlled-tool-execution`.
- Base: `33010bb3da264a47e8fe7f4fe561cd3f95c86992` (HEAD da PR #7; CI #50460977467 com 2/2 jobs SUCCESS).
- Dependências: M0003 e M0008 verificadas como DONE por evidência; M0008 7/7 AC PASS.
- Governança: PR #7 não mesclada; `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`. Nenhum merge/publicação autorizado nesta etapa.
- Inspeção inicial: arquitetura modular de quatro crates; Domain e Application sem dependências de UI/rede; Infrastructure contém adapters concretos. Ainda não há módulos de tools no domínio/aplicação.
- Plano inicial: definir contratos puros de manifesto/schema/risco/permission no Domain; implementar registry, policy, approval e dispatcher na Application; adapters e audit persistente somente após os contratos e limites estarem definidos. Manter deny-by-default e sem execução de shell arbitrário.
- Estado de código/testes: contratos iniciais de domínio implementados em `crates/capri-domain/src/tools.rs`, com testes unitários adicionados; runtime/dispatcher ainda não implementados. Todos os sete ACs permanecem `NOT_VERIFIED` até CI e evidência completa.

## Relatório de execução (preencher ao concluir)

- Data/ambiente: pendente
- Repo/branch/commit: pendente
- Resumo: pendente
- Arquivos/artefatos alterados: pendente
- Validações executadas e resultados: pendente
- Critérios aprovados: 0/7
- Critérios reprovados: 0
- Critérios não verificados: 7
- Riscos residuais: pendente
- Decisões/CRs: pendente
- Estado final proposto: `IN_REVIEW` ou `BLOCKED`; `DONE` somente se DoD completo.

## 12. Encerramento

Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_LOG.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0009

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0003, M0008) estão `DONE` com evidências. Execute exclusivamente **M0009 — Registro e execução controlada de ferramentas**. Objetivo: Implementar contratos e pipeline de execução de tools com validação e policy autoritativa. Resultado esperado: Registry, schemas, dispatcher, autorização, aprovação, timeout, cancelamento e audit. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.

# M0017 — Auditoria geral, segurança e testes de sistema

**Fase:** P06  
**Ordem:** 16  
**Estado inicial:** `BLOCKED`  
**Dependências:** M0012 (DONE, slice MCP), M0014, M0015, M0016, M0017A (DONE, Browser isolado)  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Validar Capri integrada contra requisitos, riscos, ameaças e cenários de uso da 1.0.

## 2. Resultado esperado

Relatório de QA/security, suites integradas, matriz de compatibilidade, riscos e decisão de release candidate.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: M0012 (somente FR-014-MCP), M0014, M0015, M0016 e M0017A (FR-014-BROWSER). M0012 é uma dependência encerrada; não reabrir.

## 5. Tarefas detalhadas

1. Revisar rastreabilidade completa e critérios de todos requisitos Must.
2. Executar unit/integration/UI/system tests nos ambientes disponíveis.
3. Executar threat review e testes negativos de tools/Skills/agents/MCP/Computer Use.
4. Auditar dependências, licenças, secrets, configuração e update, incluindo decisão formal para as quatro crates internas Capri (R5), proveniência, notices, SBOM e advisory review.
5. Testar persistência, migração, backup/restore e exclusão.
6. Executar testes de compatibilidade Windows 10 22H2 e Windows 11 registrados.
7. Avaliar performance/estabilidade sem inventar métricas; comparar com baselines.
8. Reavaliar R2/R8 (resolver DNS nativo não cancelável e retenção do gate), obter mitigação técnica ou aceitação humana explícita; reavaliar R5/licenças internas; classificar riscos residuais e recomendar GO/NO-GO. Nenhum risco é considerado aceito por transferência da CR-0001.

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

- [ ] **AC-M0017-01:** Todos requisitos Must possuem evidência aprovada ou exceção humana formal.
  - Evidência: `07_STATE/EVIDENCE/M0017/AC-M0017-01.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0017-02:** Testes críticos passaram nos ambientes listados.
  - Evidência: `07_STATE/EVIDENCE/M0017/AC-M0017-02.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0017-03:** Nenhum risco crítico aberto sem mitigação/aprovação formal.
  - Evidência: `07_STATE/EVIDENCE/M0017/AC-M0017-03.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0017-04:** Auditoria não encontra segredo exposto no diff/artefato.
  - Evidência: `07_STATE/EVIDENCE/M0017/AC-M0017-04.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0017-05:** Compatibilidade e lifecycle de SO estão comunicados corretamente.
  - Evidência: `07_STATE/EVIDENCE/M0017/AC-M0017-05.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0017-06:** Relatório de QA/security e GO/NO-GO foi revisado.
  - Evidência: `07_STATE/EVIDENCE/M0017/AC-M0017-06.md` ou referência equivalente.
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
| M0017-R1 | Premissa ou dependência técnica divergente do estado real | Pode invalidar implementação | Confirmar em fonte oficial e ambiente real antes da decisão | OPEN |
| M0017-R2 | Evidência incompleta | Falsa conclusão | Manter AC como `NOT_VERIFIED` até validação | OPEN |

## 11. Relatório de execução

## Relatório de execução (preencher ao concluir)

- Data/ambiente: pendente
- Repo/branch/commit: pendente
- Resumo: pendente
- Arquivos/artefatos alterados: pendente
- Validações executadas e resultados: pendente
- Critérios aprovados: 0/6
- Critérios reprovados: 0
- Critérios não verificados: 6
- Riscos residuais: pendente
- Decisões/CRs: pendente
- Estado final proposto: `IN_REVIEW` ou `BLOCKED`; `DONE` somente se DoD completo.

## 12. Encerramento

Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_LOG.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0017

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0012 MCP, M0014, M0015, M0016 e M0017A Browser) estão `DONE` com evidências; M0012 não deve ser reaberta nem editada. Execute exclusivamente **M0017 — Auditoria geral, segurança e testes de sistema**. Objetivo: Validar Capri integrada contra requisitos, riscos, ameaças e cenários de uso da 1.0. Resultado esperado: Relatório de QA/security, suites integradas, matriz de compatibilidade, riscos e decisão de release candidate. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.

## Dependência adicional aprovada — DEC-022

M0017A é a missão autônoma de Browser isolado e deve estar DONE antes desta auditoria. M0012 permanece DONE e imutável no escopo MCP. M0017 consolida a auditoria final de R5 (licenças/crates Capri), R2/R8 (resolvedor DNS e recursos), NFR-010 e todos os riscos Must da release. Não aceitar riscos automaticamente; exigir evidência de mitigação ou aceitação humana explícita.

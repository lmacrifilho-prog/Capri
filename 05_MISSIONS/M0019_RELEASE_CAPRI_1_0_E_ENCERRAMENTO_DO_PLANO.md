# M0019 — Release Capri 1.0 e encerramento do plano

**Fase:** P06  
**Ordem:** 18  
**Estado inicial:** `BLOCKED`  
**Dependências:** M0018  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Fechar as pendências da release e produzir a Capri 1.0 com aprovação humana rastreável.

## 2. Resultado esperado

Release notes, tag/artefatos, PRs revisadas, critérios finais, riscos aceitos e plano de manutenção.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: M0018.

## 5. Tarefas detalhadas

1. Revalidar gates G0–G8 e estado do branch/commit final.
2. Confirmar versões, artefatos, checksums, assinatura e documentação.
3. Fechar ou aceitar explicitamente bugs/riscos residuais.
4. Preparar release notes com recursos, limitações e matriz de suporte.
5. Revisar PR final e aprovação humana para merge/publicação.
6. Publicar somente após autorização e verificar artefato remoto.
7. Arquivar evidências, tag, commit, changelog e backlog pós-1.0.
8. Encerrar plano 1.0 e definir prioridades 1.x sem implementá-las no mesmo escopo.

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

- [ ] **AC-M0019-01:** Todos gates obrigatórios estão aprovados.
  - Evidência: `07_STATE/EVIDENCE/M0019/AC-M0019-01.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0019-02:** Build/release corresponde ao commit identificado.
  - Evidência: `07_STATE/EVIDENCE/M0019/AC-M0019-02.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0019-03:** Riscos/bugs residuais foram aceitos ou resolvidos por responsável humano.
  - Evidência: `07_STATE/EVIDENCE/M0019/AC-M0019-03.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0019-04:** Release notes e documentação descrevem capacidades e limitações reais.
  - Evidência: `07_STATE/EVIDENCE/M0019/AC-M0019-04.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0019-05:** Merge/publicação tem aprovação humana explícita.
  - Evidência: `07_STATE/EVIDENCE/M0019/AC-M0019-05.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0019-06:** Artefato publicado/remoto foi verificado após ação autorizada.
  - Evidência: `07_STATE/EVIDENCE/M0019/AC-M0019-06.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0019-07:** Estado final e backlog pós-1.0 foram registrados.
  - Evidência: `07_STATE/EVIDENCE/M0019/AC-M0019-07.md` ou referência equivalente.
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
| M0019-R1 | Premissa ou dependência técnica divergente do estado real | Pode invalidar implementação | Confirmar em fonte oficial e ambiente real antes da decisão | OPEN |
| M0019-R2 | Evidência incompleta | Falsa conclusão | Manter AC como `NOT_VERIFIED` até validação | OPEN |

## 11. Relatório de execução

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

> ## Prompt autocontido para executar M0019

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0018) estão `DONE` com evidências. Execute exclusivamente **M0019 — Release Capri 1.0 e encerramento do plano**. Objetivo: Fechar as pendências da release e produzir a Capri 1.0 com aprovação humana rastreável. Resultado esperado: Release notes, tag/artefatos, PRs revisadas, critérios finais, riscos aceitos e plano de manutenção. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.

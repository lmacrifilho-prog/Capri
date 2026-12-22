# M0009 — Registro e execução controlada de ferramentas

**Fase:** P03  
**Ordem:** 08  
**Estado atual:** `DONE` — 7/7 AC PASS; CI #567 2/2 SUCCESS em 2026-12-22 — iniciada em 2026-12-22 na branch `mission/M0009-controlled-tool-execution`, baseada no HEAD validado da M0008 (`33010bb3da264a47e8fe7f4fe561cd3f95c86992`). PR #7 (M0008) e PR #8 (M0009, empilhada sobre M0008) permanecem abertas/Draft e sem merge; `main` não foi alterada.  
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

- [x] **AC-M0009-01:** Tool desconhecida/schema inválido é rejeitado antes de executar.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-01.md` ou referência equivalente.
  - Estado final: `PASS` — ver ficha individual e CI #567.
- [x] **AC-M0009-02:** Nenhuma permissão implícita é concedida ao modelo/agent.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-02.md` ou referência equivalente.
  - Estado final: `PASS` — ver ficha individual e CI #567.
- [x] **AC-M0009-03:** Ação sensível requer approval válido vinculado à operação.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-03.md` ou referência equivalente.
  - Estado final: `PASS` — ver ficha individual e CI #567.
- [x] **AC-M0009-04:** Backend revalida permissão independentemente da UI.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-04.md` ou referência equivalente.
  - Estado final: `PASS` — ver ficha individual e CI #567.
- [x] **AC-M0009-05:** Timeout, cancelamento e limites são aplicados.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-05.md` ou referência equivalente.
  - Estado final: `PASS` — ver ficha individual e CI #567.
- [x] **AC-M0009-06:** Output inválido/excessivo é bloqueado ou truncado com status.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-06.md` ou referência equivalente.
  - Estado final: `PASS` — ver ficha individual e CI #567.
- [x] **AC-M0009-07:** Audit event registra operação sem vazar secrets.
  - Evidência: `07_STATE/EVIDENCE/M0009/AC-M0009-07.md` ou referência equivalente.
  - Estado final: `PASS` — ver ficha individual e CI #567.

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

### Estado atualizado — 2026-12-22

- Repo: lmacrifilho-prog/Capri.
- Branch: mission/M0009-controlled-tool-execution.
- PR #8: Draft, aberta, base mission/M0008-conversation-context-history; não mesclada. PR #7 também segue Draft.
- Main: 4940282a88f95b113654cf379df26d96cdd484f2, sem alteração.
- Último commit de código: 618f277dc733672e04b84eea8ec855709c0bc732. Commits posteriores nesta branch criaram apenas fichas/documentação; sem alteração de código.
- Pipeline implementado: contratos Domain; registry, policy deny-by-default, approval service/ledger e dispatcher em Application; executor read-only text-metrics; audit SQLite e storage persistente protegido; composição no bootstrap Windows.
- O bootstrap não concede permissões automaticamente. Falha no storage/factory deixa o dispatcher indisponível (fail-closed).
- ToolApprovalPort e testes de decisão/negação existem. Broker/modal GPUI não está conectado. Como o desktop não registra grants nem habilita tools sensíveis, nenhuma ação sensível executa por padrão. Interface visual é gate obrigatório antes de habilitar a primeira tool sensível.
- Teste SQLite cria banco em arquivo, grava, fecha e reabre, conferindo persistência e colunas permitidas.
- Fichas individuais AC-M0009-01.md a AC-M0009-07.md criadas; todas permanecem NOT_VERIFIED enquanto a validação de integração não terminar.

### CI e smoke gráfico

- CI #558/#559 falharam em cargo fmt --check; diagnósticos foram corrigidos:
  - 36c16efa21dbb52fea3b274a03aef4d07bed9780: formatação da assertion de aprovação.
  - 3f94d39e35f79c9e28f871f93ce50c9677c8c2ec: formatação do mapeamento de erro de storage.
  - 618f277dc733672e04b84eea8ec855709c0bc732: ordenação de imports no bootstrap desktop.
- CI #562 no commit 3f94d39e ainda falhou pelo import order em apps/capri-desktop/src/main.rs; correção final está em 618f277.
- CI #564: https://github.com/lmacrifilho-prog/Capri/actions/runs/51147020392 — última consulta retornou IN_PROGRESS, HEAD de código 618f277. Os ambientes Windows x64 e Windows 11 ARM64 foram preparados; validação do workspace e build/test Windows 11 estavam em execução. Captura pendente e nenhum artefato disponível na última consulta.
- CI #563 (push) estava pendente. Não usar resultados de runs em commits anteriores para declarar o HEAD aprovado.
- Testes/capturas Windows 11 ainda precisam concluir e o PNG precisa ser inspecionado; upload sozinho não conta como inspeção.
- Não declarar fmt, Clippy, testes, build ou GUI smoke como PASS até concluir #564 e revisar o artefato.

### Resultado dos critérios

| Critério | Estado | Evidência |
|---|---|---|
| AC-M0009-01 | NOT_VERIFIED | AC-M0009-01.md; testes de tool desconhecida/schema inválido |
| AC-M0009-02 | NOT_VERIFIED | AC-M0009-02.md; policy sem grants implícitos |
| AC-M0009-03 | NOT_VERIFIED | AC-M0009-03.md; approval exata/única, port humano e fail-closed |
| AC-M0009-04 | NOT_VERIFIED | AC-M0009-04.md; revalidação backend e revogação pós-approval |
| AC-M0009-05 | NOT_VERIFIED | AC-M0009-05.md; timeout/cancelamento/limites |
| AC-M0009-06 | NOT_VERIFIED | AC-M0009-06.md; output inválido/excessivo bloqueado |
| AC-M0009-07 | NOT_VERIFIED | AC-M0009-07.md; audit metadata-only e persistência SQLite |

- PASS: 0/7. FAIL: 0. NOT_VERIFIED: 7.
- Estado da missão: IN_PROGRESS.
- Não mesclar PR #7 ou #8 nem alterar main sem autorização explícita.

### Próximas ações para fechar

1. Concluir CI #564 no commit de código 618f277; se falhar, corrigir o primeiro diagnóstico real sem avançar estado dos ACs.
2. Se os dois jobs passarem, baixar e inspecionar o artefato Windows 11; confirmar janela Capri válida e fechamento limpo.
3. Conferir testes/resultados da CI contra cada ficha AC-01..07 e atualizar apenas critérios sustentados por evidência.
4. Manter o gate de UI: não conceder grants nem registrar tool sensível até existir broker/modal GPUI com resumo de ação/alvo/efeito e decisão explícita.
5. Atualizar estado/board/riscos/backlog e PR #8. Conclusão da missão não autoriza merge; PRs continuam Draft até revisão/decisão humana.


## 14. Encerramento validado — 2026-12-22

- **M0009 DONE — 7/7 critérios PASS.**
- Commit de código validado: `3fb53d902140a59190c96f5c94623e25872fff2a`.
- CI #567: https://github.com/lmacrifilho-prog/Capri/actions/runs/51148576612 — Windows x64 e Windows 11 GUI, 2/2 SUCCESS.
- Workspace: 180 testes aprovados por job, zero falhas; Rustfmt, Clippy e release build passaram. Smoke real Ollama e ciclo de vida da janela também passaram.
- Smoke gráfico Windows 11 validado: janela, resize, DPI reportado, foco, navegação por teclado e encerramento limpo. Artefato de sete arquivos: https://github.com/lmacrifilho-prog/Capri/actions/runs/51148576612/artifacts/17586491309. Capturas revisadas; runner negou foreground activation e a captura foi feita por PrintWindow no HWND validado.
- Fichas individuais AC-M0009-01..07: todas PASS. Relatório: `07_STATE/EVIDENCE/M0009/CI-RUN-51148576612-2026-12-22.md`.
- Limitação: broker/modal GPUI de aprovação não está conectado. O bootstrap não concede grants nem habilita tools sensíveis; B-008/M0009-R6 é gate obrigatório antes de expor a primeira tool Sensitive/Destructive.
- PR #8 permanece Draft e não mesclada; PR #7 permanece Draft. Main inalterada em `4940282a88f95b113654cf379df26d96cdd484f2`. Encerramento não autoriza merge nem início de M0010.

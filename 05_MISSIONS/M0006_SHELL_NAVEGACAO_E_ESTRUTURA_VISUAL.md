# M0006 — Shell, navegação e estrutura visual

**Fase:** P02  
**Ordem:** 05  
**Estado atual:** `IN_PROGRESS`  
**Dependências:** M0005  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Implementar a estrutura de navegação e composição visual principal da Capri.

## 2. Resultado esperado

Shell navegável com views estruturadas e tokens visuais consistentes.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: M0005.

## 5. Tarefas detalhadas

1. Definir navegação, rotas e hierarquia da aplicação.
2. Criar layout base: navegação lateral, área de conteúdo e regiões contextuais.
3. Definir tokens de cor, tipografia, espaçamento, densidade e estados.
4. Implementar estados vazios, carregamento, erro, foco e seleção.
5. Garantir navegação por teclado, foco previsível e acessibilidade básica.
6. Validar resize, DPI/escala, contraste e comportamento em Win10/Win11.
7. Separar state de apresentação de serviços de domínio.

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

- [ ] **AC-M0006-01:** Shell apresenta áreas previstas sem navegação quebrada.
  - Evidência: `07_STATE/EVIDENCE/M0006/AC-M0006-01.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0006-02:** Views não duplicam regra de domínio nem policy.
  - Evidência: `07_STATE/EVIDENCE/M0006/AC-M0006-02.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0006-03:** Estados vazio/loading/error são distintos e úteis.
  - Evidência: `07_STATE/EVIDENCE/M0006/AC-M0006-03.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0006-04:** Navegação e foco funcionam por teclado em fluxos principais.
  - Evidência: `07_STATE/EVIDENCE/M0006/AC-M0006-04.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0006-05:** Resize/escala/contraste têm evidência em alvo Windows testado.
  - Evidência: `07_STATE/EVIDENCE/M0006/AC-M0006-05.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0006-06:** Design tokens e padrões estão documentados.
  - Evidência: `07_STATE/EVIDENCE/M0006/AC-M0006-06.md` ou referência equivalente.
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
| M0006-R1 | Premissa ou dependência técnica divergente do estado real | Pode invalidar implementação | Confirmar em fonte oficial e ambiente real antes da decisão | OPEN |
| M0006-R2 | Evidência incompleta | Falsa conclusão | Manter AC como `NOT_VERIFIED` até validação | OPEN |

## 11. Relatório de execução

### Início da execução — 2026-12-15

- Repositório: `https://github.com/macrifilho13-netizen/Capri`.
- Branch exclusiva: `mission/M0006-shell-navigation-visual-shell`.
- Commit-base: `8727a235b442af404482c375938dcc27c04ea7e0`, merge commit da PR #9 na `main`.
- Dependência M0005: `DONE`, 6/6 critérios PASS e PR #9 MERGED.
- CI da PR #9 no commit `d30070e`: Windows x64/MSVC PASS; Windows 11 Enterprise desktop smoke PASS.
- CI pós-merge da main: run #59 (`49616334250`) SUCCESS no job Windows x64/MSVC; job Windows 11 desktop foi SKIPPED no evento push.
- Working tree local original: `NOT_VERIFIED`; a integração GitHub não fornece fotografia do workspace local.
- Resumo inicial: branch criada a partir da main integrada; escopo e arquitetura reconciliados.
- Implementação inicial: shell desktop com navegação, rotas futuras marcadas como planejadas, padrões visuais e estados de apresentação; validação ainda pendente.
- Critérios: 0/6 PASS; 0 FAIL; 6 NOT_VERIFIED até testes e evidências.
- Estado atual: `IN_PROGRESS`.

## Relatório de execução parcial — 2026-12-15

- HEAD observado: 12b1ade728233e3f9e43ad58cf896d47ef6d5f1f. Branch: mission/M0006-shell-navigation-visual-shell. Base/main: 8727a235b442af404482c375938dcc27c04ea7e0.
- PR #10: OPEN/DRAFT, sem merge; usada para disparar o runner gráfico Windows 11.
- Working tree local: NOT_VERIFIED.
- Implementação presente: shell de oito rotas, grupos de navegação, top bar, Overview e placeholders para missões futuras; estados Empty/Loading/Error; FocusHandles, Tab/Shift+Tab/Enter/Espaço, click; teste GPUI de navegação; tokens centralizados e teste automatizado de contraste.
- Script smoke alterado para ler DPI, redimensionar, enviar Tab/Enter ao HWND verificado, capturar PrintWindow e encerrar via WM_CLOSE. Execução e inspeção da captura pendentes.
- Histórico: falhas intermediárias de rustfmt e Clippy identificadas e corrigidas; causas documentadas em 07_STATE/EVIDENCE/M0006/START.md.
- Push #74 (49625149127): IN_PROGRESS na última observação. PR #75 (49625164492): IN_PROGRESS; job Windows 11 ainda em teste/build, captura pendente.
- Nenhum resultado final do HEAD atual observado. Critérios: 0/6 PASS, 0 FAIL, 6 NOT_VERIFIED. Estado: IN_PROGRESS.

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

> ## Prompt autocontido para executar M0006

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0005) estão `DONE` com evidências. Execute exclusivamente **M0006 — Shell, navegação e estrutura visual**. Objetivo: Implementar a estrutura de navegação e composição visual principal da Capri. Resultado esperado: Shell navegável com views estruturadas e tokens visuais consistentes. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.

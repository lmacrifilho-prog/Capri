# M0010 — Sistema de Skills

**Fase:** P03  
**Ordem:** 09  
**Estado inicial:** `BLOCKED`  
**Estado atual:** `IN_REVIEW` — 7/7 critérios PASS na CI #629; fechamento aguarda revisão dos riscos residuais e da evidência visual específica da tela de revisão.  
**Dependências:** M0009 — `DONE`, 7/7 AC PASS, CI #567 2/2 SUCCESS.  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Criar ciclo de vida seguro para catalogar, inspecionar, aprovar e usar Skills.

## 2. Resultado esperado

Skill manifest, import inativo, validação, capabilities, ativação/revogação e testes.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: M0009.

## 5. Tarefas detalhadas

1. Definir formato e schema versionado de manifesto.
2. Implementar import/catalog sem execução de script.
3. Registrar origem, hash, versão, licença e dependências.
4. Inspecionar capacidades e solicitar aprovação explícita para ativação.
5. Resolver capabilities somente por tool registry e Policy Engine.
6. Implementar desativação/revogação e atualização com re-review.
7. Criar fixtures benignas e maliciosas para testes.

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

- [x] **AC-M0010-01:** Importar/listar Skill não executa conteúdo.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-01.md` ou referência equivalente.
  - **Estado validado: PASS** — ver ficha individual e CI #629.
- [x] **AC-M0010-02:** Manifest inválido/incompatível/origem desconhecida é tratado como não confiável.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-02.md` ou referência equivalente.
  - **Estado validado: PASS** — ver ficha individual e CI #629.
- [x] **AC-M0010-03:** Permissões são exibidas antes de ativar.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-03.md` ou referência equivalente.
  - **Estado validado: PASS** — ver ficha individual e CI #629.
- [x] **AC-M0010-04:** Skills não podem alterar políticas ou secrets.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-04.md` ou referência equivalente.
  - **Estado validado: PASS** — ver ficha individual e CI #629.
- [x] **AC-M0010-05:** Atualização que altera capabilities exige nova aprovação.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-05.md` ou referência equivalente.
  - **Estado validado: PASS** — ver ficha individual e CI #629.
- [x] **AC-M0010-06:** Revogação impede novas invocações e encerra/limita execução ativa.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-06.md` ou referência equivalente.
  - **Estado validado: PASS** — ver ficha individual e CI #629.
- [x] **AC-M0010-07:** Testes negativos cobrem injection/path traversal/script execution.
  - Evidência: `07_STATE/EVIDENCE/M0010/AC-M0010-07.md` ou referência equivalente.
  - **Estado validado: PASS** — ver ficha individual e CI #629.

## 9. Plano de validação

- Validar cada entregável contra critério associado.
- Executar testes pertinentes em ambiente identificado; não substituir teste real por afirmação.
- Cobrir fluxo positivo, negativo, limites, timeout/cancelamento e regressão quando aplicável.
- Registrar comandos exatos, exit code e resumo de saída; sanitizar dados.
- Se o recurso depender de serviço/credencial indisponível, registrar `NOT_VERIFIED` e impacto.

## 10. Riscos e bloqueios específicos

| ID | Risco | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|
| M0010-R1 | Conteúdo de Skill não confiável (injection, traversal, scripts) | Alto/Crítico | Manifesto estrito, allowlist, hash e testes negativos AC-01/02/07 na CI #629 | MITIGATED |
| M0010-R2 | Revisão visual de permissões sem screenshot dedicado/click end-to-end | Médio | GPUI a11y tree e teste do port aprovados; captura específica da tela de revisão continua pendente | CONTROLLED — RESIDUAL |
| M0010-R3 | Catálogo em memória e ausência de file picker | Médio | Registrar em B-009; fora dos ACs obrigatórios atuais | OPEN — B-009 |
| M0010-R4 | Dependência declarada ausente/revogada | Médio | Exigir dependências ativas e revalidar após aprovação; teste dedicado aprovado | MITIGATED — PRÉ-REQUISITO MANUAL |
| M0010-R5 | Skill tentar alterar policy/secrets ou invocar capability não declarada | Crítico | Campos policy/secrets rejeitados; ToolDispatcher/Policy Engine central e capability exata; AC-04 PASS | MITIGATED |
| M0010-R6 | Executor não cooperar com pedido de cancelamento | Médio/Alto | Revogação bloqueia chamadas novas e sinaliza cancelamento; limite cooperativo documentado; AC-06 PASS | ACCEPTED WITH RESIDUAL RISK |

## 11. Relatório de execução

**Atualização em 2026-12-22 (America/Sao_Paulo):** `IN_REVIEW` — 7/7 critérios promovidos a PASS após validação de testes e CI final.

- Repo: `lmacrifilho-prog/Capri`
- Branch: `mission/M0010-skill-system`
- HEAD de código validado: `9a3ed2e887d7736fc2c02f2b6a84f04a54db1fd7`; este commit sincroniza documentação/evidências.
- PR #9: [Draft, aberta e não mesclada](https://github.com/lmacrifilho-prog/Capri/pull/9), base `mission/M0009-controlled-tool-execution`.
- Main permanece `4940282a88f95b113654cf379df26d96cdd484f2`; nenhuma PR foi mesclada.
- CI PR #629: [2/2 SUCCESS](https://github.com/lmacrifilho-prog/Capri/actions/runs/51219487550). Windows x64 job `158205696543` e Windows 11 Enterprise GUI job `158205696291`, ambos SUCCESS no HEAD `9a3ed2e887d7736fc2c02f2b6a84f04a54db1fd7`. CI push #628 (run ID `51219478682`) também SUCCESS.
- Windows x64: Rust 1.100.1; Rustfmt, Clippy (`-D warnings`), testes do workspace e build release aprovados; smoke nativo encontrou HWND visível e encerrou processo com exit code 0. Grupos aprovados no log: Application 75; desktop/GPUI 27; binário desktop 2; Domain 30; Infrastructure 59; smoke de toolchain 1.
- Windows 11: build release, ciclo de janela, captura, resize, foco/seleção via Tab/Enter e encerramento limpo passaram. A sessão não concedeu foreground activation; captura feita com PrintWindow no HWND Capri verificado.
- Artefato GUI: [#17616425367](https://github.com/lmacrifilho-prog/Capri/actions/runs/51219487550/artifacts/17616425367); 7 arquivos PNG/TXT, digest SHA-256 `2010d239ecf3ff570ec6bdeed31764512bbcd12c9b118910dccd98f3d653df56`. A captura principal foi inspecionada: shell Capri renderizado e rota Skills visível na navegação. O artefato não captura a tela de revisão/ativação; esta parte é coberta pelo teste de árvore de acessibilidade GPUI.
- Teste GPUI `skills_activation_review_exposes_capabilities_before_confirmation` passou, verificando capability, risco, permissões e botões Aprovar/Negar. Testes Application verificaram revisão prévia e aprovação de uso único.
- Fichas AC-M0010-01..07: **todas PASS**, atualizadas com testes, resultado e link da CI.
- Limitações: catálogo não persiste; file picker/importação visual não conectado (B-009); dependências precisam estar previamente ativas; cancelamento é cooperativo. B-008 permanece GATED para ferramentas Sensitive/Destructive; nenhum grant foi concedido.
- AC-03 foi promovido a PASS porque o requisito é exibir permissões antes da ativação e a árvore GPUI verifica conteúdo e ações da revisão. Fica registrado que o teste injeta o estado de revisão e não simula clique real ponta a ponta, e o artifact GUI não captura essa tela específica.
- Decisões/CRs: nenhuma baseline ou política foi relaxada; nenhuma permissão/grant foi concedida.

**Próximo passo:** manter M0010 em `IN_REVIEW` até revisão final dos resíduos, especialmente captura/teste interativo dedicado da tela de revisão de Skill. Não mesclar PR #9 nem iniciar M0011.

## 12. Encerramento
Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_LOG.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0010

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0009) estão `DONE` com evidências. Execute exclusivamente **M0010 — Sistema de Skills**. Objetivo: Criar ciclo de vida seguro para catalogar, inspecionar, aprovar e usar Skills. Resultado esperado: Skill manifest, import inativo, validação, capabilities, ativação/revogação e testes. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.

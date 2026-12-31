# Índice de decisões vigentes e pendentes

A fonte canônica de decisões aprovadas é 01_GOVERNANCE/DECISION_LOG.md. Propostas abertas de produto ficam em 02_PRODUCT/OPEN_PRODUCT_DECISIONS.md e não devem ser tratadas como decisões aprovadas.

## Decisões aprovadas

| ID | Tema | Decisão | Estado | Fonte |
|---|---|---|---|---|
| ADR-CAPRI-001 | Produto desktop e foco | Capri é aplicação desktop assistiva | APPROVED | DECISION_LOG / DEC-001 |
| ADR-CAPRI-002 | Stack UI | Rust + GPUI | APPROVED | DECISION_LOG / DEC-002 |
| ADR-CAPRI-003 | IA de desenvolvimento | ChatGPT no navegador | APPROVED | DECISION_LOG / DEC-003 |
| ADR-CAPRI-004 | Repositório | Privado no GitHub | APPROVED | DECISION_LOG / DEC-004 |
| ADR-CAPRI-005 | Git | Branch por missão, PR e merge humano | APPROVED | DECISION_LOG / DEC-005 |
| ADR-CAPRI-006 | Plataforma | Win10 22H2 base de compatibilidade; Win11 secundário | APPROVED WITH RISK | DECISION_LOG / DEC-006 |
| ADR-CAPRI-007 | Painel | Painel próprio integrado | APPROVED | DECISION_LOG / DEC-007 |
| ADR-CAPRI-008 | Natureza do playbook | Somente Markdown, sem gerenciador executável | APPROVED | DECISION_LOG / DEC-008 |
| ADR-CAPRI-009 | GitHub | Integração direta quando conectada/autorizada | APPROVED WITH ACCESS CHECK | DECISION_LOG / DEC-010 |
| DEC-011 | Escopo AC-M0001-02 | Preservação do estado remoto; local permanece NOT_VERIFIED | APPROVED | DECISION_LOG / DEC-011 |
| DEC-012 | Baseline de requisitos Capri 1.0 | Aprovar CAPRI-1.0-RB-0.1; decisões de implementação específicas permanecem rastreadas separadamente | APPROVED | DECISION_LOG / DEC-012 |
| DEC-013 | Provider inicial da Capri 1.0 | Ollama local; modelos instalados descobertos dinamicamente; nenhum modelo global fixo; capabilities somente com evidência | APPROVED | DECISION_LOG / DEC-013; OPEN_PRODUCT_DECISIONS.md |
| ADR-CAPRI-010 | Modular monolith | Workspace de quatro crates no mesmo processo; Domain sem dependência interna; ports em Application | APPROVED | 03_ARCHITECTURE/ADRS/ADR-CAPRI-010-MODULAR-MONOLITH.md |
| ADR-CAPRI-011 | Policy e efeitos externos | Policy central no Application Core e único Effect Dispatcher, com revalidação backend | APPROVED | 03_ARCHITECTURE/ADRS/ADR-CAPRI-011-CENTRAL-POLICY-DISPATCHER.md |
| ADR-CAPRI-012 | Persistência | SQLite local; versão mínima 3.51.3; M0004 selecionou rusqlite 0.44.0 bundled / SQLite 3.55.0; lockfile app em M0005/M0008 | APPROVED | 03_ARCHITECTURE/ADRS/ADR-CAPRI-012-SQLITE-LOCAL.md |
| ADR-CAPRI-013 | Segredos Windows | Credential Manager Generic Credentials; DB guarda apenas referência opaca; sem fallback plaintext; CREDENTIALW.Persist = LocalMachine aprovado pela DEC-014 | APPROVED | 03_ARCHITECTURE/ADRS/ADR-CAPRI-013-WINDOWS-CREDENTIAL-MANAGER.md |
| ADR-CAPRI-014 | GPUI boundary | GPUI somente Presentation/Desktop; gpui + gpui_platform pareados em 0.3.0; Rust 1.100.1/MSVC x64 definidos em M0004; build real em M0005 | APPROVED | 03_ARCHITECTURE/ADRS/ADR-CAPRI-014-GPUI-PRESENTATION-BOUNDARY.md |
| ADR-CAPRI-015 | UI Automation | Worker COM MTA dedicado; snapshots serializados; revalidar alvos antes de ação | APPROVED | 03_ARCHITECTURE/ADRS/ADR-CAPRI-015-UIAUTOMATION-MTA-WORKER.md |
| ADR-CAPRI-016 | Criptografia/retention/backup | Escolhas de política do histórico continuam aguardando responsável de produto | PROPOSED | 03_ARCHITECTURE/ADRS/ADR-CAPRI-016-DATA-ENCRYPTION-AND-RETENTION.md |

## Propostas pendentes M0002

| ID | Tema | Estado | Responsável/next step |
|---|---|---|---|
| PD-M0002-01 | Provider/model inicial da 1.0 | APPROVED — Ollama local, modelos dinâmicos (DEC-013) | Implementar e validar contrato/versionamento em M0007 |
| PD-M0002-02..13 | Storage, tools, Skills, MCP/browser, Computer Use, voz/avatar, instalação/atualização, Windows, ARM64, export e telemetria | OPEN/PROPOSED; aguardam decisões específicas | Usuário/produto; ver OPEN_PRODUCT_DECISIONS.md para responsável por decisão e missão de execução |

DEC-012 ratifica a baseline e seus limites. Os detalhes em aberto permanecem conforme OPEN_PRODUCT_DECISIONS.md; não são convertidos em decisões específicas de implementação sem registro próprio. A subdecisão técnica de CREDENTIALW.Persist é rastreada separadamente em ADR-CAPRI-013 e não altera a baseline de produto.


PD-M0002-01 foi aprovada pela DEC-013. Os demais itens de PD-M0002 permanecem no estado indicado individualmente em OPEN_PRODUCT_DECISIONS.md.


## CR-0001 — APROVADA por DEC-022 (2026-12-30)

- Documento: `07_STATE/CHANGE_REQUESTS/CR-0001-DEFER-BROWSER-SLICE.md`.
- FR-014 continua Must e foi dividido em FR-014-MCP (M0012, 7/7 PASS) e FR-014-BROWSER (M0017A, pendente).
- M0012 encerrada para MCP e não será reaberta.
- R6/Browser transferido para M0017A; R5/licenças e R2/R8/DNS transferidos para M0017.
- Transferência não aceita riscos nem reduz escopo Must. M0017A DONE é dependência obrigatória de M0017.
- PR #32 permanece Draft/open; sem autorização de merge ou release.

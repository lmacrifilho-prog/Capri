# Índice de decisões vigentes e pendentes

A fonte canônica de decisões aprovadas é `01_GOVERNANCE/DECISION_LOG.md`. Propostas abertas de produto ficam em `02_PRODUCT/OPEN_PRODUCT_DECISIONS.md` e não devem ser tratadas como decisões aprovadas.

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
| DEC-012 | Baseline de requisitos Capri 1.0 | Aprovar `CAPRI-1.0-RB-0.1`; decisões de implementação específicas permanecem rastreadas separadamente | APPROVED | DECISION_LOG / DEC-012 |

## Propostas pendentes M0002

| ID | Tema | Estado | Responsável/next step |
|---|---|---|---|
| PD-M0002-01..13 | Providers, storage, tools, Skills, MCP/browser, Computer Use, voz/avatar, instalação/atualização, Windows, ARM64, export e telemetria | OPEN/PROPOSED; nenhuma convertida em aprovação | Usuário/produto; ver `02_PRODUCT/OPEN_PRODUCT_DECISIONS.md` para responsável por decisão e missão de execução |

DEC-012 ratifica a baseline e seus limites. Os detalhes em aberto permanecem conforme `OPEN_PRODUCT_DECISIONS.md`; não são convertidos em decisões específicas de implementação sem registro próprio.

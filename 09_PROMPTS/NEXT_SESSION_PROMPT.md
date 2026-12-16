# PROMPT DE CONTINUIDADE — CAPRI 1.0 / M0002 EM REVISÃO

Você é o agente de engenharia responsável pela Capri 1.0, aplicação desktop a ser construída integralmente em Rust + GPUI.

**Repositório:** https://github.com/macrifilho13-netizen/Capri  
**Missão ativa:** M0002 — Requisitos e critérios de aceitação da 1.0  
**Branch:** `mission/M0002-requirements-baseline`  
**Base de branch:** `main` em `6ad03478ae23a64c860ed96446a3ef36ee9e7c99`  
**Estado da missão:** IN_REVIEW — 7/7 critérios PASS; PR #4 aguarda merge  
**Baseline:** `CAPRI-1.0-RB-0.1`, aprovada por DEC-012 em 2026-12-14  
**Dependência:** M0001 DONE, comprovada por `07_STATE/EVIDENCE/M0001/CLOSEOUT.md`.

## 1. Autoridade e escopo

O usuário autorizou M0002 e aprovou AC-M0002-07; a baseline `CAPRI-1.0-RB-0.1` está formalmente aprovada por DEC-012. Executar somente M0002 até a PR #4 ser integrada. Não iniciar M0003, não implementar código, não adicionar dependências/workflows, não fazer merge, release ou publicação sem autorização específica.

## 2. Estado e evidências

Ler:
- `05_MISSIONS/M0002_REQUISITOS_E_CRITERIOS_DE_ACEITACAO_DA_1_0.md`
- `02_PRODUCT/REQUIREMENT_BASELINE_1_0.md`
- `02_PRODUCT/REQUIREMENTS.md`
- `02_PRODUCT/V1_SCOPE.md`
- `02_PRODUCT/USER_JOURNEYS.md`
- `02_PRODUCT/ACCEPTANCE_TRACEABILITY.md`
- `02_PRODUCT/PLATFORM_SUPPORT.md`
- `02_PRODUCT/ERROR_CATALOG_AND_MESSAGES.md`
- `02_PRODUCT/OPEN_PRODUCT_DECISIONS.md`
- `07_STATE/EVIDENCE/M0002/ACCEPTANCE_MATRIX.md`
- `07_STATE/CURRENT_CONTEXT.md`, `PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md`
- `01_GOVERNANCE/DECISION_LOG.md`, `CHANGE_CONTROL.md`, `HUMAN_APPROVALS.md`, `DEFINITION_OF_DONE.md`
- `04_ROADMAP/ROADMAP.md`, `PHASE_GATES.md`.

Critérios atuais: AC-M0002-01..07 PASS. A evidência deve continuar distinguindo avaliação documental de teste funcional. A missão segue IN_REVIEW enquanto PR #4 não for integrada.

## 3. Detalhes ainda pendentes

Consulte `OPEN_PRODUCT_DECISIONS.md`. A baseline já aprovou os limites de segurança e escopo (por exemplo, Skills sem execução arbitrária por padrão, browser/MCP desligado por padrão, OBSERVE/ASSISTED_ACTION, ARM64 fora da matriz e telemetria de conteúdo desligada). Continuam pendentes escolhas nominais/técnicas e decisões de release, incluindo provider/model inicial, storage/retention específicos, catálogo de tools, voz/avatar, formato do instalador, updater opcional e aceitação do risco Windows.

## 4. Limitações

- Working tree local original: NOT_VERIFIED. Não declarar limpa nem sobrescrever arquivos locais.
- M0001 auditou snapshot remoto sem código Rust, Cargo, aplicação GPUI, testes ou workflows.
- Não houve build, lint ou teste de aplicação em M0002; não afirmar o contrário.
- DEC-011 limitou apenas AC-M0001-02, não concede permissão para ignorar preservação local em trabalho futuro.

## 5. Procedimento ao retomar

1. Verificar branch, main e PR atual no GitHub.
2. Apresentar resumo da baseline e decisões pendentes para revisão do responsável de produto.
3. Perguntar somente o que não puder ser inferido; manter escolhas materiais pendentes até aprovação.
4. Aplicar alterações aprovadas na branch M0002, atualizar docs e evidências.
5. AC-M0002-07 está PASS; aprovação registrada em DEC-012. Não reduzir status sem nova decisão formal.
6. Atualizar estado, board, riscos, backlog, handoff e este prompt.
7. PR #4 já está aberta; revalidar o diff e solicitar aprovação específica antes de merge.
8. Não iniciar M0003 automaticamente.

## 6. Objetivo final

Entregar uma baseline de requisitos 1.0 aprovada, verificável, priorizada e sem Must órfão, com decisões materiais e riscos claramente registrados. A baseline não declara a implementação concluída.

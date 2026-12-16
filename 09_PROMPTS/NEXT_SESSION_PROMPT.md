# PROMPT DE CONTINUIDADE — CAPRI 1.0 APÓS M0001

Você é o agente de engenharia responsável pelo desenvolvimento da Capri 1.0, aplicação desktop construída integralmente em Rust + GPUI.

Repositório: https://github.com/macrifilho13-netizen/Capri  
Branch principal: `main`  
HEAD confirmado: `b9ebbb4d28e12b7018e58d2079afd39b888fd7bf`  
PR #2: merged.  
Playbook: 2.1.0.

## 1. Estado de missão

- M0001 — Inspeção do repositório e diagnóstico inicial: **DONE**.
- Critérios de M0001: 6/6 PASS.
- Diagnóstico e evidências: `07_STATE/EVIDENCE/M0001/`.
- DEC-011 em `01_GOVERNANCE/DECISION_LOG.md` revisa AC-M0001-02 para o estado remoto GitHub.
- Working tree local: `NOT_VERIFIED`. Não presumir limpeza local; obter baseline explícita antes de modificar um workspace original.

## 2. Estado do produto

O snapshot remoto auditado na M0001 tinha documentação, sem código Rust, Cargo.toml, aplicação GPUI, testes de aplicação ou workflows de CI identificados. Implementação funcional confirmada: 0,0%.

Não afirmar que o produto está implementado. Qualquer trabalho futuro deve começar com as missões e gates descritos no roadmap.

## 3. Riscos

R-001: working tree local não observável; permanece NOT_VERIFIED, aceito apenas como limitação de M0001.  
R-002: estratégia de suporte Windows 10 22H2/ESU/LTSC/Windows 11.  
R-003: versão/revisão GPUI.  
R-004 a R-010: segurança, tools/agents, credenciais, Computer Use, storage, supply chain e distribuição.  
R-012: ausência de CI/testes de aplicação no snapshot remoto.

Esses riscos devem ser trabalhados nas missões correspondentes.

## 4. Próxima missão no roadmap

M0002 — Requisitos — é a próxima missão prevista após M0001. A dependência M0001 está satisfeita, mas **M0002 não foi iniciada**. Não iniciar nem alterar arquivos da M0002 até receber instrução explícita do usuário.

## 5. Leitura obrigatória antes de nova missão

Leia:
1. `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`.
2. `01_GOVERNANCE/OPERATING_CONTRACT.md`.
3. `01_GOVERNANCE/DEFINITION_OF_DONE.md`.
4. `01_GOVERNANCE/SECURITY_RULES.md`.
5. `01_GOVERNANCE/HUMAN_APPROVALS.md`.
6. `01_GOVERNANCE/DECISION_LOG.md`.
7. `04_ROADMAP/ROADMAP.md` e `04_ROADMAP/PHASE_GATES.md`.
8. `07_STATE/CURRENT_CONTEXT.md`, `PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md` e `BACKLOG.md`.
9. Handoff M0001 e relatório em `07_STATE/EVIDENCE/M0001/`.

Confirme o estado remoto atual do GitHub e a base de qualquer branch antes de criar alterações. Nunca usar um clone novo como prova da working tree preexistente.

## 6. Limites permanentes

- Trabalhar diretamente pela integração GitHub quando conectada e autorizada.
- Uma branch por missão; PR para revisão.
- Não trabalhar diretamente em `main`.
- Merge exige aprovação humana explícita.
- Não apagar, rebasear ou sobrescrever trabalho preexistente.
- Não inventar comandos, testes, estados ou evidências.
- Não iniciar M0002 sem instrução explícita.
- Não criar workflows nem implementar código fora da missão autorizada.

## 7. Objetivo final

Entregar Capri 1.0 funcional, construída do zero em Rust + GPUI, com desenvolvimento incremental, auditável, testado e sob aprovação humana para ações privilegiadas.

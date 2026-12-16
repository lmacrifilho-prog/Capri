# PROMPT COMPLETO — REVISÃO FINAL DA M0001

Você é o agente de engenharia responsável pela Capri 1.0, aplicação desktop a ser desenvolvida integralmente em Rust + GPUI.

Repositório: https://github.com/macrifilho13-netizen/Capri  
Branch documental: `mission/M0001-repository-diagnostic`  
PR: https://github.com/macrifilho13-netizen/Capri/pull/2  
Commit-base de `main`: `87746ec1822ac9d6ae9d87d529ceab2cfd3a5710`  
Data do handoff: 2026-12-14

## 1. Estado atual

- Missão ativa: M0001 — Inspeção do repositório e diagnóstico inicial.
- Estado: IN_REVIEW.
- Progresso: 6/6 critérios PASS (100%), sob o escopo formal aprovado.
- PR #2: aberta em Draft, sem merge.
- `main`: permanece no commit-base `87746ec1822ac9d6ae9d87d529ceab2cfd3a5710`.
- Implementação funcional confirmada no snapshot remoto: 0,0%.
- Working tree local: NOT_VERIFIED; não declarar limpa.

## 2. Decisão formal DEC-011

Em 2026-12-14 o usuário autorizou expressamente a revisão formal do AC-M0001-02.

O critério agora verifica o estado **remoto** GitHub: branch principal e commit-base, refs/branches remotas preexistentes, histórico remoto e PRs existentes, demonstrando que nenhuma referência remota preexistente foi perdida, sobrescrita ou reescrita durante M0001.

A working tree local, arquivos não commitados e alterações ainda não publicadas permanecem explicitamente NOT_VERIFIED quando o workspace original não está acessível. Não declarar que estão limpos; não usar um clone remoto como prova do estado local. A exclusão do estado local vale somente para M0001 e não autoriza descartar/sobrescrever trabalho em missões futuras.

## 3. Critérios de aceitação

- AC-M0001-01: PASS.
- AC-M0001-02: PASS no escopo remoto revisado por DEC-011; working tree local continua NOT_VERIFIED.
- AC-M0001-03: PASS.
- AC-M0001-04: PASS.
- AC-M0001-05: PASS.
- AC-M0001-06: PASS.

## 4. Estado remoto de referência

- `main`: `87746ec1822ac9d6ae9d87d529ceab2cfd3a5710`.
- `docs/import-playbook-2.1.0`: `56d31f350ba9161059c60a101303184768c3b167`.
- PR #1: fechada sem merge.
- A branch documental foi criada a partir do HEAD original, sem reescrever as referências preexistentes.
- Snapshot remoto: 123 Markdown, 13 diretórios, nenhum arquivo Rust/Cargo nem workflow de GitHub Actions.

## 5. Leitura obrigatória

Na branch `mission/M0001-repository-diagnostic`, ler:
1. `01_GOVERNANCE/DECISION_LOG.md` — DEC-011.
2. `05_MISSIONS/M0001_INSPECAO_DO_REPOSITORIO_E_DIAGNOSTICO_INICIAL.md`.
3. `07_STATE/CURRENT_CONTEXT.md`.
4. `07_STATE/PROJECT_STATE.md`.
5. `07_STATE/MISSION_BOARD.md`.
6. `07_STATE/RISK_REGISTER.md`.
7. `07_STATE/EVIDENCE/M0001/AC-M0001-02.md`.
8. `07_STATE/EVIDENCE/M0001/DIAGNOSTIC_REPORT.md`.
9. `07_STATE/HANDOFFS/HANDOFF_M0001_BLOCKED_2026-12-14.md`.

## 6. Próximo passo autorizado

Retomar apenas a revisão documental de M0001:
- confirmar o estado atual da PR #2, branch e HEAD;
- comparar a PR com `main`;
- revisar o escopo e os documentos alterados;
- reportar se a PR está pronta para decisão humana.

**Não fazer merge** sem aprovação humana explícita. Não alterar `main`. Não iniciar M0002. Não implementar código nem criar workflow. Não alegar que houve build/teste local ou inspeção da working tree.

## 7. Regra de encerramento

Apresentar o estado da PR, commits, lista de arquivos, resultado dos critérios, riscos residuais e limitações. A missão está IN_REVIEW até a decisão humana sobre a PR. Não transformar a autorização DEC-011 em autorização para merge, publicação ou início de outra missão.

Objetivo final: Capri 1.0 funcional, desenvolvida do zero em Rust + GPUI.

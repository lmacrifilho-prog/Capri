# Contexto atual da Capri — M0002 concluída; M0003 pronta

**Atualizado em:** 2026-12-14 (America/Sao_Paulo)  
**Playbook:** 2.1.0  
**Tipo de transferência:** MISSION_COMPLETE / WAITING_FOR_USER_AUTHORIZATION  
**Missão ativa:** nenhuma; M0002 concluída; M0003 READY, não iniciada  
**Estado de M0002:** DONE — PR #4 integrada e verificada  
**Critérios avaliados:** 7/7 PASS; integração PR #4 confirmada  
**Baseline:** CAPRI-1.0-RB-0.1 — APROVADA por DEC-012 (2026-12-14)  
**Implementação funcional confirmada no snapshot remoto:** 0,0% (M0002 documental; sem implementação de aplicação)

## 1. Identificação e decisões vigentes

| Tema | Decisão | Fonte |
|---|---|---|
| Produto | Aplicação desktop Capri até 1.0 | PRODUCT_VISION.md; DEC-001 |
| Linguagem/UI | Rust + GPUI | DEC-002 |
| IA de desenvolvimento | ChatGPT no navegador | DEC-003 |
| Repositório | macrifilho13-netizen/Capri, privado | GitHub |
| Git | Branch por missão, PR e merge com aprovação humana | DEC-005 / GIT_WORKFLOW.md |
| Plataforma | Windows 10 22H2 compatibilidade-base; Windows 11 secundário | DEC-006, APPROVED WITH RISK |
| Painel | Painel próprio integrado | DEC-007 |
| Playbook | Somente Markdown | DEC-008 |
| Acesso GitHub | Integração direta quando conectada/autorizada | DEC-010 |
| Escopo AC-M0001-02 | Preservação de refs remotas; local NOT_VERIFIED | DEC-011 |

## 2. Estado Git remoto

- Repositório: https://github.com/macrifilho13-netizen/Capri
- Branch principal: `main`.
- Base inicial de M0002: `6ad03478ae23a64c860ed96446a3ef36ee9e7c99`.
- Branch da missão: `mission/M0002-requirements-baseline`, head aprovado `dcb9b19db821a0f43b901eb939c68c63ecfd8d51`.
- PR #4: CLOSED / MERGED — https://github.com/macrifilho13-netizen/Capri/pull/4.
- Commit de merge: `e401f4e46dfcb754f5b3b8429025d1525c8d2314`.
- HEAD de `main` consultado após o merge: `e401f4e46dfcb754f5b3b8429025d1525c8d2314`.
- Branch de sincronização documental do encerramento: `mission/M0002-closeout`; reconsultar sua ponta remota antes de novas escritas.
- PR #4 integrou 20 arquivos documentais em 3 commits; nenhum código Rust/Cargo ou workflow foi alterado.

## 3. Working tree local

**NOT_VERIFIED.** A integração GitHub não observa alterações locais não commitadas ou nunca enviadas. A branch M0002 foi criada a partir do commit remoto acima; isso não prova que o workspace local esteja limpo nem autoriza sobrescrever arquivos locais. Qualquer futura interação com o workspace original requer fotografia local explícita e preservação prévia.

## 4. Estado de M0001

M0001: DONE, 6/6 PASS. PR #2 e PR #3 integradas.

M0002: DONE, 7/7 PASS. Baseline aprovada por DEC-012; PR #4 integrada e verificada em `main` no commit `e401f4e46dfcb754f5b3b8429025d1525c8d2314`.

## 5. Trabalho M0002 executado

Baseline `CAPRI-1.0-RB-0.1` aprovada; FR/NFR priorizados; J1–J8 detalhadas; escopo incluído/excluído; matriz de rastreabilidade individual; plataforma/lifecycle; catálogo de erros; registro de decisões específicas ainda abertas; evidência por critério.

Ver:
- `02_PRODUCT/REQUIREMENT_BASELINE_1_0.md`
- `02_PRODUCT/REQUIREMENTS.md`
- `02_PRODUCT/V1_SCOPE.md`
- `02_PRODUCT/USER_JOURNEYS.md`
- `02_PRODUCT/ACCEPTANCE_TRACEABILITY.md`
- `02_PRODUCT/PLATFORM_SUPPORT.md`
- `02_PRODUCT/ERROR_CATALOG_AND_MESSAGES.md`
- `02_PRODUCT/OPEN_PRODUCT_DECISIONS.md`
- `07_STATE/EVIDENCE/M0002/ACCEPTANCE_MATRIX.md`

## 6. Critérios M0002

| Critério | Estado |
|---|---|
| AC-M0002-01 — Must com ID e critério | PASS |
| AC-M0002-02 — Incluído/excluído explícito | PASS |
| AC-M0002-03 — J1–J8 com falhas/cancelamento/autorização | PASS |
| AC-M0002-04 — Segurança/privacidade/Windows verificáveis | PASS |
| AC-M0002-05 — Must sem órfãos na rastreabilidade | PASS |
| AC-M0002-06 — Decisões abertas com owner/next step | PASS |
| AC-M0002-07 — Baseline revisada/aprovada e versionada | PASS — DEC-012 |

## 7. Decisões pendentes

Detalhes de implementação ainda pendentes estão registrados em `02_PRODUCT/OPEN_PRODUCT_DECISIONS.md`. DEC-012 aprova os requisitos e limites da baseline; itens nominais/técnicos abertos não são decisões aprovadas nem autorização para adotar opções silenciosamente.

## 8. Próximo passo e autoridade

M0002 está formalmente encerrada e integrada. M0003 é a próxima missão READY pela DAG, mas não foi iniciada neste chat e exige comando explícito do usuário. A atualização desta cápsula, do board e do registro de encerramento está em branch documental separada; não alterar `main` diretamente. Working tree local original permanece NOT_VERIFIED.

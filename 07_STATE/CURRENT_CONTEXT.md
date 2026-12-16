# Contexto atual da Capri — M0002 em revisão

**Atualizado em:** 2026-12-14 (America/Sao_Paulo)  
**Playbook:** 2.1.0  
**Tipo de transferência:** MISSION_IN_PROGRESS / IN_REVIEW  
**Missão ativa:** M0002 — Requisitos e critérios de aceitação da 1.0  
**Estado de M0002:** IN_REVIEW  
**Critérios avaliados:** 7/7 PASS; PR #4 aguarda integração autorizada  
**Baseline:** CAPRI-1.0-RB-0.1 — APROVADA por DEC-012 (2026-12-14)  
**Implementação funcional confirmada no snapshot remoto:** 0,0%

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
- Base de M0002: `6ad03478ae23a64c860ed96446a3ef36ee9e7c99` (merge da PR #3).
- Branch M0002: `mission/M0002-requirements-baseline`.
- Alterações da missão estão isoladas na branch; `main` não foi alterada.
- Nenhum merge foi autorizado ou executado para M0002.
- PR #4 aberta para revisão: https://github.com/macrifilho13-netizen/Capri/pull/4.
- Baseline aprovada; PR ainda não mesclada. Merge exige autorização humana separada.

## 3. Working tree local

**NOT_VERIFIED.** A integração GitHub não observa alterações locais não commitadas ou nunca enviadas. A branch M0002 foi criada a partir do commit remoto acima; isso não prova que o workspace local esteja limpo nem autoriza sobrescrever arquivos locais. Qualquer futura interação com o workspace original requer fotografia local explícita e preservação prévia.

## 4. Estado de M0001

M0001: DONE, 6/6 PASS. PR #2 e PR #3 integradas. Último commit de encerramento da M0001 em main: `6ad03478ae23a64c860ed96446a3ef36ee9e7c99`.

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

Baseline aprovada; PR #4 aguarda integração. Próximo ato de alto impacto é merge, que exige autorização humana específica. Não iniciar M0003 antes de M0002 ser formalmente encerrada e integrada.

# Quadro de missões — M0006 em andamento

**Atualizado:** 2026-12-16 (America/Sao_Paulo)  
**Main base:** `8727a235b442af404482c375938dcc27c04ea7e0`.  
**Branch ativa:** `mission/M0006-shell-navigation-visual-structure`  
**HEAD candidato:** `24ec39b5d77101a2f23bc4890a6b428714439247`  
**PR #11:** OPEN/Draft; candidata definitiva.  
**PR #10:** OPEN/Draft; branch concorrente, aguardará encerramento após merge da #11.

| ID | Fase | Estado | Progresso | Dependência | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% (6/6) | — | Diagnóstico |
| M0002 | P00 | DONE | 100% (7/7) | M0001 | Baseline |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 | Arquitetura/ADRs |
| M0004 | P01 | DONE | 100% (6/6) | M0003 | PR #8 integrada |
| M0005 | P01 | DONE | 100% (6/6 PASS) | M0004 | PR #9 integrada |
| **M0006** | P02 | **IN_PROGRESS** | **0/6 PASS** | M0005 | Consolidação #10/#11; CI e smoke gráficos pendentes |
| M0007 | P02 | READY | 0% | M0005, M0003 | Não iniciar em paralelo |
| M0008–M0019 | P02–P06 | BLOCKED | 0% | Conforme missão | Não iniciar antes das dependências |

## M0006 — validação

- Run #139 push: https://github.com/macrifilho13-netizen/Capri/actions/runs/49802662894 — PENDING/IN_PROGRESS na última atualização.
- Run #140 pull_request: https://github.com/macrifilho13-netizen/Capri/actions/runs/49802677238 — PENDING/IN_PROGRESS na última atualização.
- ACs: 0 PASS; 6 NOT_VERIFIED.
- Evidência gráfica: capturas configuradas, ainda sem inspeção do artefato.
- Merge: autorizado pelo usuário somente após 6/6 PASS.

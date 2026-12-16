# Quadro de missões — Capri

**Atualizado:** 2026-12-16  
**Main base:** `8727a235b442af404482c375938dcc27c04ea7e0`  
**Branch M0006:** `mission/M0006-shell-navigation-visual-structure`  
**PR #11:** OPEN/Draft · **PR #10:** OPEN/Draft, substituída.

| ID | Fase | Estado | Progresso | Dependência | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% (6/6) | — | Diagnóstico |
| M0002 | P00 | DONE | 100% (7/7) | M0001 | Baseline |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 | Arquitetura/ADRs |
| M0004 | P01 | DONE | 100% (6/6) | M0003 | PR #8 |
| M0005 | P01 | DONE | 100% (6/6 PASS) | M0004 | PR #9 |
| **M0006** | P02 | **IN_REVIEW** | **6/6 AC PASS** | M0005 | CI no novo HEAD documental e merge pendentes |
| M0007 | P02 | READY | 0% | M0005, M0003 | Não iniciar |
| M0008–M0019 | P02–P06 | BLOCKED | 0% | Conforme missão | Dependências pendentes |

## M0006
- Run #157 pull_request: https://github.com/macrifilho13-netizen/Capri/actions/runs/49830124298 — SUCCESS no HEAD documental anterior `d1023654b46523f9b865a6da11a110ec9a4814b5`.
- Run #154: CI + smoke gráfico SUCCESS; cinco PNGs e métricas inspecionados.
- ACs: 6 PASS; limitações de runner ARM64/x64 emulado, 96 DPI e método Win32 documentadas.
- A atualização de consistência documental requer CI verde no HEAD mais recente antes do merge. Autorização do usuário já concedida.

# Quadro de missões — M0006 em execução

**Atualizado:** 2026-12-15 (America/Sao_Paulo)  
**Main:** `8727a235b442af404482c375938dcc27c04ea7e0` (M0005 integrada via PR #9)  
**Branch ativa:** `mission/M0006-shell-navigation-visual-shell`  
**CI pós-merge da main:** run #59 (`49616334250`) SUCCESS no job Windows x64/MSVC; desktop SKIPPED no push.

| ID | Fase | Estado | Progresso | Dependências | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% (6/6) | — | Diagnóstico |
| M0002 | P00 | DONE | 100% (7/7) | M0001 | Baseline |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 | Arquitetura/ADRs |
| M0004 | P01 | DONE | 100% (6/6) | M0003 | PR #8 integrada |
| M0005 | P01 | DONE | 100% (6/6 PASS) | M0004 | PR #9 integrada; merge commit `8727a235b442af404482c375938dcc27c04ea7e0` |
| **M0006** | P02 | **IN_PROGRESS** | **inicial: 0/6 AC PASS** | M0005 | Shell, navegação, estrutura visual; branch exclusiva |
| M0007 | P02 | READY | 0% | M0005, M0003 | Não iniciar em paralelo à M0006 |
| M0008 | P02 | BLOCKED | 0% | M0006, M0007 | Conversação |
| M0009 | P03 | BLOCKED | 0% | M0003, M0008 | Tools |
| M0010 | P03 | BLOCKED | 0% | M0009 | Skills |
| M0011 | P03 | BLOCKED | 0% | M0009, M0010 | Agents/tasks |
| M0012 | P03 | BLOCKED | 0% | M0009, M0011 | Browser/MCP |
| M0013 | P04 | BLOCKED | 0% | M0003, M0004, M0009 | Computer Use read-only |
| M0014 | P04 | BLOCKED | 0% | M0013, M0011 | Computer Use controlado |
| M0015 | P04 | BLOCKED | 0% | M0006, M0011, M0013 | Painel |
| M0016 | P05 | BLOCKED | 0% | M0002, M0007, M0008 | Decisão voz/avatar |
| M0017 | P06 | BLOCKED | 0% | M0012, M0014, M0015, M0016 | QA/security |
| M0018 | P06 | BLOCKED | 0% | M0004, M0005, M0017 | Distribuição |
| M0019 | P06 | BLOCKED | 0% | M0018 | Release |

## Evidência de liberação da M0006

- M0005 DONE, 6/6 PASS, PR #9 merged.
- CI da PR #9: https://github.com/macrifilho13-netizen/Capri/actions/runs/49612669197 — Windows x64/MSVC e Windows 11 desktop smoke PASS.
- Merge commit / main HEAD: `8727a235b442af404482c375938dcc27c04ea7e0`.
- Branch M0006 criada a partir desse SHA.
- CI pós-merge da main: https://github.com/macrifilho13-netizen/Capri/actions/runs/49616334250 — Windows x64/MSVC SUCCESS; desktop job SKIPPED no push.

Executar uma missão por vez. Critérios sem evidência permanecem NOT_VERIFIED. PR/merge/publicação da M0006 exigem aprovação humana.


## Atualização de execução M0006 — HEAD 12b1ade

- Implementação inicial do shell, navegação, estados e design tokens presente no branch.
- Teste GPUI de navegação por teclado e teste de contraste WCAG AA adicionados.
- Smoke script ampliado para DPI, resize, sequência Tab/Enter, captura e fechamento; evidência visual ainda pendente.
- Push #74 (49625149127) e PR #75 (49625164492) IN_PROGRESS na última observação.
- PR #10 OPEN/DRAFT, sem merge. Todos os seis ACs continuam NOT_VERIFIED.

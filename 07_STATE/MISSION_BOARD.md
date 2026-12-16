# Quadro de missões — M0005 concluída; M0006 selecionada

**Atualizado:** 2026-12-15  
**Main:** `002bf160344361b6191f7e3f6bceed31eaa69f8c` (M0004; aguardando integração da PR #9)  
**Branch de encerramento M0005:** `mission/M0005-gpui-app-foundation`  
**Commit de código validado:** `5bf991109b0abbda68b44321b3e34ec3edae282b`  
**PR #9:** OPEN, DRAFT; sem merge, conforme aprovação humana pendente.

| ID | Fase | Estado | Progresso | Dependências | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% (6/6) | — | Diagnóstico |
| M0002 | P00 | DONE | 100% (7/7) | M0001 | Baseline |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 | Arquitetura/ADRs |
| M0004 | P01 | DONE | 100% (6/6) | M0003 | PR #8 integrada |
| **M0005** | P01 | **DONE** | **100% (6/6 PASS)** | M0004 | CI #56 integral PASS; PNG validado e versionado; PR #9 ainda não integrada |
| **M0006** | P02 | **READY** | 0% | M0005 | Próxima por ordem; não iniciada até integração aprovada da PR #9 |
| M0007 | P02 | READY | 0% | M0005, M0003 | Dependências satisfeitas; aguarda seleção sequencial |
| M0008 | P02 | BLOCKED | 0% | M0006, M0007 | Conversação |
| M0009 | P03 | BLOCKED | 0% | M0003, M0008 | Tools |
| M0010 | P03 | BLOCKED | 0% | M0009 | Skills |
| M0011 | P03 | BLOCKED | 0% | M0009, M0010 | Agents/tasks |
| M0012 | P03 | BLOCKED | 0% | M0009, M0011 | Browser/MCP |
| M0013 | P04 | BLOCKED | 0% | M0003, M0004, M0009 | Computer Use read-only |
| M0014 | P04 | BLOCKED | 0% | M0013, M0011 | Computer Use controlado |
| M0015 | P04 | BLOCKED | 0% | M0006, M0011, M0013 | Painel |
| M0016 | P05 | BLOCKED | 0% | M0002, M0007, M0008 | Voz/avatar |
| M0017 | P06 | BLOCKED | 0% | M0012, M0014, M0015, M0016 | QA/security |
| M0018 | P06 | BLOCKED | 0% | M0004, M0005, M0017 | Distribuição |
| M0019 | P06 | BLOCKED | 0% | M0018 | Release |

## Evidência de encerramento M0005

- Run #55 push: https://github.com/macrifilho13-netizen/Capri/actions/runs/49602315445 — SUCCESS (Windows x64 MSVC).
- Run #56 PR: https://github.com/macrifilho13-netizen/Capri/actions/runs/49602334877 — SUCCESS integral (Windows x64 MSVC e Windows 11 Enterprise ARM64).
- PNG: `07_STATE/EVIDENCE/M0005/capri-run56-windows11-arm64.png`; 1040×788; interface Capri inspecionada; fechamento ExitCode 0.

DONE exige critérios e entregáveis concluídos. READY não autoriza início automático. A PR #9 não deve ser mesclada sem aprovação humana. Depois da integração, selecionar M0006 (menor ordem entre READY) e executar somente essa missão.

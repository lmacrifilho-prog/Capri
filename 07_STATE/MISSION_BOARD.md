# Quadro de missões — Capri

**Atualizado:** 2026-12-18  
**Repositório de trabalho:** https://github.com/lmacrifilho-prog/Capri  
**Main integrada:** `215d5e761eddf0e38ccab12f35755905bec025b1`  
**Branch ativa:** `fix/M0007-connect-error-and-profile-lifecycle`  
**PR M0007:** [#6 Draft — aberta, sem merge](https://github.com/lmacrifilho-prog/Capri/pull/6)

| ID | Fase | Estado | Progresso | Dependência | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% (6/6) | — | Diagnóstico |
| M0002 | P00 | DONE | 100% (7/7) | M0001 | Baseline |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 | Arquitetura/ADRs |
| M0004 | P01 | DONE | 100% (6/6) | M0003 | Ambiente Windows reproduzível |
| M0005 | P01 | DONE | 100% (6/6 PASS) | M0004 | Fundação GPUI |
| **M0006** | P02 | **DONE** | **100% (6/6 AC PASS)** | M0005 | PR #1 merged; CI pré/pós-merge concluídas |
| **M0007** | P02 | **IN_PROGRESS** | **6/6 AC PASS** | M0005, M0003 | PR #6 Draft; AC-02/03 concluídas e validadas em Windows x64 e Windows 11 ARM64 pela CI #423; gates residuais continuam explícitos |
| M0008–M0019 | P02–P06 | BLOCKED | 0% | Conforme missão | Não iniciar antes de dependências e gates |

## M0007 — estado atual

- HEAD funcional validado: `c7e78a2e576440c482e3ecfebc5071e87b670ff5`.
- DEC-013 aprova Ollama local como provider inicial; modelos instalados são descobertos dinamicamente; nenhum modelo global fixo.
- Implementados: descriptor com API/digest/capabilities, edição de perfil com revisão monotônica, evidência persistida e transição Ready transacional, SQLite schema v4, gateway Ollama local e UI GPUI.
- CI [#423](https://github.com/lmacrifilho-prog/Capri/actions/runs/50291432430): 2/2 jobs SUCCESS; 102 testes passaram em cada ambiente Windows; Rustfmt, Clippy, release build e smoke nativo aprovados.
- Artefato GUI ID `17223799813` (`capri-windows11-desktop-50291432430`); seis capturas e métricas geradas; janela encerrou com ExitCode 0.
- AC-01 a AC-06: **6/6 PASS**. AC-02 e AC-03 foram promovidas após inspeção dos testes individuais e CI #423.

## Evidências por critério

- `07_STATE/EVIDENCE/M0007/AC-M0007-01.md` — PASS.
- `07_STATE/EVIDENCE/M0007/AC-M0007-02.md` — **PASS**; rollback após reabertura e lifecycle GPUI/SQLite passaram em ambos os runners.
- `07_STATE/EVIDENCE/M0007/AC-M0007-03.md` — **PASS**; auditoria de superfícies e teste LocalMachine/SQLite/Debug/DTO passaram em ambos os runners.
- `07_STATE/EVIDENCE/M0007/AC-M0007-04.md` — PASS.
- `07_STATE/EVIDENCE/M0007/AC-M0007-05.md` — PASS.
- `07_STATE/EVIDENCE/M0007/AC-M0007-06.md` — PASS.
- Relatório: `07_STATE/EVIDENCE/M0007/CI-RUN-50186653669-2026-12-17.md`.

## Próximo trabalho

1. Tratar/obter aceitação explícita da limitação M0007-R5: connect/write síncronos são deadline-bounded, não canceláveis no meio da chamada.
2. Preservar os limites de plataforma: Windows 10 22H2 e Windows x64 gráfico nativo ainda não comprovados; LocalMachine ainda não foi submetido a logoff/login físico.
3. Manter providers autenticados desabilitados até integração específica do cofre. Não declarar M0007 DONE até cumprir o Definition of Done e resolver/aceitar riscos residuais; não fazer merge da PR #6 sem autorização específica.

# Quadro de missões — Capri

**Atualizado:** 2026-12-18  
**Repositório de trabalho:** https://github.com/lmacrifilho-prog/Capri  
**Main integrada:** `215d5e761eddf0e38ccab12f35755905bec025b1`  
**Branch ativa:** `fix/M0007-connect-error-and-profile-lifecycle`  
**PR M0007:** [#6 Ready for review — aberta, merge pendente](https://github.com/lmacrifilho-prog/Capri/pull/6)

| ID | Fase | Estado | Progresso | Dependência | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% (6/6) | — | Diagnóstico |
| M0002 | P00 | DONE | 100% (7/7) | M0001 | Baseline |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 | Arquitetura/ADRs |
| M0004 | P01 | DONE | 100% (6/6) | M0003 | Ambiente Windows reproduzível |
| M0005 | P01 | DONE | 100% (6/6 PASS) | M0004 | Fundação GPUI |
| **M0006** | P02 | **DONE** | **100% (6/6 AC PASS)** | M0005 | PR #1 merged; CI pré/pós-merge concluídas |
| **M0007** | P02 | **DONE** | **100% (6/6 AC PASS)** | M0005, M0003 | PR #6 pronta para revisão; CI #423/#425 SUCCESS 2/2; R5 aceito com risco residual pela DEC-015; integração pendente. |
| **M0008** | P02 | **READY** | **0%** | M0006, M0007 | Dependências DONE por evidência; iniciar somente após merge da PR #6 e confirmação da main. |

## M0007 — estado atual

- HEAD final validado pela CI #425: `3a7b05a647b5d0cec593c81d6a3a524e001f186d` (código funcional testado em #423: `c7e78a2e576440c482e3ecfebc5071e87b670ff5`).
- DEC-013 aprova Ollama local como provider inicial; modelos instalados são descobertos dinamicamente; nenhum modelo global fixo.
- Implementados: descriptor com API/digest/capabilities, edição de perfil com revisão monotônica, evidência persistida e transição Ready transacional, SQLite schema v4, gateway Ollama local e UI GPUI.
- CI [#423](https://github.com/lmacrifilho-prog/Capri/actions/runs/50291432430) e [#425](https://github.com/lmacrifilho-prog/Capri/actions/runs/50293771857): ambas 2/2 SUCCESS; na #425 passaram 102 testes por runner, Rustfmt, Clippy, build release e smoke nativo.
- Artefato GUI #423 ID `17223799813` e #425 ID `17225577600`; smoke nativo fechou processo com ExitCode 0 nos dois ambientes. Capturas do #423 foram inspecionadas individualmente.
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

1. Concluir revisão e merge autorizado da PR #6 após confirmar CI do HEAD atual; conferir a main após integração.
2. Iniciar M0008 em branch própria, lendo integralmente o contrato/governança e os critérios da missão.
3. Na M0008, não presumir política de exclusão, retenção, backup ou anexos: B-002 continua OPEN e exige decisão do responsável antes de ações destrutivas.


---

# Programa pós-1.0 — expansão aprovada (DEC-021 / CR-0002)

**Aprovado:** 2026-12-30 (America/Sao_Paulo).  
**Baseline:** CAPRI-POST1-EXP-0.1.  
**Escopo:** M0020–M0031, fora da release Capri 1.0.  
**Regra:** não iniciar antes de M0019 estar DONE por evidência. Esta seção é planejamento adicional e não substitui o estado operacional M0012 mantido na branch de integração.

| ID | Estado | Progresso | Dependência | Objetivo |
|---|---|---:|---|---|
| M0020 | BLOCKED | 0% | M0019 | Auditoria sistêmica e baseline |
| M0021 | BLOCKED | 0% | M0020 | Revisão visual GPUI |
| M0022 | BLOCKED | 0% | M0020 | Estudo DeskDive |
| M0023 | BLOCKED | 0% | M0020 | Capri Adaptive Runtime |
| M0024 | BLOCKED | 0% | M0023 | Model Analyzer e Memory Planner |
| M0025 | BLOCKED | 0% | M0024 | Storage Streaming, Expert Cache e precisão |
| M0026 | BLOCKED | 0% | M0025 | Inferência nativa Rust |
| M0027 | BLOCKED | 0% | M0020, M0023 | Distributed Compute Fabric |
| M0028 | BLOCKED | 0% | M0026, M0027 | Inferência distribuída |
| M0029 | BLOCKED | 0% | M0027 | Android Mobile Node |
| M0030 | BLOCKED | 0% | M0027 | Google Colab provider |
| M0031 | BLOCKED | 0% | M0028, M0029, M0030 | Scheduler e recuperação |

## Regras e limites aprovados

- M0013–M0019 permanecem reservadas e inalteradas.
- Rust + GPUI, modular monolith e quatro crates preservados.
- Policy Engine, Effect Dispatcher, budgets, permissões, fail-closed e aprovação humana não enfraquecidos.
- Ollama e seleção explícita seguem DEC-013/018; modo automático de seleção exige decisão específica.
- DeskDive é objeto de estudo e adaptação seletiva; cópia exige auditoria por componente.
- Colab não pode contornar cotas, autenticação ou termos; custos não são iniciados automaticamente.
- Missões não são iniciadas apenas por estarem listadas; a DAG e dependências DONE prevalecem.

Arquivos individuais M0020–M0031 e roadmap detalhado em 04_ROADMAP/POST_1_0_EXPANSION.md.

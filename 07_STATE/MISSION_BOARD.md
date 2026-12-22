# Quadro de missões — Capri

**Atualizado:** 2026-12-22  
**Main:** `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada). **Branch M0008:** `mission/M0008-conversation-context-history`. **Branch M0009:** `mission/M0009-controlled-tool-execution`.  
**PR #7 (M0008):** Draft, aberta e não mesclada. **PR #8 (M0009):** Draft, empilhada sobre a branch M0008 e não mesclada.

| ID | Fase | Estado | Progresso | Dependência |
|---|---|---|---:|---|
| M0001 | P00 | DONE | 100% (6/6) | — |
| M0002 | P00 | DONE | 100% (7/7) | M0001 |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 |
| M0004 | P01 | DONE | 100% (6/6) | M0003 |
| M0005 | P01 | DONE | 100% (6/6 PASS) | M0004 |
| M0006 | P02 | DONE | 100% (6/6 PASS) | M0005 |
| M0007 | P02 | DONE | 100% (6/6 PASS) | M0005, M0003 |
| **M0008** | P02 | **DONE** | **100% (7/7 AC PASS)** | M0006, M0007 |
| **M0009** | **P03** | **IN_PROGRESS** | **0%** | M0003, M0008 — DONE por evidência |

## M0008 — critérios

- AC-01 PASS — Application/adapter/SQLite e smoke real Ollama em runner Windows.
- AC-02 PASS — ordem, reopen e recuperação de stream.
- AC-03 PASS — estados Streaming/Completed/Cancelled/Failed.
- AC-04 PASS — ContextSnapshot, orçamento conservador, truncamento e painel acessível.
- AC-05 PASS — parcial cancelado permanece Cancelled.
- AC-06 PASS — falha parcial Failed e I/O em background.
- AC-07 PASS — DEC-017, exclusão confirmada, cascade, bloqueio Streaming, rollback e política de anexos.

Fichas: `07_STATE/EVIDENCE/M0008/AC-M0008-01.md` a `AC-M0008-07.md`. Renomeação: `FEATURE-M0008-CONVERSATION-RENAME.md`. Riscos: `RISK-M0008-R2-R3-R4.md`.

## CI

[CI #50397034238](https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238) — 2/2 SUCCESS, commit `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`.
- Windows x64 job `155489637026`: 150 testes de workspace; smoke real Ollama; fmt, Clippy e build release.
- Windows 11 job `155489637597`: testes/build, ciclo de janela, resize/DPI/focus e captura.
- [Artefato GUI](https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238/artifacts/17272580938). Relatório: `CI-RUN-50397034238-2026-12-18.md`.

## Decisões e riscos

- B-002 RESOLVED — DEC-017 e implementação AC-07 validadas.
- B-007 RESOLVED — DEC-018.
- M0008-R2 MITIGATED — Ollama oficial e inferência real em runner; instalação pessoal não verificada.
- M0008-R3 MITIGATED — orçamento/truncamento UTF-8 conservador; tokenizer específico não implementado.
- M0008-R4 MITIGATED — teste automatizado GPUI de digitação/atalho; UAT manual com perfil pessoal ainda pré-release.
- M0008-R5 MITIGATED — rollback injetado passou; disk-full/power-loss real e latência permanecem pré-release.
- M0008-R6 ACCEPTED WITH RESIDUAL RISK — DEC-017.

M0008 concluída na branch. PR #7 continua Draft; `main` permanece na base acima. Working tree local não observada. Não iniciar M0009 sem autorização/instrução explícita.


## M0009 — abertura em 2026-12-22

- Branch exclusiva criada a partir do HEAD da M0008 `33010bb3da264a47e8fe7f4fe561cd3f95c86992`.
- CI #50460977467: 2/2 jobs SUCCESS (Windows 11 GUI e Windows x64 MSVC).
- PR #7 continua Draft e não mesclada; nenhuma alteração em `main`.
- Implementados contratos Domain; registry, policy deny-by-default, approval ledger single-use, dispatcher, timeout/cancelamento e limite de quatro workers em Application; auditoria SQLite; ferramenta read-only `text-metrics`; ponto de composição no `ApplicationRuntime`.
- CI #542 falhou por dois erros de compilação, corrigidos em `11440f045789ad9f23a90cee67331fb6a5bd74a5`. CI #544 passou fmt e iniciou Clippy, mas foi cancelada por push posterior. Runs #545/#546 também canceladas. Nenhuma CI completa e não cancelada confirmada para o HEAD atual.
- PR #8 criada Draft, empilhada sobre `mission/M0008-conversation-context-history`, para validar a missão sem alterar `main`.
- Adaptador de aprovação humana na UI, bootstrap real do executor/audit e smoke GUI Windows 11 ainda pendentes. AC-M0009-01..07 permanecem `NOT_VERIFIED`; 0/7 PASS.
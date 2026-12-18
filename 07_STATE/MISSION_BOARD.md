# Quadro de missões — Capri

**Atualizado:** 2026-12-18  
**Repositório de trabalho:** https://github.com/lmacrifilho-prog/Capri  
**Main integrada:** `4940282a88f95b113654cf379df26d96cdd484f2`  
**Branch ativa:** `mission/M0008-conversation-context-history`  
**PR M0007:** [#6 MERGED](https://github.com/lmacrifilho-prog/Capri/pull/6)

| ID | Fase | Estado | Progresso | Dependência | Observação |
|---|---|---|---:|---|---|
| M0001 | P00 | DONE | 100% (6/6) | — | Diagnóstico |
| M0002 | P00 | DONE | 100% (7/7) | M0001 | Baseline |
| M0003 | P00 | DONE | 100% (7/7 documental) | M0002 | Arquitetura/ADRs |
| M0004 | P01 | DONE | 100% (6/6) | M0003 | Ambiente Windows reproduzível |
| M0005 | P01 | DONE | 100% (6/6 PASS) | M0004 | Fundação GPUI |
| **M0006** | P02 | **DONE** | **100% (6/6 AC PASS)** | M0005 | PR #1 merged; CI pré/pós-merge concluídas |
| **M0007** | P02 | **DONE** | **100% (6/6 AC PASS)** | M0005, M0003 | PR #6 merged; CI #423/#425 SUCCESS 2/2; CI #429 pós-merge SUCCESS x64; R5 aceito pela DEC-015. |
| **M0008** | P02 | **IN_PROGRESS** | **71,4% (5/7 AC PASS)** | M0006, M0007 | Branch `mission/M0008-conversation-context-history`; AC-04 aguarda CI do HEAD; AC-07 bloqueado por B-002. |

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


## M0008 — execução iniciada

- Main e HEAD inicial da branch: 4940282a88f95b113654cf379df26d96cdd484f2.
- CI #429 pós-merge: Windows x64 SUCCESS; Win11 GUI SKIPPED pelo evento push. CI #426 pré-merge passou 2/2 incluindo smoke Win11 GUI.
- Shell tem rota Conversas, mas não há fluxo funcional; Domain/Application/Infrastructure não possuem Conversation/Message, use case de geração, adapter /api/chat ou histórico persistente.
- Streaming Ollama: NDJSON; apenas done:true conclui; erro mid-stream ou EOF sem done mantém estado incompleto.
- B-002/B-007 seguem OPEN. Sem exclusão física, backup/crypto adicional, anexos ou hot-swap presumido.


## M0008 — progresso de critérios

- AC-01 PASS — envio/recebimento de conversa ponta a ponta em teste Service + adapter Ollama loopback + SQLite.
- AC-02 PASS — ordem e consistência após reopen; recuperação de stream interrompido.
- AC-03 PASS — Streaming/Completed/Cancelled/Failed e transições terminais verificadas.
- AC-04 NOT_VERIFIED — política ContextSnapshot e painel acessível implementados; aguarda CI PR #50352323569 no HEAD `97cda074865c5dc298b95acfa02c56bf2a6081f8`.
- AC-05 PASS — cancelamento persiste parcial como Cancelled; sem promoção tardia a Completed.
- AC-06 PASS — falha do provider preserva parcial como Failed; I/O de geração fica fora do render thread.
- AC-07 NOT_VERIFIED — B-002 ainda exige decisão de produto para exclusão/retenção/backup; anexos não implementados.

Evidências individuais: `07_STATE/EVIDENCE/M0008/AC-M0008-01.md` até `AC-M0008-07.md`.

CI #472: 2/2 SUCCESS, 137 testes; https://github.com/lmacrifilho-prog/Capri/actions/runs/50349663451. CI do HEAD `97cda074865c5dc298b95acfa02c56bf2a6081f8`: https://github.com/lmacrifilho-prog/Capri/actions/runs/50352323569 (confirmar conclusão antes de AC-04 PASS).

PR #7 permanece Draft; não realizar merge sem aprovação humana.
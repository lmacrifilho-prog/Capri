# Quadro de missões — Capri

**Atualizado:** 2026-12-22  
**Main:** `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada). **Branch M0008:** `mission/M0008-conversation-context-history`. **Branch M0009:** `mission/M0009-controlled-tool-execution`. **Branch M0010:** `mission/M0010-skill-system`.  
**PR #7 (M0008):** Draft, aberta e não mesclada. **PR #8 (M0009):** Draft, empilhada sobre a branch M0008 e não mesclada. **PR #9 (M0010):** Draft, empilhada sobre M0009 e não mesclada.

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
| **M0009** | **P03** | **DONE** | **100% (7/7 AC PASS)** | M0003, M0008 — DONE por evidência |
| **M0010** | **P03** | **IN_PROGRESS** | **Implementação inicial; 0/7 AC verificados** | M0009 — DONE por evidência |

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


## M0009 — atualização 2026-12-22

- Estado: IN_PROGRESS. Implementação substancial; verificação de aceitação 0/7 PASS até a CI final.
- Branch: mission/M0009-controlled-tool-execution; último commit de código 618f277dc733672e04b84eea8ec855709c0bc732. Commits subsequentes são apenas evidências/documentação.
- CI #564: https://github.com/lmacrifilho-prog/Capri/actions/runs/51147020392 — HEAD de código 618f277; última consulta IN_PROGRESS. Windows x64 e Windows 11 ainda em validação/build; captura pendente.
- Corrigidos os problemas de Rustfmt encontrados nas runs #558/#559/#562. Ainda não existe confirmação de CI 2/2 SUCCESS.
- Implementados contratos, registry, policy deny-by-default, approval ledger single-use, ToolApprovalPort, dispatcher, timeout/cancelamento/limites, executor read-only, audit SQLite persistente e composição no bootstrap Windows.
- Testes de audit cobrem arquivo SQLite, reopen e metadados permitidos; testes do runtime verificam despacho apenas quando dispatcher composto.
- Aprovação visual GPUI não está integrada. O bootstrap não concede permissões; tools sensíveis permanecem indisponíveis até existir broker/modal e grants explícitos.
- Fichas AC-M0009-01.md a AC-M0009-07.md criadas; todas NOT_VERIFIED até concluir CI e revisar artefato.
- PR #8 Draft sobre a branch M0008; PR #7 Draft. Nenhuma mesclada. Main continua 4940282a88f95b113654cf379df26d96cdd484f2.


## M0009 — encerramento 2026-12-22

- **DONE — 100%, 7/7 AC PASS.**
- Commit de código validado: `3fb53d902140a59190c96f5c94623e25872fff2a`.
- CI #567: https://github.com/lmacrifilho-prog/Capri/actions/runs/51148576612 — dois jobs SUCCESS, Windows x64 e Windows 11 Enterprise GUI.
- 180 testes workspace aprovados por job, Clippy/Rustfmt/build release passaram; integração real Ollama e GUI smoke passaram.
- Captura inspecionada no artefato #17586491309. Ressalva: foreground activation não foi concedida pelo runner, captura por PrintWindow no HWND validado.
- Fichas individuais AC-M0009-01..07: PASS.
- B-008 permanece GATED: broker/modal GPUI humano precisa existir antes de conceder grants ou ativar tool Sensitive/Destructive.
- PR #8 segue Draft sobre M0008, PR #7 segue Draft; main inalterada.


## M0010 — acompanhamento inicial

- Branch `mission/M0010-skill-system`, HEAD `85f7eb0eb849f5699d51748d3def81e7b59817c3`; PR #9 Draft, base M0009, sem merge.
- CI push #51162032475 e PR #51162043108 em andamento no último registro.
- 7 fichas AC criadas como NOT_VERIFIED; AC-03 exige integração explícita do fluxo de aprovação à UI antes de promoção.
- Catálogo in-memory, file picker e adapter GPUI de aprovação são limitações abertas.
- B-008 continua gated; nenhuma tool Sensitive/Destructive ou grant ativado.

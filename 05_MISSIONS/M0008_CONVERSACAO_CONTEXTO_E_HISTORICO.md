# M0008 — Conversação, contexto e histórico

**Fase:** P02 | **Ordem:** 07  
**Estado:** `DONE` — 7/7 critérios `PASS`.  
**Branch:** `mission/M0008-conversation-context-history` | **Base:** `4940282a88f95b113654cf379df26d96cdd484f2` | **HEAD funcional validado:** `1f1de18dce5a152aa6ebb6f7d761e53c043de37c`  
**PR #7:** Draft, aberta e não mesclada.

## Objetivo

Entregar fluxo funcional de conversação com contexto explícito, histórico persistente, streaming, cancelamento, tratamento de falhas e gestão de conversas.

## Escopo entregue

- Domain Conversation/Message e estados Streaming/Completed/Cancelled/Failed.
- ConversationService, ContextSnapshot e cancelamento cooperativo.
- SQLite com migração/checksum, histórico ordenado, reabertura e recuperação de streams interrompidos.
- Adapter Ollama local POST `/api/chat` com NDJSON; somente `done:true` conclui.
- GPUI com histórico, composer, deltas, cancelamento, estados, seleção explícita de perfil, painel acessível de contexto, renomeação e exclusão confirmada.
- Renomeação persistente; validação de título; preservação de rascunho/cursor.
- Exclusão transacional por conversa, cascade, `secure_delete=ON` como melhor esforço e bloqueio durante Streaming.
- Anexos/arquivos fora da Capri 1.0.

## Critérios de aceitação

| Critério | Estado | Evidência |
|---|---|---|
| AC-01 Enviar/receber resposta | PASS | Application + adapter loopback + SQLite |
| AC-02 Histórico após restart | PASS | ordem, reopen, recuperação de stream |
| AC-03 Estados distintos | PASS | invariantes Domain/Application/UI |
| AC-04 Contexto minimizado/explicável | PASS | ContextSnapshot + painel acessível |
| AC-05 Cancelamento sem completar parcial | PASS | teste end-to-end e reopen |
| AC-06 Falhas sem corrupção/bloqueio do render | PASS | falha parcial + background executor |
| AC-07 Política de exclusão/anexos | PASS | DEC-017 + cascade/rollback/Streaming |

**Total: 7/7 PASS; 0 FAIL; 0 NOT_VERIFIED.**

## Decisões

- DEC-016: contrato Ollama local NDJSON.
- DEC-017: retenção até exclusão explícita; sem backup/sync gerenciados; sem criptografia própria adicional; exclusão confirmada; anexos não suportados; cópias externas fora do alcance.
- DEC-018: seleção de perfil Ready após startup; geração mantém perfil inicial; sem hot-swap/unload durante stream.
- B-002 RESOLVED por DEC-017 e AC-07; B-007 RESOLVED por DEC-018.

## Validação final

CI #505: https://github.com/lmacrifilho-prog/Capri/actions/runs/50382768222 — 2/2 SUCCESS no HEAD `1f1de18dce5a152aa6ebb6f7d761e53c043de37c`.
- Windows x64 MSVC/Rust 1.100.1 job `155439768204`: 145 testes do workspace + 1 smoke de toolchain; fmt, Clippy e build release.
- Windows 11 Enterprise ARM64/aplicação x64 job `155439769133`: 145 testes, ciclo de janela, capturas e upload.
- Artefato: https://github.com/lmacrifilho-prog/Capri/actions/runs/50382768222/artifacts/17265167584. Relatório: `07_STATE/EVIDENCE/M0008/CI-RUN-50382768222-2026-12-18.md`.

## Limitações/riscos residuais

- Ollama real do usuário não testado (R2).
- Sem orçamento/truncamento numérico de tokens (R3).
- Sem teste manual do composer GPUI (R4).
- Sem power-loss/disk-full real nem métrica quantitativa de latência.
- Sem validação Windows 10 22H2 ou Windows x64 gráfico nativo nesta CI.
- SQLite sem criptografia própria adicional; ACL não equivale a criptografia.
- `secure_delete` é melhor esforço, não apagamento forense absoluto.

Esses limites estão documentados em `07_STATE/RISK_REGISTER.md`; não foram convertidos em alegações de suporte.

## Governança

M0008 está DONE na branch. `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`; working tree local permanece NOT_VERIFIED. PR #7 continua Draft. Não mesclar, fechar PR, publicar release ou iniciar M0009 sem autorização humana separada.

# M0008 — Conversação, contexto e histórico

**Fase:** P02 | **Ordem:** 07  
**Estado:** `DONE` — 7/7 critérios `PASS`.  
**Branch:** `mission/M0008-conversation-context-history` | **Base:** `4940282a88f95b113654cf379df26d96cdd484f2` | **Commit funcional validado:** `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`  
**PR #7:** Draft, aberta e não mesclada.

## Objetivo

Entregar fluxo funcional de conversação com contexto explícito, histórico persistente, streaming, cancelamento, tratamento de falhas e gestão de conversas.

## Escopo entregue

- Domain Conversation/Message e estados Streaming/Completed/Cancelled/Failed.
- ConversationService, ContextSnapshot, política de contexto e cancelamento cooperativo.
- SQLite com migração/checksum, histórico ordenado, reabertura e recuperação de streams interrompidos.
- Adapter Ollama local POST `/api/chat` com NDJSON; somente `done:true` conclui.
- GPUI com histórico, composer, deltas, cancelamento, estados, seleção explícita de perfil Ready, painel acessível de contexto, renomeação e exclusão confirmada.
- Contexto limita-se à conversa selecionada e mensagens Completed; orçamento de entrada 3.072, reserva 768 para resposta e 256 para template, janela 4.096; truncamento mais antigo primeiro.
- Renomeação persistente; validação de título; preservação de rascunho/cursor.
- Exclusão transacional por conversa, cascade, `secure_delete=ON` como melhor esforço e bloqueio durante Streaming.
- Anexos/arquivos fora da Capri 1.0.

## Critérios de aceitação

| Critério | Estado | Evidência |
|---|---|---|
| AC-01 Enviar/receber resposta | PASS | Application + adapter loopback/SQLite e smoke separado Ollama real |
| AC-02 Histórico após restart | PASS | ordem, reopen, recuperação de stream |
| AC-03 Estados distintos | PASS | invariantes Domain/Application/UI |
| AC-04 Contexto minimizado/explicável | PASS | ContextSnapshot, orçamento/truncamento e painel acessível |
| AC-05 Cancelamento sem completar parcial | PASS | teste end-to-end e reopen |
| AC-06 Falhas sem corrupção/bloqueio do render | PASS | falha parcial + background executor |
| AC-07 Política de exclusão/anexos | PASS | DEC-017 + cascade/rollback/Streaming |

**Total: 7/7 PASS; 0 FAIL; 0 NOT_VERIFIED.**

## Decisões

- DEC-016: contrato Ollama local NDJSON.
- DEC-017: retenção até exclusão explícita; sem backup/sync gerenciados; sem criptografia própria adicional; exclusão confirmada; anexos não suportados; cópias externas fora do alcance.
- DEC-018: seleção de perfil Ready após startup; geração mantém perfil inicial; sem hot-swap durante stream.
- B-002 RESOLVED por DEC-017 e AC-07; B-007 RESOLVED por DEC-018.

## Validação

[CI #50397034238](https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238) — 2/2 SUCCESS no commit `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`.
- Windows x64 job `155489637026`: 150 testes do workspace; smoke real com Ollama oficial e `qwen2.5:0.5b` — 1 passed; fmt, Clippy e release build.
- Windows 11 Enterprise ARM64/app x64 job `155489637597`: suíte do workspace, build, smoke de janela e captura; processo encerrou com ExitCode 0.
- Artefato de sete arquivos: [capri-windows11-desktop-50397034238](https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238/artifacts/17272580938).
- Relatório: `07_STATE/EVIDENCE/M0008/CI-RUN-50397034238-2026-12-18.md`.
- Evidência específica R2/R3/R4: `07_STATE/EVIDENCE/M0008/RISK-M0008-R2-R3-R4.md`.

## Riscos e limites residuais

- R2 MITIGATED: integração real no runner Windows passou; máquina pessoal do usuário não foi testada.
- R3 MITIGATED: limite conservador por bytes UTF-8; não é tokenizer exato por modelo.
- R4 MITIGATED: digitação/atalho GPUI automatizados; UAT físico e envio completo em runtime pessoal permanecem pré-release.
- R5 mitigado com limitações: sem disk-full/power-loss real nem métrica quantitativa de latência.
- R6 aceito via DEC-017: SQLite sem criptografia própria adicional; ACL não equivale a criptografia; `secure_delete` não é garantia forense.
- CI gráfica feita em Windows 11 ARM64 com app x64; não comprova Windows 10 22H2 nem Windows x64 gráfico nativo.

## Governança

M0008 está DONE na branch. `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`; working tree local permanece NOT_VERIFIED. PR #7 continua Draft. Não mesclar, fechar PR, publicar release ou iniciar M0009 sem autorização humana separada.

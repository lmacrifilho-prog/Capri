# Contexto atual da Capri

Atualizado em 2026-12-18. Repositório: https://github.com/lmacrifilho-prog/Capri  
Main/base: `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada). Branch: `mission/M0008-conversation-context-history`. HEAD funcional testado: `1f1de18dce5a152aa6ebb6f7d761e53c043de37c`.  
PR #7: Draft, aberta, não mesclada. Working tree local: `NOT_VERIFIED`.

## Missões

- M0006 DONE, 6/6 PASS, PR #1 integrada.
- M0007 DONE, 6/6 PASS, PR #6 integrada.
- M0008 DONE na branch, **7/7 AC PASS**; aguarda revisão/autorização de merge da PR #7.
- M0009 não iniciada.

## M0008: resultado

Conversation/Message Domain, ConversationService, ContextSnapshot, cancelamento, SQLite, adapter Ollama NDJSON e UI GPUI estão implementados. A UI inclui histórico, seleção explícita de perfil Ready, composer, resposta progressiva, status, painel acessível de contexto, renomeação e exclusão confirmada. Renomeação preserva rascunho/cursor; exclusão é transacional e bloqueada durante Streaming.

| AC | Estado |
|---|---|
| AC-01 Envio/recebimento | PASS |
| AC-02 Histórico/restart | PASS |
| AC-03 Estados distintos | PASS |
| AC-04 Contexto minimizado/explicável | PASS |
| AC-05 Cancelamento | PASS |
| AC-06 Falhas/UX responsiva | PASS |
| AC-07 Exclusão/anexos | PASS |

Fichas em `07_STATE/EVIDENCE/M0008/AC-M0008-01.md` a `AC-M0008-07.md`.

## CI final

[CI #505](https://github.com/lmacrifilho-prog/Capri/actions/runs/50382768222) — 2/2 SUCCESS no commit `1f1de18dce5a152aa6ebb6f7d761e53c043de37c`. Cada runner passou 145 testes de workspace. Job x64: `155439768204`; Windows 11: `155439769133`. Artefato GUI (7 arquivos): https://github.com/lmacrifilho-prog/Capri/actions/runs/50382768222/artifacts/17265167584. Relatório detalhado em `CI-RUN-50382768222-2026-12-18.md`.

## Decisões e riscos

DEC-016 fixa protocolo Ollama NDJSON. DEC-017 resolve B-002 (retenção, exclusão, sem backup/sync gerenciados, sem criptografia própria, sem anexos). DEC-018 resolve B-007 (seleção de perfil Ready após startup, sem hot-swap durante stream).

Riscos abertos: Ollama real do usuário não testado (R2), sem orçamento numérico de tokens (R3), sem teste manual do composer GPUI (R4). Também não foram feitos disk-full/power-loss reais, métrica de latência, teste Windows 10 22H2 ou smoke gráfico Windows x64 nativo. ACL não é criptografia; secure_delete não é garantia forense.

PR #7 continua Draft; revisar o diff. Não alterar main, mesclar ou iniciar M0009 sem autorização humana.

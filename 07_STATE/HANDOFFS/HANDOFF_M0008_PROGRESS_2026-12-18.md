# Handoff — M0008 em andamento — 2026-12-18

## Estado remoto

- Repositório: https://github.com/lmacrifilho-prog/Capri
- Branch: `mission/M0008-conversation-context-history`
- Main/base: `4940282a88f95b113654cf379df26d96cdd484f2`
- HEAD de implementação: `97cda074865c5dc298b95acfa02c56bf2a6081f8`
- PR #7: https://github.com/lmacrifilho-prog/Capri/pull/7 — Draft, não mesclada.
- Working tree local: NOT_VERIFIED. Somente GitHub remoto foi observado.
- M0006 e M0007 permanecem DONE; M0007 PR #6 integrada.

## Trabalho concluído nesta etapa

- Revisão do fluxo Conversation/Message/ContextSnapshot, ConversationService, SQLite, adapter Ollama, composição GPUI e testes.
- Identificada falta de explicação visível da regra de contexto. Commit `97cda074865c5dc298b95acfa02c56bf2a6081f8` adiciona painel acessível na tela Conversas e assert GPUI.
- Fichas de AC-01..07 criadas em `07_STATE/EVIDENCE/M0008/`.
- Estado provisório conservador: AC-01,02,03,05,06 PASS; AC-04 NOT_VERIFIED até CI do HEAD; AC-07 NOT_VERIFIED por B-002.
- DEC-016 acrescentada ao Decision Log para o contrato técnico Ollama NDJSON.
- PROJECT_STATE, MISSION_BOARD, CURRENT_CONTEXT, RISK_REGISTER, missão M0008 e NEXT_SESSION_PROMPT sincronizados.

## Evidências de CI

- Run #472: https://github.com/lmacrifilho-prog/Capri/actions/runs/50349663451 — 2/2 SUCCESS, 137 testes, Windows x64 e smoke gráfico Windows 11 ARM64 com executável x64, release build e ciclo de janela.
- Run PR #50352323569: https://github.com/lmacrifilho-prog/Capri/actions/runs/50352323569 — executado sobre o HEAD `97cda074865c5dc298b95acfa02c56bf2a6081f8`; confirmar conclusão final dos dois jobs antes de promover AC-04.
- Screenshot de #472 cobre shell/providers, não entrada e envio manual de mensagem na tela Conversas. Não houve smoke Ollama real do usuário.

## ACs e riscos

- AC-01 PASS — integração Application + adapter simulado + SQLite; limitação UI/manual registrada.
- AC-02 PASS — ordem, reopen e recuperação de stream.
- AC-03 PASS — estados e transições distintas.
- AC-04 NOT_VERIFIED — painel/context rule implementados, CI do HEAD pendente.
- AC-05 PASS — cancelamento conserva parcial e estado Cancelled.
- AC-06 PASS — falha provider preserva parcial em Failed; I/O em background; fault injection de disco e latência quantitativa ainda não feitos.
- AC-07 NOT_VERIFIED — exclusão/anexos; bloqueio B-002.
- B-002 e B-007 OPEN.
- Riscos M0008-R1..R5 registrados.

## Próximo passo

1. Conferir status final dos jobs da CI PR #50352323569.
2. Em caso de 2/2 SUCCESS, promover AC-04 a PASS e atualizar evidências e metadados PR #7; se falhar, corrigir e repetir.
3. Preparar proposta para decisão B-002; não implementar exclusão/purge/backup sem autorização.
4. Retomar M0008 no próximo chat; não iniciar M0009.

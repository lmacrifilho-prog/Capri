# PROMPT DE CONTINUIDADE — CAPRI / M0008

Repositório: https://github.com/lmacrifilho-prog/Capri
Branch ativa: `mission/M0008-conversation-context-history`
PR: https://github.com/lmacrifilho-prog/Capri/pull/7 (Draft; NÃO mesclar sem aprovação humana)
Main/base M0008: `4940282a88f95b113654cf379df26d96cdd484f2`
HEAD de implementação revisado: `97cda074865c5dc298b95acfa02c56bf2a6081f8`
Working tree local: `NOT_VERIFIED` (a integração GitHub não expõe o workspace local).

## Objetivo desta sessão

Retomar e concluir **M0008 — Conversação, contexto e histórico**. Não iniciar outra missão. A M0008 está IN_PROGRESS, com 5/7 AC PASS e dois NOT_VERIFIED no momento da última atualização documental:
- AC-04 — Contexto minimizado e explicável: código e painel acessível implementados; falta confirmar a CI PR #50352323569 no HEAD `97cda074865c5dc298b95acfa02c56bf2a6081f8`.
- AC-07 — Política de exclusão e anexos: bloqueado pela decisão de produto B-002, que continua OPEN.

## Dependências / decisões imutáveis

- M0006 DONE, 6/6 PASS; PR #1 integrada.
- M0007 DONE, 6/6 PASS; PR #6 integrada em `4940282a88f95b113654cf379df26d96cdd484f2`.
- DEC-013: Ollama local, descoberta dinâmica, seleção explícita; sem hot-swap implícito durante requisição.
- DEC-014: LocalMachine para futuros providers autenticados; não habilita providers remotos.
- DEC-015: risco residual M0007 de connect/write síncronos e deadline-bounded aceito.
- DEC-016: contrato Ollama POST /api/chat NDJSON; somente `done:true` conclui; erro/EOF incompleto não promove Completed; sem retry automático; cancelamento local não prova parada instantânea do servidor.
- B-002 OPEN: criptografia adicional do histórico, retenção, backup, retenção/expurgo de backups e exclusão final precisam de decisão explícita de produto. Não implementar exclusão física, purge ou backup recorrente sem decisão aprovada.
- B-007 OPEN: contrato para troca explícita de modelo após startup; não trocar modelo durante request ativo.
- A baseline FR-005 torna persistência e exclusão do histórico local requisito Must. Não classificar AC-07 como N/A sem CR/decisão expressa.

## Implementação existente

- Domain Conversation/Message com IDs, role, conteúdo textual, timestamps e estados Streaming/Completed/Cancelled/Failed.
- Application ConversationService, ConversationRepository port, ContextSnapshot e ConversationCancellation.
- Infrastructure SQLite com migration/checksum, ordenação, reabertura e recuperação de streams interrompidos; adapter Ollama loopback HTTP/NDJSON.
- UI GPUI de histórico, seleção de conversa/perfil Ready, composer, cancelamento, updates progressivos e rótulos de estado.
- Commit `97cda074865c5dc298b95acfa02c56bf2a6081f8` adiciona painel acessível na UI explicando quais mensagens entram no contexto e assert no teste GPUI.
- Apenas mensagens concluídas da conversa selecionada são enviadas; outros chats e estados não concluídos são excluídos. Sem anexos/arquivos. Sem orçamento numérico de tokens.

## Evidências existentes

- `07_STATE/EVIDENCE/M0008/AC-M0008-01.md` … `AC-M0008-07.md`.
- AC-01: `end_to_end_stream_persists_and_reopens_sqlite_conversation` e testes de NDJSON.
- AC-02: `history_order_and_completed_state_survive_reopen`, `interrupted_streams_recover_as_failed_and_not_completed`.
- AC-03: invariantes de transição Domain/Application/Infra/UI.
- AC-05: `end_to_end_cancel_reopens_with_cancelled_partial_message`; parcial Cancelled depois de reabrir SQLite.
- AC-06: falha provider com parcial persistido Failed e geração em background executor.
- AC-04: ContextSnapshot e painel acessível; conferir CI antes do PASS.
- AC-07: sem método delete e sem anexos; B-002 pendente.
- CI #472: https://github.com/lmacrifilho-prog/Capri/actions/runs/50349663451 — 2/2 SUCCESS, 137 testes, Release build e smoke gráfico Win11.
- CI PR #50352323569: https://github.com/lmacrifilho-prog/Capri/actions/runs/50352323569 — confirmar estado final no GitHub e registrar conclusão antes de atualizar AC-04.
- Screenshot do CI #472 é do shell/providers; não representa interação de Conversas. O runner Win11 era ARM64 com executável x64; DPI 96 e `ForegroundActivationGranted=False`.

## Primeiro passo obrigatório

Consultar o resultado final dos dois jobs da CI PR #50352323569. Se ambos forem SUCCESS:
1. Atualizar `AC-M0008-04.md` para PASS e registrar os IDs/logs exatos de job e o SHA `97cda074865c5dc298b95acfa02c56bf2a6081f8`.
2. Atualizar M0008, CURRENT_CONTEXT, PROJECT_STATE e MISSION_BOARD para 6/7 PASS e 1/7 NOT_VERIFIED, mantendo AC-07 aberto.
3. Atualizar PR #7 body com os resultados reais, mantendo Draft.
Se CI falhar, inspecionar log, corrigir o problema, executar novamente e manter AC-04 NOT_VERIFIED até passar.

Depois, concentrar a continuidade em preparar uma proposta de decisão para B-002: alternativas de exclusão, retenção, backups, criptografia e anexos, impactos, recuperação e testes. Não executar exclusão ou retenção até aprovação explícita do responsável do produto.

## Governança e restrições

- Ler README.md, AGENTS.md, AI_RULES.md, QUICK_REFERENCE.md, CURRENT_CONTEXT.md, PROJECT_STATE.md, MISSION_BOARD.md, RISK_REGISTER.md, BACKLOG.md, DECISION_LOG.md, a missão M0008, operating contract, DoD, security rules, human approvals, requirements, V1 scope, acceptance traceability e architecture principles.
- Uma missão ativa por vez. Não iniciar M0009.
- Não afirmar working tree local limpa; permanece NOT_VERIFIED.
- Não adicionar dependências sem justificativa/revisão.
- Não enviar conteúdo de conversa a cloud/provider remoto; manter Ollama loopback.
- Não implementar anexos, tools, browser, auto-sync ou telemetria de conteúdo.
- Não fazer merge, alterar main, publicar release ou fechar PR sem aprovação humana específica.
- Registrar comandos/execuções e resultados reais; não inventar PASS ou evidência.
- No fechamento, revisar diff, atualizar todas as fichas de evidência, estado, board, risco/backlog/decisões, handoff e este prompt. M0008 só pode virar DONE com ACs Must resolvidos e DoD completo.

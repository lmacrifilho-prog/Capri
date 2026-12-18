# Evidência de funcionalidade — Renomear conversa — M0008

**Commit validado:** `1f1de18dce5a152aa6ebb6f7d761e53c043de37c`  
**PR:** https://github.com/lmacrifilho-prog/Capri/pull/7 (Draft)  
**CI:** [#505 — 2/2 SUCCESS](https://github.com/lmacrifilho-prog/Capri/actions/runs/50382768222)

## Implementação

- Application: `ConversationService::rename_conversation` valida ID e título, verifica existência e persiste o novo nome com timestamp monotônico.
- SQLite: atualização condicionada ao timestamp impede sobrescrita por operação obsoleta.
- GPUI: ação Renomear na conversa selecionada, editor no composer existente, salvar/cancelar e Ctrl+Enter.
- Edição bloqueia seleção/criação/exclusão concorrente; gravação tem estado próprio e impede save duplicado.
- Título inválido/erro de storage mantém editor e informa falha.
- Rascunho de mensagem e seleção/cursor são preservados ao cancelar ou concluir.
- Rótulo acessível identifica a conversa em edição.

## Testes

- Application: `service_renames_a_conversation_and_rejects_invalid_titles`.
- SQLite: `renamed_conversation_title_survives_reopen_and_rejects_stale_updates`.
- GPUI: `conversation_rename_uses_the_existing_composer_and_can_be_cancelled`; testa rascunho e seleção do cursor.
- CI #505 executou os grupos Application, SQLite e GPUI nos dois runners Windows.

**Limite:** sem teste manual de teclado/mouse físico na rota Conversas.

**Conclusão:** renomeação da tarefa 6 implementada em Application/SQLite/GPUI; exclusão consta na ficha AC-07.

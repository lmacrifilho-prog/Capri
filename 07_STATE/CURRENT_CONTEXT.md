# Contexto atual da Capri — M0008 em execução

**Atualizado:** 2026-12-18 (America/Sao_Paulo)
**Produto:** Capri 1.0, desktop Rust + GPUI, playbook 2.1.0.
**Repo:** https://github.com/lmacrifilho-prog/Capri
**Main:** 4940282a88f95b113654cf379df26d96cdd484f2 (merge M0007).
**Branch ativa:** mission/M0008-conversation-context-history.
**HEAD inicial:** 4940282a88f95b113654cf379df26d96cdd484f2.
**Working tree local:** NOT_VERIFIED; integração GitHub não expõe workspace local.
**Missão ativa:** M0008; IN_PROGRESS; 0/7 PASS, 7/7 NOT_VERIFIED.

## Dependências concluídas

- M0006 DONE, 6/6 PASS; PR #1 integrada.
- M0007 DONE, 6/6 PASS; PR #6 integrada em 4940282a88f95b113654cf379df26d96cdd484f2.
- CI #423/#425 SUCCESS 2/2; CI #426 pré-merge também 2/2 incluindo smoke Win11 GUI.
- CI pós-merge #429 SUCCESS no Windows x64; GUI Win11 SKIPPED por filtro do evento push.
- DEC-015 aceita R5 de M0007 como risco residual: connect/write síncronos deadline-bounded, não canceláveis no meio.

## Decisões e limites

- DEC-013: Ollama local; modelos descobertos dinamicamente; seleção explícita; nenhum hot-swap implícito.
- DEC-014: LocalMachine para credenciais de futuros providers autenticados; não habilita provider remoto.
- DEC-015: risco residual de cancelamento M0007 aceito.
- B-002 OPEN: criptografia adicional, retenção, backup/restore e política de exclusão. Não implementar delete físico ou purga sem decisão.
- B-007 OPEN: contrato para troca explícita do modelo ativo. Não trocar modelo durante request.
- Sem sync/telemetria de conteúdo por padrão. Não enviar anexos/arquivos automaticamente.

## Inventário técnico inicial

- Workspace: capri-domain, capri-application, capri-infrastructure e capri-desktop.
- Shell GPUI: rota Conversas existe, mas rende estado genérico de Área planejada.
- Domain: identidade do produto e tipos de provider; sem Conversation/Message.
- Application: provider gateway/configuração/teste; sem use case de chat.
- Infrastructure: adapter Ollama de discovery e connection test; sem /api/chat e sem histórico.
- SQLite de perfis: schema v4, rusqlite 0.44.0 bundled; migrations com checksum.
- Nenhum fonte M0008 foi modificado; nenhum teste M0008 executado.

## Primeiro plano

1. Definir contratos Domain para Conversation, Message, role/part, timestamp, IDs estáveis e estados.
2. Definir ports/use cases Application para persistência, envio/stream, cancelamento, recuperação e ContextSnapshot.
3. Contexto: somente mensagens COMPLETED da conversa ativa explicitamente selecionada; sem outros chats, anexos, tools ou browser.
4. SQLite migration forward/checksum e teste reopen; sem delete físico até B-002 ser decidido.
5. Adapter Ollama POST /api/chat NDJSON, erros HTTP/mid-stream, EOF sem done, timeout e cancelamento cooperativo.
6. UI GPUI com perfil Ready explicitamente selecionado, composer e mensagens; I/O no background executor.

## DEC-016 / API Ollama

- POST /api/chat recebe model e messages; REST stream true produz NDJSON.
- Acumular message.content; somente done:true permite Completed.
- Erro mid-stream ou EOF sem done significa falha/incompleto, mesmo HTTP 200.
- Fechar consumo local não prova que a inferência no servidor parou.
- Sem retry automático.
- Fontes: https://docs.ollama.com/api/chat ; https://docs.ollama.com/api/streaming ; https://docs.ollama.com/api/errors.

## Critérios M0008

- AC-01 envio/recebimento ponta a ponta — NOT_VERIFIED.
- AC-02 ordem/consistência após restart — NOT_VERIFIED.
- AC-03 streaming/completed/cancelled/failed distintos — NOT_VERIFIED.
- AC-04 contexto minimizado e explicável — NOT_VERIFIED.
- AC-05 parcial cancelado nunca exibido como completo — NOT_VERIFIED.
- AC-06 falhas não corrompem conversa nem travam UI — NOT_VERIFIED.
- AC-07 política de exclusão e anexos — NOT_VERIFIED; depende de B-002.
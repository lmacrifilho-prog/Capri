# Contexto atual da Capri — M0008 em execução

**Atualizado:** 2026-12-18 (America/Sao_Paulo)
**Produto:** Capri 1.0, desktop Rust + GPUI, playbook 2.1.0.
**Repositório:** https://github.com/lmacrifilho-prog/Capri
**Main/base:** `4940282a88f95b113654cf379df26d96cdd484f2` (M0007 integrada).
**Branch:** `mission/M0008-conversation-context-history`.
**HEAD de implementação revisado:** `97cda074865c5dc298b95acfa02c56bf2a6081f8`.
**Working tree local:** `NOT_VERIFIED`; a integração GitHub não expõe o workspace local.
**PR:** https://github.com/lmacrifilho-prog/Capri/pull/7 — Draft, aberta, não mesclar sem aprovação humana.
**Missão ativa:** M0008 — IN_PROGRESS; 5/7 PASS, 2/7 NOT_VERIFIED.

## Dependências concluídas

- M0006: DONE, 6/6 PASS; PR #1 integrada.
- M0007: DONE, 6/6 PASS; PR #6 integrada em `4940282a88f95b113654cf379df26d96cdd484f2`.
- DEC-013: Ollama local, modelos dinâmicos e escolha explícita; sem hot-swap implícito.
- DEC-014: LocalMachine para futuros providers autenticados; não habilita provider remoto.
- DEC-015: risco residual M0007 de cancelamento connect/write aceito e delimitado.

## Implementação M0008 observada

- Domain: Conversation/Message, IDs validados, partes de texto, estados Streaming/Completed/Cancelled/Failed e invariantes terminais.
- Application: ConversationService, persistência de cada transição, cancelamento compartilhado e ContextSnapshot.
- Contexto: somente mensagens COMPLETED da conversa ativa selecionada; outras conversas e mensagens não concluídas são excluídas com razão; snapshot lista IDs incluídos/excluídos e total de caracteres.
- Infrastructure: SQLite com migration/checksum, histórico ordenado, recuperação de streams interrompidos para Failed preservando parcial; adapter Ollama local POST /api/chat NDJSON.
- Completion: somente evento terminal `done:true` retorna sucesso; erro mid-stream/EOF incompleto preserva parcial como Failed.
- UI: histórico, seleção explícita de perfil Ready, composer, deltas progressivos, cancelamento e estados distintos; I/O executado no background_executor.
- Commit `97cda074865c5dc298b95acfa02c56bf2a6081f8`: painel acessível explica a política de contexto na tela Conversas e o teste GPUI verifica a árvore de acessibilidade.

## Estado dos critérios

| Critério | Estado | Evidência |
|---|---|---|
| AC-01 envio/recebimento | PASS | E2E Service + adapter simulado + SQLite; sem smoke Ollama real nem envio manual GPUI |
| AC-02 ordem/persistência após restart | PASS | SQLite reopen e recuperação de stream interrompido |
| AC-03 estados distintos | PASS | Domain/Application/Infrastructure/UI e testes terminais |
| AC-04 contexto minimizado/explicável | NOT_VERIFIED | lógica e UI implementadas; aguarda CI PR #50352323569 no HEAD |
| AC-05 cancelamento e parcial | PASS | cancel E2E, reopen com Cancelled, transição terminal imutável |
| AC-06 falhas e UI responsiva | PASS com escopo declarado | erro provider parcial persistido; rede/disco fora do render thread; sem fault-injection de disk-full |
| AC-07 exclusão/anexos | NOT_VERIFIED | B-002 OPEN; sem API/UI de delete, sem anexos |

## Riscos e decisões pendentes

- B-002 OPEN: política de exclusão, retenção, criptografia adicional, backup e retenção/expurgo de backup. Não implementar exclusão/purge ou backup recorrente antes de decisão explícita.
- B-007 OPEN: troca explícita do modelo ativo; não trocar modelo implicitamente durante requisição.
- M0008-R2: ainda não houve smoke com instalação real do Ollama do usuário.
- M0008-R3: contexto usa todas as mensagens concluídas da conversa selecionada; não há orçamento/truncamento por tokens.
- M0008-R4: screenshot do Windows 11 valida shell/providers, não interação manual da tela Conversas.
- Sem sync/telemetria de conteúdo; anexos/arquivos não enviados.

## CI conhecida

- CI #472: https://github.com/lmacrifilho-prog/Capri/actions/runs/50349663451 — 2/2 jobs SUCCESS, 137 testes no conjunto, Windows x64 e smoke GUI Win11.
- CI PR do commit `97cda074865c5dc298b95acfa02c56bf2a6081f8`: https://github.com/lmacrifilho-prog/Capri/actions/runs/50352323569 — validar conclusão dos dois jobs antes de promover AC-04 a PASS.
- CI #472 usou HEAD anterior `f4825426faac23826b3a731b8a3d758d953550a2`; screenshot não comprova a tela Conversas.

## Primeiro passo da próxima sessão

1. Confirmar o resultado final da CI PR #50352323569 no HEAD `97cda074865c5dc298b95acfa02c56bf2a6081f8`.
2. Se ambos os jobs passarem, atualizar AC-04 para PASS e registrar os logs; se falhar, corrigir antes de promover.
3. Prosseguir somente com M0008. Resolver B-002 exige decisão explícita de produto; até lá AC-07 permanece NOT_VERIFIED e nenhuma exclusão deve ser implementada.
4. Não mesclar PR #7 sem aprovação humana explícita.

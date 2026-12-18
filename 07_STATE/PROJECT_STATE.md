# Estado persistente do projeto Capri

**Atualizado:** 2026-12-18 (America/Sao_Paulo)  
**Repositório:** https://github.com/lmacrifilho-prog/Capri  
**Main integrada:** `4940282a88f95b113654cf379df26d96cdd484f2` (PR #6 integrada)  
**Branch ativa:** `mission/M0008-conversation-context-history`  
**HEAD final validado pela CI #425:** `4940282a88f95b113654cf379df26d96cdd484f2`  
**HEAD funcional dos testes de provider/lifecycle:** CI pós-merge #429 SUCCESS no runner Windows x64; GUI Win11 SKIPPED por evento push (smoke Win11 pré-merge #426 SUCCESS).  
**PR:** [#6 MERGED](https://github.com/lmacrifilho-prog/Capri/pull/6)

## Estado das missões

- M0003: DONE.
- M0004: DONE.
- M0005: DONE, 6/6 PASS.
- M0006: DONE, 6/6 PASS; PR #1 integrada.
- **M0007: DONE, 6/6 AC PASS; CI #423 e #425 verdes; R5 aceito como risco residual limitado ao worker e registrado na DEC-015.**
- **M0008: IN_PROGRESS — branch `mission/M0008-conversation-context-history`; 5/7 AC PASS, 2/7 NOT_VERIFIED; AC-04 aguarda CI do HEAD e AC-07 bloqueado por B-002.**

## Estado técnico de M0007

| Área | Estado atual |
|---|---|
| Provider/model 1.0 | DEC-013 aprova Ollama local; descoberta dinâmica por ação explícita, sem modelo global fixo |
| Identidade do modelo | SHA-256 de `/api/tags`, ligado a descriptor/perfil/evidência e revalidado |
| Capabilities | Seis campos; apenas declarações explícitas são mapeadas; ausência permanece Unknown |
| Configuração/edição | Validação fail-closed; edição preserva ID, avança revisão e exige novo teste |
| Evidência de conexão | Tipo verificado separado da projeção persistida; Ready transacional somente para evidência atual |
| SQLite | Schema v4, revisão monotônica de perfil/evidência, migração e reabertura cobertas |
| Runtime Windows | SQLite LocalAppData/ACL fail-closed + Ollama local composto no entry point |
| UI Provedores | Descoberta, inventário e ciclo GPUI/SQLite integrado (criar/testar/editar/retestar/desativar/remover) comprovado pela CI #423 |
| Erros/contrato | Classes e mensagens acionáveis; HTTP loopback, timeout e cancelamento cooperativo durante leitura testados |
| Segredos | Debug/DTO redigidos; SQLite guarda referência opaca; auditoria de logs/export/config concluída no escopo M0007; LocalMachine aprovado na DEC-014; testes passaram nas CI #423 e #425 |

## Critérios de aceitação M0007

| Critério | Estado | Evidência |
|---|---|---|
| AC-01 Provider/model enumerado e versionado | **PASS** | DEC-013, descriptor dinâmico, digest, contract tests, CI #50186653669 |
| AC-02 Configuração inválida não é salva/ativada silenciosamente | **PASS** | Teste de rollback após reabertura + ciclo GPUI/SQLite; CI #423 2/2 jobs SUCCESS |
| AC-03 Segredo ausente de logs/export/config plaintext | **PASS** | Auditoria 13 arquivos + Credential Manager LocalMachine/segunda instância + SQLite/Debug/DTO; CI #423 2/2 jobs SUCCESS |
| AC-04 Falhas classificadas com mensagem acionável | **PASS** | HTTP/network/timeout/retryability/sanitização, CI #50186653669 |
| AC-05 Capabilities não presumidas | **PASS** | Teste de mapeamento e round-trip dos seis estados, CI #50186653669 |
| AC-06 Contract tests de sucesso/erro/timeout/cancelamento | **PASS** | TCP loopback, timeout, cancelamento read, UI view-state, CI #50186653669 |

## Última validação de CI — 2026-12-18

- CI #423 (https://github.com/lmacrifilho-prog/Capri/actions/runs/50291432430), HEAD funcional c7e78a2e576440c482e3ecfebc5071e87b670ff5: 2/2 jobs SUCCESS. Em cada runner, 102 testes passaram; os quatro testes dedicados a AC-02/03 foram confirmados nos logs individuais.
- CI #425 (https://github.com/lmacrifilho-prog/Capri/actions/runs/50293771857), HEAD final 3a7b05a647b5d0cec593c81d6a3a524e001f186d: 2/2 jobs SUCCESS (Windows x64 e Windows 11 ARM64). Por runner: 102 testes (33 Application, 18 Desktop/GPUI, 2 Desktop startup, 15 Domain, 34 Infrastructure); Rustfmt, Clippy -D warnings, build release e smoke nativo aprovados.
- O diff entre #423 e #425 altera apenas documentos/estado e um comentário de teste; nenhuma lógica funcional do provider/lifecycle mudou.
- Artefato Win11 #425 ID 17225577600, capri-windows11-desktop-50293771857; janela fechada com ExitCode 0 nos dois runners.
- Fichas individuais de AC-01 a AC-06 permanecem PASS.

## Limitações e gates residuais

1. **M0007-R5 — aceito como risco residual para Capri 1.0:** test_provider_profile executa no background_executor, portanto a renderização GPUI não bloqueia. Cancelamento é observado antes do I/O e durante leitura (poll de 100 ms); connect e write continuam síncronos e deadline-bounded, não interrompíveis no meio. Um cancelamento durante essas chamadas pode manter o worker ocupado até retorno/timeout; resultado tardio não é promovido como evidência válida e OutcomeUnknown é preservado. Uma implementação de transporte verdadeiramente cancelável fica fora do escopo de M0007 e deve ser tratada em missão futura, com testes próprios.
2. A validação gráfica foi Windows 11 ARM64 com executável x64 emulado, DPI 96; não comprova Windows 10 22H2 nem Windows x64 gráfico nativo.
3. O teste LocalMachine cria uma segunda instância do cofre no mesmo contexto de usuário; não faz logoff/login físico ou reinício do Windows. Providers autenticados continuam desabilitados até integração própria.
4. AC-03 cobre o código do aplicativo, não logging interno de dependências, logs do sistema operacional, ferramentas externas de dump ou cópias de memória após falha. Não há export/import, backup de credenciais ou crash dump próprio implementado no runtime inspecionado.

M0007 está **DONE**, com **6/6 critérios PASS**, CI #423/#425 verdes e decisão residual M0007-R5 registrada em DEC-015. O encerramento técnico é registrado na branch da missão; PR #6 permanece Draft, aberta e sem merge, e `main` permanece inalterada até revisão/autorização de merge separada.


## M0008 — início da missão (2026-12-18)

- M0006 DONE, 6/6 PASS; PR #1 integrada.
- M0007 DONE, 6/6 PASS; PR #6 integrada em 4940282a88f95b113654cf379df26d96cdd484f2. DEC-015 aceita R5 com risco residual.
- CI pós-merge #429 SUCCESS no runner Windows x64; job gráfico Win11 SKIPPED pelo evento push. CI #426 pré-merge passou 2/2 incluindo smoke gráfico Win11.
- Branch remota criada a partir do HEAD integrado. Working tree local não está disponível pela integração GitHub: NOT_VERIFIED.
- Rota Conversas é placeholder genérico; não foram encontrados modelos Conversation/Message, repositório de histórico ou adapter de geração. M0007 apenas descobre/testa Ollama.
- B-002 e B-007 continuam OPEN. Sem exclusão irreversível, backup/crypto adicional, anexos ou hot-swap presumido.
- Primeiro passo: contratos Domain/Application para Conversation, Message, status de geração e ContextSnapshot auditável; testes determinísticos antes da UI.


## M0008 — implementação e evidências atualizadas (2026-12-18)

- Branch: `mission/M0008-conversation-context-history`; PR #7 Draft, aberta e sem merge.
- Base: `4940282a88f95b113654cf379df26d96cdd484f2`; HEAD de implementação revisado: `97cda074865c5dc298b95acfa02c56bf2a6081f8`.
- Entregues: Domain Conversation/Message; ConversationService; ContextSnapshot; persistência SQLite/recuperação; adapter Ollama NDJSON; estados/cancelamento; UI de histórico/composer/perfil explícito; explicação acessível da política de contexto.
- Evidência CI #472 no commit anterior `f4825426faac23826b3a731b8a3d758d953550a2`: 2/2 SUCCESS, 137 testes, Release build, ciclo de janela nativa e smoke GUI Win11 ARM64/x64.
- CI PR #50352323569 no HEAD `97cda074865c5dc298b95acfa02c56bf2a6081f8` deve ser confirmada antes de promover AC-04; link: https://github.com/lmacrifilho-prog/Capri/actions/runs/50352323569.
- Estado provisório: AC-01,02,03,05,06 PASS; AC-04 NOT_VERIFIED até CI; AC-07 NOT_VERIFIED por B-002. Total provisório 5/7 PASS.
- Limites: sem smoke Ollama real, sem interação manual da tela Conversas; sem exclusão física, política de retenção/backup ou anexos; sem orçamento numérico de tokens.
- B-002 e B-007 seguem OPEN; main permanece inalterada.

# M0011 — Orquestração de agentes e tarefas

**Fase:** P03  
**Ordem:** 10  
**Estado inicial:** `BLOCKED`  
**Estado atual:** `IN_REVIEW` — implementação, execução paralela segura, hierarquia pai-filho, deadline real, testes, CI e captura Windows 11 concluídos. AC-M0011-01..07 = **7/7 PASS**, revalidados no CI PR #1220 (2/2 SUCCESS) no código `5638c50e8d18983f0640762a092e268dd3ec243b`; 286/286 testes por target. PR #13 continua Draft; revisão formal independente e decisão humana pendentes.  
**Dependências:** M0009, M0010  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Coordenar agentes/tarefas com limites de recursos, estado e delegação controlada.

## 2. Resultado esperado

Orchestrator com task graph, limites, cancelamento, estado observável e recuperação.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: M0009, M0010.

## 5. Tarefas detalhadas

1. Definir entidades Task/AgentRun e estados de execução.
2. Implementar DAG de subtarefas e detectar ciclos.
3. Aplicar budget de tempo/tokens/iterações/concurrency configurável.
4. Delegar apenas contexto e capabilities necessárias.
5. Exigir policy para cada tool call de subagente.
6. Propagar cancelamento e tratar falha parcial.
7. Persistir checkpoints e permitir retomar sem duplicar side effects.
8. Exibir progresso real e resultados no modelo de operação.

## 6. Limites e não objetivos

- Não implementar escopo pertencente a outra missão.
- Não alterar baseline, arquitetura, permissões ou dependências críticas sem registrar decisão/CR.
- Não presumir que API, versão ou serviço funciona sem verificar fonte oficial e testar.
- Não descartar alteração preexistente do usuário.
- Não transformar protótipo, mock ou stub em alegação de funcionalidade pronta.
- Operações externas, destrutivas, privilegiadas, push, merge e publicação seguem `HUMAN_APPROVALS.md`.
- Se o estado real contradisser o plano, documentar a divergência e solicitar decisão apenas se irreversível/material.

## 7. Entregáveis

- Artefato funcional/documental correspondente ao resultado esperado.
- Testes e validações criados/ajustados dentro do escopo.
- Documentação técnica e de uso pertinente.
- Evidência por critério em `07_STATE/EVIDENCE/` ou local rastreável no repo.
- Relatório de execução atualizado neste arquivo.
- Atualização do estado, board, riscos, backlog e próximo prompt.

## 8. Critérios de aceitação

- [x] **AC-M0011-01:** Ciclos e grafos inválidos são rejeitados.
  - Evidência: `07_STATE/EVIDENCE/M0011/AC-M0011-01.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [x] **AC-M0011-02:** Limites de profundidade/concorrência/budget são aplicados.
  - Evidência: `07_STATE/EVIDENCE/M0011/AC-M0011-02.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [x] **AC-M0011-03:** Subagente não herda permissões sem declaração.
  - Evidência: `07_STATE/EVIDENCE/M0011/AC-M0011-03.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [x] **AC-M0011-04:** Cancelamento do pai propaga a filhos.
  - Evidência: `07_STATE/EVIDENCE/M0011/AC-M0011-04.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [x] **AC-M0011-05:** Falha parcial não é reportada como sucesso total.
  - Evidência: `07_STATE/EVIDENCE/M0011/AC-M0011-05.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [x] **AC-M0011-06:** Estado e logs permitem reconstruir operação.
  - Evidência: `07_STATE/EVIDENCE/M0011/AC-M0011-06.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [x] **AC-M0011-07:** Retomada não repete ação não idempotente sem confirmação.
  - Evidência: `07_STATE/EVIDENCE/M0011/AC-M0011-07.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.

## 9. Plano de validação

- Validar cada entregável contra critério associado.
- Executar testes pertinentes em ambiente identificado; não substituir teste real por afirmação.
- Cobrir fluxo positivo, negativo, limites, timeout/cancelamento e regressão quando aplicável.
- Registrar comandos exatos, exit code e resumo de saída; sanitizar dados.
- Se o recurso depender de serviço/credencial indisponível, registrar `NOT_VERIFIED` e impacto.

## 10. Riscos e bloqueios específicos

| ID | Risco | Impacto | Mitigação/evidência | Estado |
|---|---|---|---|---|
| M0011-R1 | Audit e checkpoint são persistidos em transações SQLite separadas | Recuperação após crash | Audit é persistido antes do checkpoint; replay do audit tail é idempotente; lacunas/estados inconsistentes falham fechado. Residual transacional documentado. | MITIGATED — FAIL-CLOSED RESIDUAL |
| M0011-R2 | Evidência incompleta | Falsa conclusão | CI PR #1188 2/2 e captura Agents inspecionada; fichas AC-01..07 atualizadas. | CLOSED — EVIDENCE COMPLETE |

## 11. Relatório de execução

## Relatório de execução — resultado técnico (2026-12-24)

- Data/ambiente: 2026-12-24; GitHub Actions Windows x64 MSVC e Windows 11 Enterprise em host ARM64 com target x64; Rust/Cargo 1.100.1.
- Repo/branch/commit de código validado: `lmacrifilho-prog/Capri`, `mission/M0011-agent-orchestration`, `d0f22708136a5f56b064daf10dc39b239a065374`.
- Resumo: DAG/TaskGraph, scheduler, executor baseado em ChatGenerationAdapter, gateway ToolDispatcher, budgets e permissões restritas, cancelamento, resultados parciais, SQLite audit/checkpoint, restore conservador e UI de progresso/decisão humana.
- Validações: Rustfmt, Clippy `-D warnings`, build Release e 280/280 testes por target; smoke Ollama real 1/1 no x64; smoke da janela nativa e captura Agents no Windows 11. CI PR #1188 / run 51588540255 = 2/2 SUCCESS.
- Captura: artifact 17768923162, PNG 1044×788, SHA-256 `c8272af7858c02881bb38e43e7c672db0cde20179377a7ce2ab6d66b049693e8`; Aprovar/Negar e Retomar separados visíveis; nenhum botão acionado.
- Critérios aprovados: **7/7**. Reprovados: **0**. Não verificados: **0**.
- Riscos residuais: cancelamento cooperativo; audit e checkpoint em stores SQLite separados, mitigados por replay idempotente e restore fail-closed. O runner executa em paralelo somente tarefas prontas com escopos de leitura; tarefas com permissões mutáveis/de rede/desktop são exclusivas. B-008 continua GATED; nenhum grant Sensitive/Destructive.
- Decisões/CRs: nenhum grant sensível; sem merge ou alteração de main. PR #13 Draft, aguardando revisão formal e autorização humana específica de merge.
- Estado final proposto: **IN_REVIEW** — gates técnicos concluídos; governança da PR pendente.
## 12. Encerramento

DoD técnico concluído: critérios obrigatórios 7/7 PASS, CI 2/2, evidência visual e riscos residuais documentados. O estado permanece `IN_REVIEW` até revisão formal do PR #13 e autorização humana específica para mudar o estado da PR/realizar merge. Não converter Draft para Ready nem mesclar nesta atualização.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0011

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0009, M0010) estão `DONE` com evidências. Execute exclusivamente **M0011 — Orquestração de agentes e tarefas**. Objetivo: Coordenar agentes/tarefas com limites de recursos, estado e delegação controlada. Resultado esperado: Orchestrator com task graph, limites, cancelamento, estado observável e recuperação. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.


## Atualização operacional — 2026-12-23

- M0009 permanece DONE por evidência (7/7 AC PASS, CI #567 2/2 SUCCESS).
- M0010 foi encerrada como DONE após aprovação do responsável e merge da PR #9 na branch M0009. Merge commit: `d8e39f2d8d917e51c3e9d94e2aceb7a38fa22c43`.
- Branch desta missão: `mission/M0011-agent-orchestration`, criada a partir do HEAD M0010 `4e5e5cf8bb3a5f7f126f15fef89b23872d177870`, que é ancestral do merge commit de M0010.
- PR #13 Draft: https://github.com/lmacrifilho-prog/Capri/pull/13; base `mission/M0009-controlled-tool-execution`.
- Implementado no primeiro incremento:
  - Domain `TaskId`, `TaskDefinition`, `TaskGraph`, ordenação topológica e rejeição de ciclos, referências ausentes, ciclos hierárquicos, duplicações e escalada de permissões.
  - `TaskBudget` com limites rígidos para profundidade, concorrência, iterações, runtime, contexto e saída.
  - Máquina de estados e decisão de recuperação para side effects desconhecidos/não idempotentes.
  - Application `DelegationScope` com contexto reduzido, permissões em subconjunto e budgets descendentes.
  - `TaskScheduler` com gates de dependências/hierarquia, limite de concorrência e iterações, deadline, cancelamento em cascata, resultado parcial e checkpoints de metadados.
  - Port `TaskCheckpointStore` definido com contrato de persistência atômica e sequenciamento; adapter SQLite ainda não implementado.
- Arquivos criados: `crates/capri-domain/src/tasks.rs`; `crates/capri-application/src/agent_orchestration.rs`.
- Arquivos atualizados: `crates/capri-domain/src/lib.rs`; `crates/capri-application/src/lib.rs`.
- CI #51442832476 falhou em `cargo fmt --all -- --check` no primeiro HEAD; não alcançou Clippy, testes ou build. O diff de rustfmt foi aplicado em commits seguintes. Revalidação do HEAD corrigido ainda pendente.
- AC-M0011-01..07 permanecem `NOT_VERIFIED` até CI completa. Testes iniciais cobrem AC-01/02/03/04/05/07; AC-06 agora tem adapter SQLite com teste de checksum e reabertura de arquivo, mas ainda precisa de trilha de auditoria temporal para reconstruir a operação.
- Próximos passos: aguardar CI PR 2/2; corrigir qualquer falha compilação/Clippy/testes; implementar persistência SQLite transacional de checkpoints e validação de sequência; integrar gateway de tool de agente ao ToolDispatcher sem bypass; ampliar recuperação e auditoria; adicionar evidência individual por AC.
- B-008 permanece GATED. Nenhuma capability sensível foi concedida ou ativada.

## Atualização do primeiro incremento — 2026-12-23

- Gateway de ferramentas adicionado: `DispatcherBackedAgentToolGateway` compara permissões do manifesto com o subconjunto delegado e chama exclusivamente `ToolDispatcher::dispatch`. A bridge de cancelamento compartilha o mesmo atomic flag com `ToolCancellation`.
- `TaskCancellation` propaga cancelamento aos descendentes por hierarquia registrada; o scheduler só marca worker ativo como terminal depois de receber o resultado do worker.
- `TaskScheduler::checkpoint` exige metadados de side effect para todas as tarefas. Ausência retorna `MissingEffectMetadata`, sem assumir `NotStarted`.
- `TaskCheckpoint` rejeita mais de 128 snapshots e attempts acima do limite global; checkpoints armazenam consumo total de tokens da execução.
- `SqliteTaskCheckpointStore` adicionado em `crates/capri-infrastructure/src/sqlite_task_checkpoint_store.rs` e exportado por `lib.rs`. Migração com checksum verificado, transações `Immediate`, sequence monotônica por run, estado/attempts/side effect/retry safety; sem persistir objetivo, prompt, output, secrets ou argumentos brutos.
- Testes adicionados: checksum da migration, round-trip e rejeição de sequência obsoleta em SQLite in-memory, e persistência após fechar/reabrir arquivo SQLite.
- Primeiro HEAD com adapter/formatação teve falhas apenas de `rustfmt`; as correções foram aplicadas. CI PR #51443992591 no HEAD `7377af2f56f599ee80c6152c0eca2a0777027adb` estava em execução na última consulta, Windows x64 + Windows 11 GUI. Nenhum AC promovido a PASS.
- Próxima tarefa para AC-06: adicionar eventos temporais sanitizados de mudança de estado, com correlation/run id, e leitor para reconstrução. A UI de progresso real também permanece fora deste primeiro incremento.

## Atualização de implementação e evidências — 2026-12-23

- **Domain:** `crates/capri-domain/src/tasks.rs` implementa TaskId, TaskDefinition, TaskGraph/DAG, ordenação topológica, ciclos e referências inválidas, profundidade e escalada de permissões; TaskBudget possui limites rígidos; máquina de estados e política de retomada.
- **Application:** `crates/capri-application/src/agent_orchestration.rs` implementa TaskScheduler, cancelamento hierárquico, deadline, resultados parciais, diário de transições, OrchestrationSession, delegação restrita e gateway de ferramentas exclusivamente pelo ToolDispatcher.
- **Approval lifecycle:** estados WaitingApproval/Running/Blocked agora possuem API explícita para decisão humana de aprovar ou negar; negar libera o slot ativo. A aprovação não é inferida do modelo e o broker/UI ainda precisa ser conectado.
- **Tool gateway:** verifica as permissões do manifesto contra o subconjunto delegado e aplica o budget de saída antes da execução; encaminha todas as chamadas pelo ToolDispatcher, compartilhando cancelamento com o executor.
- **Checkpoint:** `SqliteTaskCheckpointStore` grava snapshots sanitizados em SQLite com migração/checksum, `BEGIN IMMEDIATE`, sequência crescente e replay idempotente do mesmo checkpoint após commit ambíguo. Metadados de side effect são obrigatórios; ausência falha fechado.
- **Audit trail:** `SqliteTaskAuditSink` registra eventos append-only com sequência, timestamp, TaskId, estado anterior/novo e tentativas; batch atômico, detecção de lacuna/reordenação, replay idempotente e leitura cronológica. Não grava prompts, outputs, credenciais ou argumentos de ferramenta.
- **OrchestrationSession:** grava a auditoria de `Running` antes de liberar o token ao worker; grava checkpoint depois do flush de eventos. Testes end-to-end usam os dois adapters SQLite no mesmo arquivo e verificam reabertura/reconstrução.
- **Testes de aplicação adicionados:** scheduler journal, session flush-before-start, checkpoint, delegação sem escalada, output budget, aprovação/negar, deadline, cancelamento, concorrência, partial failure e retomada segura.
- **Testes de infraestrutura adicionados:** migração/checksum, atomicidade/monotonicidade de eventos, replay idempotente, lacunas, persistência após reopen, integração completa de OrchestrationSession com audit e checkpoint SQLite.
- **Evidência por critério:** `07_STATE/EVIDENCE/M0011/AC-M0011-01.md` a `AC-M0011-07.md`. As fichas documentam implementação/testes e os gates ainda pendentes; não são declarações de PASS.
- **CI:** no HEAD `e2ecdf047c265d18d97deda73eae4d250646f04d`, o run #51445193952 falhou somente em `cargo fmt --all -- --check`; não chegou a Clippy/testes/build. A formatação foi corrigida. PR CI #51445473294 foi disparada no HEAD `24aefe3437016d62fa49d0b12c142277f0b43a9e`; resultado pendente na última consulta.
- **ACs:** AC-M0011-01..07 = 7/7 `NOT_VERIFIED`; nenhum PASS é promovido antes da CI 2/2, inspeção de logs/artefato e revisão dos gaps.
- **Gaps residuais:** restore completo de sessão após restart (reconstruir scheduler a partir do checkpoint + audit), UI de progresso, conexão do broker de aprovação humana e integração com um executor de agente real ainda não estão concluídos. Não habilitar execução sensível.
- **Governança:** PR #13 continua Draft, base `mission/M0009-controlled-tool-execution`; `main` intacta; B-008 GATED; sem grants Sensitive/Destructive.
- **Budget de tokens adicionado:** `TaskBudget::with_model_token_budget` define teto configurável por execução (default 8.192; hard cap 65.536); `TaskScheduler::reserve_model_tokens` reserva consumo cumulativo apenas para tarefa Running; `TaskProgressSnapshot` mostra consumo/teto; `SqliteTaskCheckpointStore` persiste o total e o teste end-to-end verifica reopen.

## Recuperação após reinício — incremento implementado (2026-12-23)

- Checkpoints agora carregam: `run_id`, sequência de checkpoint, high-water mark do audit (`audit_sequence`), instante inicial da execução, consumo cumulativo de tokens, fingerprint SHA-256 do grafo e fingerprint SHA-256 do budget, além do snapshot sanitizado por tarefa.
- `TaskGraph::fingerprint` vincula identidade, objetivo, pai, dependências e permissões; `TaskBudget::fingerprint` vincula profundidade, concorrência, iterações, tokens, runtime e limites em bytes. Restore recusa qualquer divergência.
- `TaskScheduler::restore` valida correspondência exata de IDs, fingerprint, transições, sequência contínua, tentativas, monotonicidade e teto de tokens. Quando não há checkpoint, exige evento de inicialização para todas as tarefas e recupera o timestamp original a partir do primeiro evento.
- Workers que estavam `Running`/`Cancelling` não são assumidos como encerrados. Estado incerto não idempotente vira `OutcomeUnknown`; o único caminho de retry passa por `confirm_outcome_unknown_retry` (decisão humana explícita). Side effect `NotStarted` pode ser recolocado na fila; `Completed` é restaurado como `Succeeded`.
- Tarefas `WaitingApproval` retornam para um estado de aprovação recuperada e exigem nova decisão humana, sem ocupar slot de worker. Tarefas ainda não iniciadas voltam a `Ready` quando dependências/hierarquia permitem.
- Eventos de auditoria incluem consumo cumulativo de tokens para recuperar gastos ocorridos após o último checkpoint. `SqliteTaskAuditSink` fornece `load_events_after` e `latest_sequence`; checkpoint e audit compartilham a persistência SQLite local.
- O teste de restore SQLite simula queda após `Running` + reserva de tokens; reabre audit/checkpoint, confirma `OutcomeUnknown`, exige confirmação humana, salva um novo checkpoint e reabre novamente para validar fingerprint, tokens e sequência.
- O grafo também rejeita ciclos hierarquia-dependência (pai depende de uma cadeia que contém descendente), evitando deadlock de readiness.
- Estado de aceitação permanece `NOT_VERIFIED` até CI 2/2 no HEAD final e inspeção dos logs/artefatos. Não declarar restore como PASS apenas por testes escritos.

## Atualização operacional — integração de runtime e recuperação (2026-12-23)

- PR #13 permanece Draft, aberta e baseada em `mission/M0009-controlled-tool-execution`; `main` permanece inalterada.
- A composição Windows abre `SqliteAgentRunDefinitionStore` ao lado do journal/checkpoint, registra definições ativas e chama restore na inicialização sem iniciar workers nem restaurar permissões automaticamente.
- O runtime reconstrói a sessão pelo audit/checkpoint. Se a sessão já está terminal, marca a definição como terminal e libera nova execução sem exigir provider antigo; se ainda há trabalho, exige perfil pronto e ação explícita de retomada.
- A tela Agents mostra retomada explícita e separa confirmação de retry para `OutcomeUnknown`. A execução pela UI passa por `ApplicationRuntime::run_agent_tasks`, que também persiste o estado terminal.
- A camada de apresentação foi mantida dentro da fronteira arquitetural: `ToolPermission` e `ToolValue` são expostos pela API Application, sem import direto de Domain na view.
- Testes novos: `active_run_definition_survives_database_reopen_and_terminal_archive` (SQLite em arquivo, fechar/reabrir e arquivar) e `restore_archives_a_terminal_run_without_provider_or_worker` (restore no ApplicationRuntime sem provider/worker para execução concluída).
- CI: runs de commits anteriores foram canceladas ou falharam por gates identificados de Rustfmt/fronteira arquitetural; as correções foram aplicadas. O HEAD final precisa completar Windows x64 e Windows 11 2/2, incluindo build/teste desktop e captura; ainda não declarar sucesso.
- Estado de aceitação: **0/7 PASS; 7/7 NOT_VERIFIED**. Nenhum AC foi promovido. B-008 continua GATED; nenhuma permissão Sensitive/Destructive concedida.


## Preparação de encerramento — 2026-12-24

- **Escopo implementado:** DAG e budgets no Domain; scheduler, delegação restrita, cancelamento, resultado parcial, approval lifecycle, executor de agente, journal e recuperação no Application; stores SQLite de definição da execução, checkpoints e audit trail na Infrastructure; composição Windows e ações de recuperação na tela Agents.
- **Recuperação segura:** bootstrap reabre journal/checkpoint/definição e reconstrói sessão sem iniciar workers nem conceder permissões. Execução retomada exige perfil original e reautorização explícita.
- **Decisão humana pós-restart:** tarefas WaitingApproval agora têm ações individuais de aprovar ou negar. Ambas gravam a transição no journal sem iniciar workers ou conceder permissões. Retomar a execução é uma terceira ação separada. OutcomeUnknown permanece com confirmação específica de retry e aviso de possível duplicação.
- **Testes novos de recuperação:** restore_keeps_unresolved_run_visible_without_provider_or_executor, recovered_waiting_approval_is_requeued_only_by_explicit_resume, recovered_waiting_approval_can_be_denied_explicitly_without_starting_a_worker e restore_archives_a_terminal_run_without_provider_or_worker.
- **Correção de compatibilidade GPUI:** removido o modifier Role::Alert não suportado pela versão pinada de GPUI; o aviso continua apresentado visualmente no cartão de aprovação.
- **CI mais recente:** PR run #1166 no HEAD acima pendente na última consulta. Runs anteriores no HEAD 847bda4 falharam por Role::Alert não suportado; a configuração do cross-linker Windows 11 passou. A nova CI precisa concluir Windows x64 + Windows 11 2/2, incluindo captura GUI.
- **Critérios:** AC-M0011-01..07 permanecem NOT_VERIFIED (0/7 PASS, 7/7 não verificados). Não promover por mera presença de código/testes; promover somente após CI, inspeção dos logs e captura e revisão da evidência de cada AC.
- **Riscos:** R1/R2 mitigados por reconciliação do audit tail e restore fail-closed, ainda sujeitos à validação final; R3 coberto por ações humanas explícitas no ToolDispatcher e na recuperação por tarefa; B-008 permanece GATED e nenhuma permissão Sensitive/Destructive foi concedida; cancelamento do worker continua cooperativo (R4).
- **Governança:** PR #13 permanece Draft, base mission/M0009-controlled-tool-execution; main permanece inalterada. Não marcar missão DONE, não converter PR para Ready e não mesclar antes da conclusão de todos os gates e autorização de merge.


## Revalidação final do executor — CI PR #1203 (2026-12-24)

- HEAD de código validado: `a50d44d01bf554cf2af881ad9f3beb3847e155c8`; CI [run 51597484907](https://github.com/lmacrifilho-prog/Capri/actions/runs/51597484907) terminou **2/2 SUCCESS** (Windows x64 e Windows 11 ARM64 host / x64 target).
- Resultado por target: Application 119, Desktop/GPUI 29, Startup 2, Domain 41, Infrastructure 90 e skill_catalog_import 1 — **282/282 testes**, zero falhas.
- O runner passou a executar tarefas prontas de leitura em paralelo até `max_concurrency`. Permissões WriteWorkspace, NetworkAccess, ClipboardWrite e DesktopInteract tornam a tarefa exclusiva. Transições, reservas de tokens, journal e checkpoint permanecem serializados.
- Testes novos: `runner_executes_independent_ready_tasks_concurrently_within_budget` e `runner_serializes_tasks_with_mutating_or_shared_resource_permissions`; ambos passaram nos dois targets.
- Ollama real: distribuição Windows oficial, modelo `qwen2.5:0.5b`, identidade verificada e streaming `/api/chat` pela Capri — 1/1 PASS no x64.
- Captura Windows 11 artifact [17771744892](https://github.com/lmacrifilho-prog/Capri/actions/runs/51597484907/artifacts/17771744892), visualmente inspecionada. Aprovar/Negar por tarefa e Retomar execução recuperada permanecem controles separados; nenhum foi acionado.
- Evidência: `07_STATE/EVIDENCE/M0011/CI-RUN-51597484907-2026-12-24.md`; fichas AC-M0011-01..07 reancoradas no run #1203.
- M0011 segue `IN_REVIEW`, não `DONE`: revisão formal independente e decisão humana sobre a PR #13 ainda pendentes. PR continua Draft; `main` inalterada; M0012 não iniciada.


## Revalidação final pós-correções — CI PR #1220 (2026-12-24)

- CI [run #1220 / ID 51604853499](https://github.com/lmacrifilho-prog/Capri/actions/runs/51604853499) terminou **2/2 SUCCESS** no commit `5638c50e8d18983f0640762a092e268dd3ec243b`.
- Windows x64 MSVC e Windows 11 Enterprise (host ARM64 / target x64) passaram Rustfmt, Clippy `-D warnings`, testes workspace e Release build.
- Suítes por target: Application 123, Desktop/GPUI 29, Startup 2, Domain 41, Infrastructure 90 e `skill_catalog_import` 1 — **286/286**.
- Quatro novos testes passaram nos dois ambientes: elegibilidade hierárquica após sucesso do pai, bloqueio do filho após falha do pai, execução hierárquica pelo runner e watchdog de deadline durante worker ativo.
- A correção de hierarchy readiness evita bloquear uma filha quando o pai conclui entre ondas de agendamento. O watchdog aplica o runtime budget durante execução e retorna timeout depois de o executor cooperativo confirmar encerramento.
- Ollama Windows oficial + `qwen2.5:0.5b`, identidade e streaming real `/api/chat`: 1/1 PASS no x64. Build Release e ciclo de janela nativa passaram.
- Artifact Windows 11 [17776398316](https://github.com/lmacrifilho-prog/Capri/actions/runs/51604853499/artifacts/17776398316), 21 arquivos. ZIP SHA-256 `89da7157ff9531f63eb11464eee442a68beb5d21139604772fa8106632950dac`. Captura Agents Recovery 1044×788, SHA-256 `c8272af7858c02881bb38e43e7c672db0cde20179377a7ce2ab6d66b049693e8`; aprovação/negação individuais e retomada separada visíveis, nenhum controle acionado.
- Evidência central: `07_STATE/EVIDENCE/M0011/CI-RUN-51604853499-2026-12-24.md`; AC-M0011-02 reancorado no novo comportamento.
- **AC-M0011-01..07 permanecem 7/7 PASS.** M0011 continua `IN_REVIEW`, não `DONE`, até revisão independente formal da PR #13 e decisão humana.
- Limites residuais: cancelamento cooperativo e audit/checkpoint em stores SQLite separados; replay idempotente e restore fail-closed permanecem mitigadores. B-008 GATED; nenhum grant Sensitive/Destructive.
- PR #13 continua Draft e não mesclada; `main` permanece inalterada; M0012 não iniciada.

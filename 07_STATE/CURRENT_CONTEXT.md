# Contexto atual da Capri

Atualizado em 2026-12-24 (America/Sao_Paulo). Repositório: https://github.com/lmacrifilho-prog/Capri

## Snapshot operacional vigente
- Missão ativa: **M0011 — Orquestração de agentes e tarefas** (`IN_PROGRESS`).
- M0010: **DONE — 100%, 7/7 AC PASS**; PR #9 merged no destino `mission/M0009-controlled-tool-execution` em 2026-12-23; merge commit `d8e39f2d8d917e51c3e9d94e2aceb7a38fa22c43`.
- M0011 branch: `mission/M0011-agent-orchestration`; PR #13 Draft, base `mission/M0009-controlled-tool-execution`.
- HEAD M0011 confirmado no início desta consolidação: f72b3dcef6679ac3950748e0d7f914c451689e72; branch atual e blob SHAs devem ser reconferidos antes de qualquer escrita concorrente.
- M0009 branch atual inclui M0010 pelo merge commit acima; PR #8 permanece Draft/não mesclada. PR #7 (M0008) também permanece Draft/não mesclada.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- PR #9 fechada/merged. CI PR do HEAD documental M0010 #51433059000: 2/2 SUCCESS (Windows x64 e Windows 11 GUI).
- CI M0011: PR run #1166 no HEAD de código 0d66e80f8bf32bb897d56388899c678572e6b778 foi disparada em 2026-12-24 e estava pendente na última consulta. Houve correções posteriores de compatibilidade GPUI e aprovação/negação individual; exigir uma nova CI 2/2 no HEAD final após essas alterações.
- Implementação M0011 abrangente: Domain `tasks.rs`; Application `agent_orchestration.rs` com TaskScheduler, OrchestrationSession, audit journal, approval lifecycle e DispatcherBackedAgentToolGateway; Infrastructure `sqlite_task_checkpoint_store.rs` e `sqlite_task_audit_sink.rs`.
- Implementado: DAG/dependencies, budgets rígidos, permissions subset, gateway pelo ToolDispatcher, cancelamento hierárquico, deadline, partial outcome, decisão segura de retomada, checkpoint sanitizado e audit trail append-only/cronológico.
- OrchestrationSession persiste o evento `Running` antes de entregar o token ao worker e grava checkpoint após flush do audit. Append audit e save checkpoint exatos são idempotentes para repetição após commit ambíguo.
- Testes escritos: grafos/ciclos, budgets, permissões, concorrência, deadline, approval decision, cancelamento, partial outcome, resume decisions, checkpoint, audit batch/reopen, session end-to-end nos dois adapters SQLite.
- M0011 ACs: 0/7 PASS; 7 NOT_VERIFIED. Fichas individuais em `07_STATE/EVIDENCE/M0011/AC-M0011-01.md` até `AC-M0011-07.md`.
- CI: #51445193952 falhou somente em Rustfmt no HEAD `e2ecdf047c265d18d97deda73eae4d250646f04d`; correções aplicadas. PR CI #51445473294 no HEAD `24aefe3437016d62fa49d0b12c142277f0b43a9e` pendente na última consulta. Não declarar PASS até 2/2 SUCCESS, logs e artefato inspecionados.
- Atualização de implementação: restore/resume após restart, painel de progresso, aprovação/negação humana de tarefas recuperadas e executor de agente real já foram conectados. Restam validação CI 2/2 do HEAD final, inspeção da captura Windows 11 e revisão dos sete ACs.
- B-008 continua GATED: nenhum grant Sensitive/Destructive; nenhuma tool sensível ativa.
- Working tree local NOT_VERIFIED; alterações desta sessão foram feitas pela integração GitHub na branch remota.

## Evidência técnica decisiva
- CI PR #760 / run 51419749656: **2/2 SUCCESS** em Windows x64 MSVC e Windows 11 Enterprise (host ARM64, target x64).
- Ambos os targets passaram Rust 1.100.1, Rustfmt, Clippy workspace -D warnings, testes --all-targets --locked e Release build --locked.
- Contagens por target: Application 78/78; Desktop/GPUI 28/28; Startup 2/2; Domain 30/30; Infrastructure 67/67; skill_catalog_import 1/1.
- B-009: integração de diretório real → reader → SQLite → reopen → ImportedInactive; executor zero, PASS.
- B-010/M0010-R7: handle-relative traversal, no-follow, validação do handle aberto, leitura pelo mesmo handle, limite durante enumeração. Testes de handle substituído, symlink race Unix, symlink/FIFO Unix, symlink/junction Windows e limite passaram. PASS.
- M0010-R2: captura inspecionada no artefato #17701510294. Screenshot 1044×788, SHA-256 e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418; painel de revisão e os botões Aprovar/Negar aparecem integralmente; fixture ImportedInactive.
- Evidência consolidada: 07_STATE/EVIDENCE/M0010/CI-RUN-51419749656-2026-12-23.md; fichas AC-M0010-01..07 atualizadas; DoD atualizado.

## Pendências autorizadas e limites
- **B-011/R-011:** encerrados pela DEC-019. A visibilidade pública está aceita, não é requisito e não bloqueia a missão. Não alterar a configuração.
- PR #9 segue Draft, aberta, sem merge; revisão formal de prontidão não registrada.
- B-008 segue GATED; nenhum grant Sensitive/Destructive e nenhuma tool sensível ativa.
- Cancelamento do executor é cooperativo; risco residual aceito.
- cargo audit/SBOM não foram executados; não declarar PASS.

## Governança
- Main inalterada; não mesclar PR #9 nesta etapa.
- Gates técnicos AC-M0010-01..07 PASS; B-011 N/A_APPROVED pela DEC-019. M0010 permanece **IN_REVIEW** por B-012 (migração SQLite v2 ainda em CI) e revisão formal humana do PR #9.
- Não iniciar M0011 antes de fechar essas pendências.


## Atualização vigente — 2026-12-23, após DEC-019 e correção B-012

- Branch M0010: `mission/M0010-skill-system`; HEAD: `62c20d0aa83f6b32156d4897d43e9cbbd766f29e`.
- PR #9 continua aberta, Draft, não mesclada; head `62c20d0aa83f6b32156d4897d43e9cbbd766f29e`; base `mission/M0009-controlled-tool-execution`.
- DEC-019 supersede a obrigação de repositório privado da DEC-004 para este repositório. B-011 = N/A_APPROVED; R-011 = CLOSED. Não alterar visibilidade.
- AC-M0010-01..07 permanecem PASS na CI #760 (2/2). B-009 PASS e B-010 PASS.
- B-012/M0010-R8: migração SQLite v2 implementada para alinhar persistência ao limite Domain de 96 caracteres; teste de migração v1 com dados preexistentes e gravação de ID máximo. CI #51425758599 (pull_request) e #51425747105 (push) foram disparadas no commit atual; resultado ainda pendente neste snapshot.
- B-008 segue GATED: não conceder permissões Sensitive/Destructive e não ativar tools sensíveis.
- `cargo audit` e SBOM permanecem no gate M0017, conforme decisão registrada; não são declarados executados ou PASS nesta missão.
- Não fazer merge, não alterar `main` e não iniciar M0011 neste estágio. Revisão formal independente do PR #9 ainda não registrada.


## Snapshot vigente — após CI PR #51429298118 (2026-12-23)

- Missão: M0010 — Sistema de Skills; estado **IN_REVIEW — gates técnicos completos, decisão formal de PR pendente**.
- Branch `mission/M0010-skill-system`; HEAD de código validado: `8ff51caf297c1dd12580e220d85225abfbebd47d`.
- PR #9: aberta, Draft, não mesclada; head SHA idêntico ao código validado; base `mission/M0009-controlled-tool-execution`.
- CI pull_request #51429298118 e push #51429280224: ambos **SUCCESS**; PR CI 2/2 SUCCESS (Windows x64 + Windows 11 GUI).
- Por target: Application 78/78; Desktop/GPUI 28/28; Startup 2/2; Domain 30/30; Infrastructure 71/71; skill_catalog_import 1/1. Rustfmt, Clippy -D warnings, workspace tests e Release build passaram.
- B-012/M0010-R8 = RESOLVED/PASS; migrações SQLite V1/V2 imutáveis; V3 aceita JSON até 1 MiB; quatro regressões de migração/checksum/round-trip passaram. Evidência em `CI-RUN-51429298118-2026-12-23.md`.
- AC-M0010-01..07 = 7/7 PASS; B-009 PASS; B-010/M0010-R7 PASS; M0010-R2 PASS.
- Artefato #17704905129 inspecionado: PNG 1044×788, DPI 96, SHA-256 `e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418`; painel e botões Aprovar/Negar completos. Fixture inativa; nenhum clique de decisão, grant ou execução.
- DEC-019: visibilidade pública aceita; B-011 N/A_APPROVED; R-011 CLOSED.
- Main permanece `4940282a88f95b113654cf379df26d96cdd484f2`; não houve merge nem alteração.
- B-008 continua GATED; nenhum grant Sensitive/Destructive. `cargo audit`/SBOM continuam atribuídos ao gate M0017, não executados aqui.
- PR #9 ainda não tem review formal independente. Não converter Draft para Ready, não mesclar e não iniciar M0011 sem decisão explícita.

## Handoff operacional atual — M0011

- M0010 foi encerrada por merge autorizado da PR #9. Não repetir o merge nem alterar main.
- M0011 está ativa, branch `mission/M0011-agent-orchestration`, PR #13 Draft.
- Preserve trabalho concorrente: confirme HEAD e arquivos antes de editar. Nunca sobrescreva commits de outros agentes.
- O primeiro incremento ainda não está aprovado: a CI inicial falhou em Rustfmt. Não promova ACs antes de CI 2/2 e inspeção de evidência.
- Arquivos criados/alterados: `crates/capri-domain/src/tasks.rs`, `crates/capri-application/src/agent_orchestration.rs`, `crates/capri-domain/src/lib.rs`, `crates/capri-application/src/lib.rs`, missão M0011, board, project state e este contexto.

## Handoff mais recente — 2026-12-23

- HEAD inicial do último ciclo de formatação: `24aefe3437016d62fa49d0b12c142277f0b43a9e`; a branch avançou depois por atualização da missão/board/project state. Antes de qualquer escrita, consultar branch head e blobs para preservar agentes paralelos.
- PR #13 permanece Draft, aberta e base M0009; não fazer merge sem solicitação específica posterior.
- Main continua `4940282a88f95b113654cf379df26d96cdd484f2`.
- CI do HEAD `e2ecdf047c265d18d97deda73eae4d250646f04d` falhou exclusivamente em Rustfmt; diffs aplicados em `agent_orchestration.rs`, `sqlite_task_audit_sink.rs` e `sqlite_task_checkpoint_store.rs`. CI PR #51445473294 foi disparada no HEAD `24aefe3437016d62fa49d9d12c142277f0b43a9e` (verificar SHA no GitHub; resultado não confirmado).
- Não promover ACs: 7/7 NOT_VERIFIED. Evidências individuais em `07_STATE/EVIDENCE/M0011/` descrevem implementação, testes e gates pendentes.
- Gaps: scheduler restore a partir de checkpoint + audit após restart; visual progress; human approval broker UI; agent runtime/executor real. B-008 GATED, sem permissões Sensitive/Destructive.

## Preparação atual de encerramento — 2026-12-24

- PR #13 continua Draft e aberta, base mission/M0009-controlled-tool-execution. M0011 permanece IN_PROGRESS, 0/7 AC PASS e 7/7 NOT_VERIFIED.
- A recuperação persistente está integrada ao bootstrap Windows, ApplicationRuntime e Agents UI. Restore não inicia workers nem restaura permissões; resume exige perfil original e permissões reautorizadas.
- Para WaitingApproval recuperado, UI agora expõe aprovar e negar por tarefa; ambas as ações registram no journal e não iniciam workers. Resume é separado. OutcomeUnknown exige confirmação individual para retry.
- Última falha de compilação identificada: GPUI não reconhecia Role::Alert em Div. Modifier removido; nova CI no HEAD final ainda precisa confirmar build, testes e captura.
- B-008 continua GATED; nenhuma permissão Sensitive/Destructive ou ferramenta sensível ativa. Main continua inalterada.
- Não marcar DONE, não mover PR para Ready e não mesclar antes de 2/2 CI, inspeção de logs/captura e revisão de todos os ACs; merge depende de autorização humana.

## M0011 — validação final técnica (2026-12-24)

- CI PR #1188 / run 51588540255 terminou **2/2 SUCCESS** no código `d0f22708136a5f56b064daf10dc39b239a065374`: Windows x64 MSVC e Windows 11 Enterprise em host ARM64 com target x64; Rust/Cargo 1.100.1.
- Rustfmt, Clippy `-D warnings`, testes workspace e Release build passaram nos dois jobs. Suítes por target: Application 117, Desktop/GPUI 29, Startup 2, Domain 41, Infrastructure 90 e `skill_catalog_import` 1 — **280/280 testes**; smoke de toolchain 1/1. No job x64, integração Ollama real 1/1.
- Artifact Windows 11: 17768923162; ZIP SHA-256 `cddfb2c0bbf4679ca0790c9dd45371a925e82e39f1fb030930c7bc6ef5f267da`. Captura Agents 1044×788, DPI 96, PNG SHA-256 `c8272af7858c02881bb38e43e7c672db0cde20179377a7ce2ab6d66b049693e8`; foreground activation não foi concedida, então o HWND verificado foi capturado via PrintWindow.
- Inspeção visual confirmou WaitingApproval recuperado, Aprovar/Negar individuais e Retomar separadamente visíveis. Nenhum botão foi ativado.
- **AC-M0011-01..07: 7/7 PASS.** Evidência detalhada em `07_STATE/EVIDENCE/M0011/CI-RUN-51588540255-2026-12-24.md`.
- Limitações: runner executa tarefas prontas sequencialmente por opção conservadora; cancelamento é cooperativo; audit e checkpoint são stores SQLite separados, com replay idempotente e restore fail-closed.
- B-008 continua GATED; nenhum grant Sensitive/Destructive. PR #13 continua Draft e aberta; main permanece `4940282a88f95b113654cf379df26d96cdd484f2`. M0011 permanece `IN_REVIEW` até revisão formal/decisão de merge; nada foi mesclado.

## Snapshot vigente — após CI #1203 (2026-12-24)

- Missão ativa: **M0011 — Orquestração de agentes e tarefas**, estado **IN_REVIEW**, 7/7 AC PASS revalidados.
- Branch: `mission/M0011-agent-orchestration`; PR #13 aberta, Draft, base `mission/M0009-controlled-tool-execution`. Código validado: `a50d44d01bf554cf2af881ad9f3beb3847e155c8`.
- CI [#1203 / run 51597484907](https://github.com/lmacrifilho-prog/Capri/actions/runs/51597484907): **2/2 SUCCESS**; Windows x64 MSVC e Windows 11 Enterprise em host ARM64 / target x64; Rust/Cargo 1.100.1.
- Por target: Application 119, Desktop/GPUI 29, Startup 2, Domain 41, Infrastructure 90 e skill_catalog_import 1 — **282/282 testes**. Rustfmt, Clippy `-D warnings`, workspace tests e Release build passaram.
- O runner agora executa em paralelo apenas tarefas prontas com escopos de leitura, respeitando `max_concurrency`. Permissões de escrita, rede, clipboard write e interação desktop são exclusivas. Testes novos de paralelismo/isolamento passaram nos dois targets.
- Transições, reservas de tokens, journal e checkpoint continuam serializados; panic de worker é `OutcomeUnknown`, sem retry automático.
- Ollama Windows oficial + `qwen2.5:0.5b` + identidade e streaming real `/api/chat`: 1/1 PASS no x64.
- Artifact Windows 11 [17771744892](https://github.com/lmacrifilho-prog/Capri/actions/runs/51597484907/artifacts/17771744892) inspecionado. Agents screenshot 1044×788/DPI 96; Aprovar/Negar individuais e Retomar separado; nenhum controle de decisão foi acionado. Foreground activation não concedida; captura via PrintWindow do HWND verificado.
- Evidência: `07_STATE/EVIDENCE/M0011/CI-RUN-51597484907-2026-12-24.md`; fichas AC-M0011-01..07 atualizadas.
- Riscos residuais: cancelamento cooperativo; audit e checkpoint em dois stores SQLite, mitigados por replay idempotente e restore fail-closed; B-008 permanece GATED.
- PR #13 permanece Draft e sem merge; `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`. Revisão formal independente e decisão humana de merge pendentes. Não iniciar M0012 nesta etapa.


## Snapshot vigente — após CI #1220 (2026-12-24)

- Missão ativa: **M0011 — Orquestração de agentes e tarefas**, estado **IN_REVIEW**, 7/7 AC PASS revalidados.
- Branch `mission/M0011-agent-orchestration`; PR #13 Draft, aberta, não mesclada; base `mission/M0009-controlled-tool-execution`. Código validado: `5638c50e8d18983f0640762a092e268dd3ec243b`.
- CI [#1220 / run 51604853499](https://github.com/lmacrifilho-prog/Capri/actions/runs/51604853499): **2/2 SUCCESS** em Windows x64 e Windows 11 Enterprise host ARM64 / target x64. Rustfmt, Clippy, workspace tests e Release build passaram.
- Por target: Application 123, Desktop/GPUI 29, Startup 2, Domain 41, Infrastructure 90, skill_catalog_import 1 — **286/286**.
- Correções validadas: filho permanece elegível após pai Succeeded e bloqueia após falha do pai; watchdog do runner impõe deadline durante execução e sinaliza cancelamento. Quatro testes novos passaram em ambos os targets.
- Ollama oficial + `qwen2.5:0.5b`, identidade verificada e streaming `/api/chat`: 1/1 PASS no x64.
- Windows 11: build Release, janela nativa e Agents Recovery smoke passaram; artifact [17776398316](https://github.com/lmacrifilho-prog/Capri/actions/runs/51604853499/artifacts/17776398316) inspecionado. Captura 1044×788 mostra Aprovar/Negar individuais e Retomar execução recuperada separados; nenhum botão acionado.
- Evidência: `07_STATE/EVIDENCE/M0011/CI-RUN-51604853499-2026-12-24.md`; AC-M0011-02 reancorado no run #1220.
- Riscos: cancelamento cooperativo; audit/checkpoint em stores SQLite separados com replay idempotente e restore fail-closed. B-008 GATED; nenhum grant Sensitive/Destructive.
- Main permanece `4940282a88f95b113654cf379df26d96cdd484f2`. Revisão formal independente e decisão humana da PR #13 ainda pendentes. Não iniciar M0012 automaticamente.


## CONTEXTO VIGENTE — M0013 (2027-01-01 (snapshot remoto desta sessão; America/Sao_Paulo, UTC−03:00))

- Tipo de handoff: `MISSION_INCOMPLETE`. Missão ativa e única: M0013 — Computer Use — inspeção somente leitura; estado `IN_PROGRESS`, 0/6 AC PASS e 6/6 `NOT_VERIFIED`.
- Produto Capri 1.0: Rust + GPUI, camadas Domain/Application/Infrastructure/Desktop; preservar `#![forbid(unsafe_code)]`, Policy Engine deny-by-default, fail-closed e princípio read-only nesta missão. Windows 10 22H2 é alvo de compatibilidade; Windows 11 é alvo secundário.
- Repositório exclusivo: https://github.com/lmacrifilho-prog/Capri. `main` = `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- Integração: PR #38 Draft, `mission/M0013-computer-use-read-only-isolated` → base M0009, head `246057218530243df0738c1962e5cb8cd51e60cf`; run #1964 / `53212481787` em andamento nos jobs Windows x64 e Windows 11.
- Correção empilhada: PR #39 Draft, `fix/M0013-worker-queue-contention` → base branch da PR #38, head `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`; run #1965 / `53213119464` em andamento nos jobs Windows x64 e Windows 11.
- PR #37 continua Draft na branch legada acumulada; não é a origem correta de M0013. PRs #34/#35 e #32 permanecem abertas para outros escopos; não as alterar. M0012 não é dependência de M0013 e não deve ser reaberta.
- Alteração nova: PR #39 separa fila cheia (`Busy`, worker saudável) de canal desconectado (`WorkerUnavailable`, worker marcado indisponível), com dois testes unitários. Sem APIs de input/mutação adicionadas.
- Limitações: UIA real e captura real ainda não implementadas; `inspect_window` e `capture_window` seguem `Unsupported`; OCR, composition root GPUI e prova real de ausência de input/side effects pendentes.
- Testes locais Cargo nesta sessão: NÃO EXECUTADOS; workspace local não montado. CI remota em execução, sem conclusão observada. Working tree local: `NOT_VERIFIED`.
- Arquivos de estado atualizados nesta sessão: `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md`, `07_STATE/RISK_REGISTER.md`, esta cápsula, missão M0013, prompts de continuidade, evidência e handoff.
- Próximo passo: reconciliar heads/PRs; consultar logs finais #1964 e #1965; somente registrar resultados comprovados. Depois revisar diffs/artefatos e continuar M0013 sem ampliar escopo nem tocar em main.


## Reconsulta final — CI #1964 e #1967 (2027-01-01)

- PR #38: GUI Windows 11 job SUCCESS, captura de janela e upload concluídos; job x64 ainda em andamento na última observação. Workflow #1964 segue `in_progress`.
- PR #39: #1965 e #1966 canceladas; run #1967 está em andamento nos jobs Windows x64 e Windows 11, head atual da branch `3b86cb149b0d8db00c7e86b5ba794659ff6691f3`.
- Nenhum teste Cargo local executado; workspace não montado. Working tree local `NOT_VERIFIED`.
- Missão ativa permanece M0013, `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED. Não reabrir M0012 e não mesclar PRs.

## Snapshot operacional atualizado — CI #1960/#1964 (2027-01-01)

- Repositório exclusivo: lmacrifilho-prog/Capri; main = 4940282a88f95b113654cf379df26d96cdd484f2, inalterada.
- M0013 segue missão ativa: IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED; M0003/M0004/M0009 concluídas; M0012 não é dependência e não foi reaberta.
- PR #38 Draft: branch mission/M0013-computer-use-read-only-isolated, head 246057218530243df0738c1962e5cb8cd51e60cf, base M0009. CI #1964 terminou 2/2 SUCCESS (Windows x64 + Windows 11 GUI). O run #1960 também foi SUCCESS x64 no SHA anterior 2ece88a; compare identificou somente 8 arquivos Markdown diferentes.
- CI #1964: 305 testes workspace sem falhas, fmt, Clippy -D warnings, Release build, Ollama real 1/1, janela nativa e captura GUI. Artefato Windows 11 ID 18429994806; Agents Recovery screenshot inspecionado. Evidência em 07_STATE/EVIDENCE/M0013/CI-RUN-1960-1964-SUCCESS-2027-01-01.md.
- PR #39 Draft: head documental 858113c5adae7a53dbfdca0fe46e4270b92bd8e8, código testado pelo run #1967 no SHA 3b86cb1; Windows x64 in_progress, Windows 11 job cancelado. Logs x64 retornam BlobNotFound; aguardar conclusão/novo GUI.
- Testes Cargo locais: NÃO EXECUTADOS; workspace não montado. Working tree local: NOT_VERIFIED.
- Próximo passo: completar CI específica da PR #39, depois continuar a fatia UIA read-only na mesma M0013. Não mesclar, não tocar em main e não mover Draft para Ready.



## Pesquisa técnica da próxima fatia UIA — 2027-01-01

- Plano técnico persistido em 07_STATE/EVIDENCE/M0013/UIA-READONLY-IMPLEMENTATION-PLAN-2027-01-01.md. Nenhuma dependência ou código UIA foi adicionado nesta sessão.
- A API windows 0.62.2 chama vários métodos IUIAutomation como unsafe; não usar diretamente sob forbid(unsafe_code).
- Wrapper candidato uiautomation 0.25.1: new_direct deve ser chamado no worker COM MTA existente; UIAutomation/UIElement/UITreeWalker são !Send/!Sync; a API ainda inclui click, send_keys, set_focus e try_focus, então tudo deve ficar privado a Infrastructure e somente getters/read tree podem ser chamados.
- Usar default-features=false, não habilitar input/control/pattern/clipboard/dialog/process/screenshot/event. A dependência adiciona chrono e uiautomation_derive ao lock; Cargo deve gerar Cargo.lock no ambiente Windows. Não editar lock manualmente.
- A fatia UIA só deve iniciar após validação completa da PR #39 / run #1968. M0013 permanece 0/6 PASS e 6/6 NOT_VERIFIED.

## Snapshot operacional — CI #1965 tentativa 3 (2027-01-01)

- Repositório oficial lmacrifilho-prog/Capri. main = 4940282a88f95b113654cf379df26d96cdd484f2, inalterada.
- M0013 segue ativa, IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED. M0003/M0004/M0009 concluídas; M0012 não é dependência.
- PR #38 Draft: CI #1964 concluiu 2/2 SUCCESS (Windows x64 e Windows 11). Evidência 305 testes, fmt, Clippy, Release, Ollama 1/1, janela nativa e captura no artefato 18429994806.
- PR #39 Draft: código de queue fix 09925182d8a9c901e5a7d517618c2f7bbfbbeba3; HEAD documental 858113c5adae7a53dbfdca0fe46e4270b92bd8e8.
- CI #1965 tentativa 3 / run 53213119464: x64 job 164791500836 e Windows 11 job 164791500395 em execução. Setup/toolchain concluídos; x64 workspace validation e Windows 11 build/test ativos. Não existe resultado final.
- Compare 09925182→858113c confirma 16 commits/9 arquivos Markdown somente; code paths Application/Infrastructure não mudaram.
- PR #40 Draft contém evidência CI e plano de implementação UIA. Não alterar main/PR #39 enquanto a CI está em andamento.
- Testes Cargo locais: NÃO EXECUTADOS; workspace local não montado. Working tree local NOT_VERIFIED.


### Reconsulta operacional — 2027-01-01 (após nova consulta aos jobs e logs)

- Repositório confirmado via GitHub: `lmacrifilho-prog/Capri`; default branch `main`. O commit resolvido de `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- PR #38: aberta/Draft; CI #1964 confirmada em 2/2 SUCCESS (x64 e Windows 11 GUI).
- PR #39: aberta/Draft; head documental `858113c5adae7a53dbfdca0fe46e4270b92bd8e8`; o código validado pela tentativa corrente é `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`.
- CI #1965 tentativa 3 / run `53213119464`: jobs x64 `164791500836` e Windows 11 `164791500395` continuam `in_progress`. Steps ativos: validação workspace x64 e build/test Windows 11; captura/upload GUI ainda pendentes.
- Logs dos dois jobs retornaram `BlobNotFound`; artefatos ainda não listados. Nenhum PASS/FAIL pode ser inferido desta indisponibilidade.
- Revisão estática do diff #39: alteração de fila limitada; `Full → Busy` sem marcar worker indisponível e `Disconnected → WorkerUnavailable` com marcação. Os dois testes unitários estão presentes; não foram adicionadas operações de input.
- `inspect_window` e `capture_window` seguem explicitamente `Unsupported`. Dependência UIA não adicionada; nenhum novo teste de integração executado localmente.
- Testes Cargo locais: NÃO EXECUTADOS; workspace não montado. M0013 continua `IN_PROGRESS`, 0/6 PASS e 6/6 NOT_VERIFIED. Não alterar `main`, não mesclar e não mover PRs de Draft.

### Reconsulta CI #1965 — resultado parcial Windows 11 (2027-01-01)

- Job Windows 11 GUI `164791500395` concluiu **SUCCESS**; captura e upload produziram artefato `18432106762` (ZIP SHA-256 `e4e378a07299d377a820b6c23d0bcc07ed9583ed6b2f3432713b25b3846aefb1`).
- Capturas Agents Recovery, Skills Review e visão geral inspecionadas; dimensões 1044×788, 1044×788 e 1040×759; metrics registram DPI 96 e foreground activation false.
- O smoke navega a UI Capri por Tab/Enter. Isso não prova ausência de input no adapter Computer Use e não promove nenhum AC M0013.
- Job Windows x64 `164791500836` continua `in_progress`; logs retornam `BlobNotFound`; workflow #1965 ainda sem conclusão.
- M0013 continua `IN_PROGRESS`, 0/6 PASS, 6/6 NOT_VERIFIED. Cargo local não executado.


### Resultado final da CI #1965 — correção da fila validada

- Run #1965 / `53213119464`: **2/2 SUCCESS** (Windows x64 e Windows 11 GUI).
- x64: fmt, Clippy `-D warnings`, checks arquiteturais/`forbid(unsafe_code)`, 307 testes workspace (0 falhas), Release build, smoke real Ollama 1/1 e lifecycle da janela concluídos.
- Windows 11: build/test, captura e upload do artifact `18432106762` concluídos. ZIP SHA-256 `e4e378a07299d377a820b6c23d0bcc07ed9583ed6b2f3432713b25b3846aefb1`.
- SHA validado `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`; 16 commits posteriores no HEAD documental #39 mudam somente Markdown.
- Correção da fila Busy/WorkerUnavailable CI-VALIDATED. M0013 segue 0/6 PASS e 6/6 NOT_VERIFIED; UIA e captura real ainda não implementadas.
- Testes Cargo locais: NÃO EXECUTADOS.


## Handoff atual — implementação UIA M0013

- M0013 continua a missão ativa; M0003/M0004/M0009 DONE por evidência; M0012 não é dependência.
- PR #39 / CI #1965 foi concluída 2/2 SUCCESS (x64 e Windows 11); 307 testes x64 sem falhas, fmt, Clippy -D warnings, arquitetura/forbid unsafe, Release, Ollama real 1/1 e GUI smoke. PR #39 permanece Draft, sem merge.
- Branch de implementação: mission/M0013-uia-read-only-inspection, criada sobre PR39 HEAD 858113c5adae7a53dbfdca0fe46e4270b92bd8e8.
- Commits na nova branch: manifest/UIA dep 1622a76513b4d662f8ac6412ed6f0d32229fda15; Application LimitExceeded 87a4f8e0394a79a708c8a7caf2dcbcdd7a4258e6; adapter initial wiring 3538c26bc857b8a7070f6370b1bf2423aaccc8ae; traversal helpers 24cdbe358c55152605014c38ee3a07e3ac37c9d1; temporary workflow bootstrap 10162d4d683fef232e5c1d190d251ec00316c0ea.
- O código lê propriedades UIA no worker MTA, is_password antes do nome, com bounded traversal, ID opaco, sanitização, geometria e revalidação de alvo; sem input/Invoke/Select/SetValue/focus.
- CI push #1984 / run 53217528273: pending sem jobs; lockfile ainda não foi incorporado. Logs/resultado indisponíveis.
- Primeiro passo: consultar #1984. Se iniciar, inspecionar CAPRI_LOCK_PAYLOAD_BEGIN/END; gravar o conteúdo exato gerado pelo Cargo em Cargo.lock; depois remover o bootstrap do workflow e disparar a CI normal. Nunca editar Cargo.lock manualmente.
- Se falhar compile, corrigir apenas os erros observados, sem enfraquecer forbid unsafe nem adicionar APIs de input. Após lock committado, abrir PR Draft sobre base mission/M0013-computer-use-read-only-isolated para ter CI x64+Windows 11. Não merge.
- M0013 0/6 PASS; 6/6 NOT_VERIFIED. capture_window Unsupported; OCR não iniciado. Testes Cargo locais NÃO EXECUTADOS.
## Continuidade M0013 — UIA ao vivo (2027-01-01)

- Código em PR #42 Draft, branch mission/M0013-uia-read-only-inspection, HEAD f389f06245e6e48497d992d102fa7e9d051476d1.
- UIA é criada no worker capri-observe-mta após COM MTA; objetos COM/UIA não atravessam Application. Inspeção usa TreeWalker bounded, password-first, metadados limitados e revalidação do alvo.
- Teste live ignorado por default, mas executado explicitamente pelo runner com PID da janela Capri; chama enumeração e inspeção somente leitura. CI #2022 e #2023 ainda em execução na última fotografia.
- Vendor Apache-2.0 derivado de uiautomation-rs v0.25.2; não declara input nem exporta módulos mutáveis. O vendor tem unsafe COM interno do upstream; first-party Capri mantém forbid unsafe. Requer revisão separada, sem afirmar que todo o repositório é unsafe-free.
- Cargo.lock runner gerado: 165.098 bytes, SHA-256 2b0239f188a874ef5b76ddadf89bb19255db42bc3a2a9e3569ed8089213a8c35; não foi comitado. Não editar manualmente.
- Próximas correções após CI: retornar LimitExceeded em enumeração truncada por max_windows; fixture de password positiva; depois comitar o lock exato e retirar bootstrap/artefatos diagnósticos temporários. capture_window segue Unsupported.
- ACs M0013: 0/6 PASS; 6/6 NOT_VERIFIED. Cargo local NÃO EXECUTADO. Não tocar main, não mesclar, não promover PR Draft.

## M0013 — diagnóstico UIA e nova validação (2027-01-01)

- PR #42 HEAD funcional: 3f3d6afc08e7f9c319bdf33f757e0942983a2cb3, branch mission/M0013-uia-read-only-inspection, ainda Draft.
- A fixture live UIA no CI #2023 (run 53224479587, SHA f389f06) falhou nos dois runners depois de localizar o HWND/PID correto: enumerate_windows passou, inspect_window retornou Unavailable. Testes comuns do workspace (311), Clippy, format e Release passaram antes do smoke.
- Commit a686f1c adicionou map_uia_error_at com log exclusivamente em cfg(test): nome fixo da operação e HRESULT numérico; nunca imprime provider message, título, AutomationId, nome acessível ou conteúdo da janela.
- CI #2026/#2027 (SHA 11eff47) não executou a fixture: ambos pararam em cargo fmt --check nos dois hunks do helper TreeWalker/assinatura map_uia_error_at. O diff foi aplicado exatamente em 3f3d6af.
- CI #2028 push (run 53226306262) e #2029 pull_request (run 53226311785) estão em execução em 3f3d6af. Na última consulta: os dois jobs x64 estavam na validação integrada; o job Windows 11 estava no build/teste. Ainda sem diagnóstico UIA ou conclusão.
- O teste deve imprimir somente "Capri UIA diagnostic: stage=..., code=0x..." se uma chamada UIA falhar. Usar essa etapa/HRESULT para a correção; não enfraquecer erro fail-closed ou proteção password.
- Pendências conhecidas: fixture password positiva (a janela Capri pode não conter password controls); enumeração max_windows deve sinalizar truncamento com LimitExceeded em vez de retornar os primeiros N sem indicação; vendor Apache-2.0 tem unsafe COM interno do upstream e precisa de revisão explícita.
- Cargo.lock gerado por runner permanece sem commit; artefato #2029 ainda não foi obtido nesta fotografia. Não editar manualmente.
- M0013 continua IN_PROGRESS, 0/6 AC PASS e 6/6 NOT_VERIFIED. Cargo local não executado; capture_window segue Unsupported.

## Handoff atual — M0013 — 2027-01-02

Fonte de verdade: estado remoto atual em `lmacrifilho-prog/Capri`. Branch M0013 HEAD `7cd1782e22dd5d16f2b76fd8c8da742aeeed693f`; PR #42 aberta/Draft, sem merge. Main `4940282a88f95b113654cf379df26d96cdd484f2` inalterada.

- #2033 2/2 SUCCESS em `bda2a7f` (SHA anterior); 311 testes e smoke UIA ao vivo 1/1 em cada target. Não transfira o resultado para commits posteriores.
- #2036 push no SHA `937aa42` segue in_progress sem job GUI; #2037 foi cancelada; #2038/#2039 canceladas após updates; #2040 PR no SHA `7cd1782` cancelada antes da validação de workspace/UIA.
- Password: `5be095c` endurece validação Domain; `937aa42` garante zero chamadas dos getters de AutomationId/Name para password, por teste unitário.
- Cargo.lock versionado não inclui vendor; lock real gerado no artifact #2036: 165098 bytes, SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`. Não editar manualmente.
- `capture_window` permanece Unsupported; OCR/GPUI ainda ausentes. Vendor tem unsafe upstream privado; crates Capri próprios mantêm `forbid(unsafe_code)`.
- Estado M0013: 0/6 AC PASS, 6/6 NOT_VERIFIED; Cargo local NÃO EXECUTADO.
- Próximo: estabilizar branch e concluir CI PR 2/2; incorporar lock autêntico, remover bootstrap depois do locked gate, completar captura e evidência individual AC. Não iniciar M0014.

## Atualização adicional — HEAD 353e4023 e CI #2046/#2047 — 2027-01-02

- A branch funcional avançou de `7cd1782e` para `353e4023b90e91f51be19c323484f67b7740d89a`.
- O commit `353e4023` altera somente `.github/workflows/windows-ci.yml`: adiciona exclusões explícitas para arquivos Markdown na raiz e em subdiretórios nos filtros `push` e `pull_request`. Não muda código do runtime, dependências ou segurança.
- O código da observação/password permanece no snapshot `937aa427`: commits `5be095c` e `937aa42` são as alterações funcionais mais recentes verificadas.
- Run #2045 (PR no SHA `a045e1d5`) foi cancelado quando a branch avançou.
- Run #2046 / `53300033045`, push, HEAD `353e4023`: `in_progress` na última consulta, job Windows x64. Push não tem job GUI.
- Run #2047 / `53300039468`, pull_request, mesmo HEAD: `queued` na última consulta; ainda sem conclusão de jobs.
- Portanto, a validação PR 2/2 do HEAD atual continua pendente. Não reutilizar #2033 ou qualquer run cancelado como PASS do HEAD atual.
- `Cargo.lock` no branch funcional permanece no blob `83832c1` e não contém UIA. O artifact #2036 continua sendo a saída autêntica identificada (165098 bytes; SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`); não foi incorporado ao branch.
- M0013 continua `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED; `capture_window` segue Unsupported. Nenhuma missão concluída foi reaberta.

## Nota de resolução do lockfile — análise comparativa dos artefatos #2033 e #2036 (2027-01-02)

- Os dois arquivos gerados pelo Cargo têm 165098 bytes e os dois incluem `uiautomation 0.25.2` e `uiautomation_derive 0.7.10`.
- A comparação textual dos lockfiles encontrou uma única diferença de pacote: `thiserror` e suas referências passaram de `2.0.31` para `2.0.32` (com atualização correspondente de `thiserror-impl` e checksums). Não há outra diferença no grafo.
- Interpretação: a branch sem `Cargo.lock` correto permite que a resolução transitiva de crates.io avance entre execuções. Não selecionar a versão por preferência nem alterar checksum manualmente.
- Próxima ação correta: manter o lockfile gerado mais recente da CI que validará o HEAD estável, incorporá-lo como saída autêntica do Cargo e exigir CI com `--locked`; só então retirar `cargo generate-lockfile` e o bootstrap temporário.

## Reconciliação adicional — CI #2046–#2049 e HEAD documental 6a095f45 — 2027-01-02

- A branch funcional agora está em HEAD `6a095f4566dfdc67fb8714dbf3443d131378a7cf`; `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; PR #42 continua aberta/Draft e sem merge.
- O código funcional mais recente permanece `937aa427aaa58be6f7bf734490a22241911d36e8`; o commit de workflow é `353e4023b90e91f51be19c323484f67b7740d89a`; o HEAD `6a095f45` é documental. Não houve mudança funcional de runtime após a correção password.
- #2047 (PR, SHA `353e4023`) terminou `cancelled` em ambos os jobs. Build/teste foi interrompido antes da validação completa; captura foi skipped e upload de screenshot falhou por ausência do artefato, como consequência do cancelamento. Não é falha funcional da Capri.
- #2048 (PR, SHA documental `5769bdcc`) também foi cancelada após avanço da branch.
- #2049 (PR, SHA documental atual `6a095f45`) está `in_progress` nos dois jobs: Windows x64 no bootstrap temporário do Cargo.lock; Windows 11 ARM64 no build/teste x64. Sem falha observada; sem resultado final ou artifacts na última consulta.
- #2046 (push, SHA `353e4023`) ainda aparecia `in_progress` no job x64, mas é um run de SHA anterior e não substitui a CI PR #2049.
- Embora `353e4023` tenha excluído Markdown dos paths, a PR #42 mantém `.github/workflows/windows-ci.yml` no diff agregado; por isso, cada atualização do HEAD da PR ainda satisfaz o filtro de paths e pode criar nova CI PR. O filtro evita disparos em PRs apenas documentais que não alterem o workflow, mas não suprime execuções da PR funcional que já contém a mudança do workflow. Evitar commits adicionais em #42 enquanto #2049 estiver ativa.
- O `Cargo.lock` versionado continua antigo (blob `83832c1`, 163682 bytes, sem UIA). Artefatos gerados do Cargo em #2036 e #2047 têm 165098 bytes, SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`, com UIA 0.25.2 e derive 0.7.10. A execução #2049 ainda pode gerar o lock que será usado para reconciliar a resolução; não incorporar arquivo de execução cancelada enquanto a CI atual estiver ativa.
- Comparação de lockfiles anteriores: única diferença encontrada entre #2033 e #2036 foi thiserror/thiserror-impl 2.0.31 versus 2.0.32; isso decorre de resolução transitiva sem lock versionado, não de alteração de código.
- M0013 segue `IN_PROGRESS`, **0/6 AC PASS; 6/6 NOT_VERIFIED**. `capture_window` permanece `Unsupported`; OCR/GPUI e fixture positiva UIA password ainda faltam.
- Próximo passo: aguardar #2049; obter e conferir o artefato Cargo-lock do próprio #2049; versionar o lockfile autêntico depois da conclusão e validar `--locked` em nova execução; só então remover o bootstrap.

## Revisão de captura Windows Graphics Capture — 2027-01-02

- Documento técnico criado: `07_STATE/EVIDENCE/M0013/WINDOWS-GRAPHICS-CAPTURE-REVIEW-2027-01-02.md`.
- `wgc 3.1.0` foi avaliado, mas **não aprovado para integração direta**: o tipo `Wgc` é !Send/!Sync, o iterador bloqueia em `GetMessageW` sem timeout e `Frame::pixels_fitted` aloca com multiplicação u32 antes de qualquer limite externo. A dependência tem unsafe interno para COM/D3D/D2D.
- A API Windows subjacente permite HWND específico via `IGraphicsCaptureItemInterop::CreateForWindow` (mínimo Windows 10 1903/build 18362); `Direct3D11CaptureFramePool::CreateFreeThreaded` remove DispatcherQueue e dispara FrameArrived no worker interno.
- Direção preferida a prototipar: adaptador Windows Graphics Capture privado/read-only, free-threaded, sinalização bounded de capacidade 1 e espera com deadline/cancelamento; captura em worker separado do UIA; revalidar HWND/PID/start time antes/depois; validar dimensão/stride/bytes por checked arithmetic antes da leitura de pixels; manter apenas um frame transitório e BGRA8; sem disk/egress/input.
- Manter a borda de captura nativa do Windows; não invocar Borderless permission ou `display_border(false)`. Cursor excluído por padrão; não incluir popups/secondary windows sem requisito explícito.
- Nenhuma dependência foi adicionada e nenhum código funcional foi alterado. `capture_window` permanece `Unsupported`; OCR não iniciado.
- A decisão técnica final e links Microsoft/docs.rs estão no documento de revisão; não tratar a análise como aprovação da dependência nem como evidência de AC.

## Atualização CI e revisão após commit 2dc7b60b — 2027-01-02

- HEAD funcional observado: `2dc7b60b756d3dc6bf51b1850cb6928add66564f`; PR #42 continua aberta/Draft, sem merge. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- Commit funcional anterior `7691cce721ee0726c05b32f2ea2dfa86707fae79` introduziu `windows-capture 2.1.0` e a implementação de captura por HWND, worker free-threaded e teste live ignorado por padrão.
- CI #2050 push (run `53301380124`) e #2051 PR (run `53301386801`), ambos no SHA `7691cce`, terminaram FAILURE porque `cargo fmt --check` encontrou diferenças de import order, helper signature/call formatting e blank line final. Os logs também apontaram `unused import: PixelFormat`. Clippy/testes workspace/live UIA e WGC não foram alcançados; screenshot upload falhou secundariamente porque a captura foi skipped.
- Commit `2dc7b60b` corrigiu o formato Rust e moveu `PixelFormat` para import no módulo `#[cfg(test)]`. Não alterou a lógica da cópia de pixels, cancelamento, pitch ou shutdown WGC.
- CI #2052 push (run `53301798596`) e #2053 PR (run `53301804197`) estão em andamento no HEAD `2dc7b60b`. Na última consulta: #2053 Win11 no build/teste x64; #2053 x64 no bootstrap temporário do Cargo.lock. Sem conclusão ou falhas observadas no novo SHA.
- Achado estático BLOCKER ainda aberto em `copy_bgra_frame`: `FrameBuffer::as_nopadding_buffer` retorna o raw slice sem preencher o Vec se não há padding; o código passa o Vec ainda vazio para `CapturedFrame::new`, que exige `pixels.len() == stride * height`. Não afirmar que #2051 reproduziu esse defeito, pois os testes WGC não foram alcançados.
- HIGH: cancelamento externo não interrompe o wait do callback enquanto a thread aguarda o primeiro frame pelo remaining calculado uma única vez; precisa poll limitado e check cooperativo antes/depois readback/cópia.
- HIGH: `CaptureControl::stop()/wait()` fazem thread join sem timeout; provar teardown e declarar falha terminal sem bloquear o worker UIA.
- MEDIUM: validar `row_pitch * height` checked e comparar com `depth_pitch` antes de criar raw slice/acessar pixels, além de impor teto para staging bytes.
- A prova runtime depende de #2053 concluir o gate de build/tests e depois executar `live_window_capture_returns_bounded_bgra_frame_without_input` no job Windows 11. M0013 fica 0/6 PASS, 6/6 NOT_VERIFIED até os seis ACs terem evidência individual.

## Atualização lockfile #2053 e CI #2052/#2053 — 2027-01-02

- HEAD funcional permanece `2dc7b60b756d3dc6bf51b1850cb6928add66564f`; `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`; PR #42 permanece aberta/Draft.
- #2052 push (run `53301798596`) e #2053 PR (run `53301804197`) continuam em andamento no SHA `2dc7b60b`. #2053: Windows 11 no build/test x64; Windows x64 na validação integrada. #2052: x64 na validação integrada; GUI skipped por push. Nenhuma falha observada na última consulta e nenhum resultado final ainda.
- Artifact Cargo-lock da #2053: ID `18467710810`, nome `capri-generated-cargo-lock-53301804197`. O ZIP foi extraído e comparado com o artefato #2051: ambos os arquivos `Cargo.lock` têm 169346 bytes e são idênticos byte a byte; SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`.
- O lock contém 668 pacotes, incluindo `windows-capture 2.1.0`, `uiautomation 0.25.2`, `uiautomation_derive 0.7.10`, `windows 0.62.2` e `windows-core 0.62.2`. A comparação #2051/#2053 não encontrou drift de resolução.
- Cargo.lock ainda não foi incorporado ao branch funcional; o artefato confirma uma saída idêntica em duas execuções, mas os runs ainda estão ativos. Após conclusão das CI, versionar exatamente este lockfile (sem edição manual), remover bootstrap temporário e registry-fetch/UIA 0.25.1 obsoleto e validar build/test com `--locked`.
- Em #2051, #2050/#2051 falharam em `cargo fmt` no SHA anterior `7691cce`; commit `2dc7b60b` corrigiu os diffs de rustfmt e moveu o import `PixelFormat` para `#[cfg(test)]`. Só #2052/#2053 podem validar o commit corrigido.
- A implementação WGC continua não verificada. O defeito estático no-padding, cancelamento não cooperativo e join sem deadline permanecem gates de revisão; o teste live no Windows 11 deve ser executado após build/clippy/testes.
- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED. Nenhum critério é promovido com artifact/lockfile ou build sozinho.

## Revisão após correção de cópia BGRA — commit ca5edde4 — 2027-01-02

- A branch funcional avançou para `ca5edde4bb88761e5757bd5f3758bd174cd288fb`; PR #42 permanece aberta/Draft e `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- Commit `ca5edde4` corrige o finding de cópia no-padding: substitui `as_nopadding_buffer(&mut Vec)` por cópia explícita de rows a partir de `as_raw_buffer()`, com `checked_mul`, limite de fonte em 2× o hard cap e testes tight, padded e truncado. Também corrige o comentário de módulo que dizia que a captura ainda era Unsupported.
- CI #2057 push (run `53302403237`) e #2058 PR (run `53302409921`) foram iniciadas nesse HEAD; na última consulta ambas estavam queued/in_progress, sem falha observada e sem conclusão final.
- **Risco residual importante:** `copy_bgra_frame` passa `buffer.as_raw_buffer()` como argumento para `pack_bgra_rows`; o método subjacente cria a fatia mapeada usando `height × RowPitch` antes de `pack_bgra_rows` checar comprimento. O Capri deve calcular `row_pitch × height` por `checked_mul` e verificar `<= depth_pitch` e teto de staging **antes** da chamada a `as_raw_buffer()`. A API expõe `depth_pitch()`; a fonte upstream mostra `as_slice(rows)` construindo `from_raw_parts(pData, rows * RowPitch)`. Não chamar o buffer bruto antes dessa precondição.
- **Cancelamento ainda pendente:** `ObservationContext` é clonável e tem cancelamento explícito via `Arc<AtomicBool>`; porém `capture_one_frame` calcula `remaining` uma vez e espera em `recv_timeout(remaining)`. Cancelamento antecipado não acorda o canal. Propagar contexto/token para `CaptureFlags`, usar poll em intervalos curtos e verificar antes/depois do readback e em cada row.
- **Shutdown pendente:** `CaptureControl::stop()/wait()` fazem join do thread nativo sem timeout. Manter isso fora do worker COM/UIA; provar cleanup em frame normal, alvo fechado, timeout e driver bloqueado, ou limitar explicitamente um único worker órfão e marcar adapter terminal indisponível.
- Os runs #2050/#2051 falharam em `cargo fmt` no SHA anterior `7691cce`; #2052/#2053 foram cancelados após avanços. Somente #2057/#2058 podem validar `ca5edde4`. Não transferir resultados antigos.
- `Cargo.lock` gerado em #2051 e #2053 foi idêntico: 169346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`, 668 pacotes, incluindo WGC 2.1.0 e UIA 0.25.2. Ainda não está versionado; aguardar artifact/CI final no HEAD atual e então incorporar saída autêntica do Cargo.
- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED até validação WGC viva e evidência individual.

## Auditoria transitiva WGC — 2027-01-02

- Comparação autenticada de Cargo.lock #2036 (baseline) com #2051/#2053: 653 → 668 pacotes, 15 adicionados, zero removidos. Lock #2051 e #2053 idênticos: 169346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`.
- Os 15 pacotes e checksums estão em `07_STATE/EVIDENCE/M0013/WGC-SUPPLY-CHAIN-REVIEW-2027-01-02.md`.
- Família windows-rs 0.101.0: dez packages; upstream manifests declaram MIT OR Apache-2.0, edition 2024 e MSRV 1.85. `parking_lot 0.13.0`, `parking_lot_core 0.10.0`, `lock_api 0.5.0`: MIT OR Apache-2.0, MSRV 1.95; todos compatíveis com toolchain 1.100.1. `redox_syscall 0.9.5` é MIT e dependência condicional `target_os=redox` de parking_lot_core; fica no lock multiplataforma, não é compilada no target Windows.
- `windows-capture 2.1.0` upstream MIT. A página crates.io security consultada não listava advisories no momento. `lock_api` tem RUSTSEC-2020-0070 apenas para versões <0.4.2; o lock usa 0.5.0.
- Limitação: ainda NÃO foi executado `cargo audit` nem scanner completo para o grafo 668 pacotes. Não declarar zero vulnerabilidades nem auditoria integral concluída. A revisão detalhada inclui os dez hashes/checksums e fontes.
- O lockfile ainda não foi incorporado à branch funcional; aguardar conclusão #2059/#2060 e obter artefato do HEAD atual. Depois versionar saída autêntica e validar `--locked`.

## Estado CI #2059/#2060 e cancelamento por camadas — 2027-01-02

- HEAD funcional segue `74ff48830147f95ae035d8797f809e66c23f5b4a`; PR #42 aberta/Draft; `main` `4940282a88f95b113654cf379df26d96cdd484f2`, sem alteração.
- #2059 push (run `53302893166`) e #2060 PR (run `53302899102`) seguem `in_progress` no mesmo SHA. Em ambas, o job x64 avançou do bootstrap para a validação integrada; o job Windows 11 da #2060 permanece no build/teste x64. Nenhuma falha observada até a consulta. Artefatos lockfile: #2059 ID `18467238018`; #2060 ID `18467982335`.
- O lock gerado em #2057/#2058 foi reconciliado e a auditoria de 15 pacotes está em `07_STATE/EVIDENCE/M0013/WGC-SUPPLY-CHAIN-REVIEW-2027-01-02.md`. Ainda não houve `cargo audit` no grafo completo.
- Revisão de cancelamento: `submit()` espera a resposta com `recv_timeout(min(remaining, WORKER_REPLY_POLL_INTERVAL))`, mas o ramo `WorkerCommand::Capture` no worker COM/MTA calcula `remaining` uma vez e bloqueia em `capture_result.recv_timeout(remaining)`. Mesmo que o caller cancele via `ObservationContext::cancel()`, o worker COM pode permanecer bloqueado até o deadline; o supervisor de captura também espera no receiver de frame uma única vez.
- A correção futura deve pollar o receiver de captura por intervalos curtos e chamar `context.check()`; propagar o contexto/token para `CaptureFlags` e para a cópia por linha; verificar antes/depois de readback. O worker UIA não deve fazer join do thread WGC. A captura que exceda teardown deve tornar o adapter terminal indisponível e não disparar novos workers.
- Outra precondição ainda aberta: validar `row_pitch * height <= depth_pitch` com checked arithmetic antes de `buffer.as_raw_buffer()`, pois o upstream cria a slice mapeada usando rows × RowPitch. Não considerar a checagem em `pack_bgra_rows` suficiente para essa etapa.
- Não inserir commits na branch funcional enquanto #2059/#2060 estiverem ativos. M0013 mantém 0/6 AC PASS e 6/6 NOT_VERIFIED.

## Confirmação de lock determinístico e status de CI #2059/#2060 — 2027-01-02

- Foram baixados e extraídos os artefatos de Cargo-lock das execuções #2059 (ID `18467238018`) e #2060 (ID `18467982335`).
- Comparação byte a byte: ambos iguais entre si e também iguais aos artefatos #2051/#2053. Cada arquivo tem 169346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`, 668 blocos de package, com `windows-capture 2.1.0` e `uiautomation 0.25.2`.
- Isso comprova estabilidade da resolução do lockfile em quatro execuções Cargo independentes; não substitui execução `--locked` com o arquivo efetivamente versionado.
- Na última consulta, #2059 push e #2060 PR permaneciam `in_progress` no SHA funcional `74ff48830147f95ae035d8797f809e66c23f5b4a`. O x64 de ambos estava no step de validação integrada; o Windows 11 da #2060 estava no build/teste x64. O endpoint de logs retornou BlobNotFound durante execução; sem conclusão final observada.
- `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`; PR #42 segue aberta/Draft. Não tocar a branch funcional enquanto esses gates estiverem em execução.
- Próximo gate: observar fim de #2059/#2060; se a validação PR terminar 2/2 e o live WGC smoke passar, incorporar este lockfile autêntico e então executar `--locked`, retirando bootstrap em alteração controlada.



## Reconsulta CI #2059/#2060 — WGC live smoke confirmado em Windows 11 ARM64 — 2027-01-02

Fonte: estado remoto do repositório oficial consultado em 2027-01-02, aproximadamente 10:32 BRT. HEAD funcional `74ff48830147f95ae035d8797f809e66c23f5b4a`; `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`. PR #42 continua aberta/Draft; esta PR documental #40 continua aberta/Draft.

- CI #2059 / run `53302893166` (evento push): job Windows x64 ainda `in_progress` no passo integrado `Validate toolchain, smoke crate, workspace, and native window lifecycle`; o job GUI foi skipped pelo evento push.
- CI #2060 / run `53302899102` (evento pull_request): job Windows x64 ainda `in_progress` no mesmo passo integrado. O job Windows 11 Enterprise / host ARM64 concluiu `success` integralmente: target x64 compilado/testado; captura da janela; upload de screenshot.
- A confirmação do smoke WGC vem do código do script `scripts/dev/test-window-lifecycle.ps1`: `-UiaReadOnlySmoke` executa sequencialmente `live_uia_inspection_reads_target_pid_without_side_effects` e `live_window_capture_returns_bounded_bgra_frame_without_input` usando `cargo test --locked`. A etapa de lifecycle da #2060 terminou `success`; portanto ambos os testes ao vivo passaram no runner Windows 11 ARM64.
- O smoke WGC valida um quadro BGRA bounded, stride e byte length, sem chamadas de APIs de input/mutação. Isso é evidência real em ARM64, mas ainda não é uma validação 2/2 da PR: o job x64 segue em execução.
- Artefatos de Cargo.lock das runs #2059 e #2060 foram comparados byte a byte: idênticos, 169.346 bytes cada, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`, 668 packages. O lock permanece não versionado na branch funcional; estabilidade do artifact não substitui teste com lock commitado.
- Três bloqueios estáticos continuam abertos na implementação: validar `row_pitch * height <= depth_pitch` com checked arithmetic antes de `as_raw_buffer()`; propagar cancelamento para os waits e para a cópia/readback do frame; manter stop/join WGC fora do worker COM/UIA com política terminal para teardown não concluído.
- O estado de aceitação da M0013 permanece `IN_PROGRESS`, 0/6 AC `PASS` e 6/6 `NOT_VERIFIED`. Não promover AC apenas pelo sucesso do runner ARM64; aguardar o job x64 e fechar os bloqueios técnicos com evidência no SHA exato.
- Nenhum commit funcional foi enviado enquanto #2059/#2060 estavam ativos. `main` não foi alterada; PRs #42 e #40 permanecem Draft e sem merge.

Próximo gate: consultar a conclusão final de #2059/#2060; se o job x64 da PR passar, incorporar o Cargo.lock autêntico e executar a validação `--locked` com o lockfile versionado. Depois corrigir os três bloqueios em commits funcionais controlados e reexecutar UIA + WGC smoke em x64 e ARM64.


## Correção após conclusão dos jobs x64 #2059/#2060 — 2027-01-02

**Atualização posterior à captura Windows 11 ARM64 registrada acima.** O runner Windows x64 terminou com falha nos dois runs; o resultado ARM64 continua válido somente para o seu ambiente.

- **#2059 / push / run 53302893166: FAILURE** no step integrado 8, Validate toolchain, smoke crate, workspace, and native window lifecycle. O smoke UIA vivo passou: PID 1608, 19 elementos limitados, sem input APIs. O smoke WGC falhou ao solicitar o frame e retornou DesktopAdapterFailure::Unsupported.
- **#2060 / pull_request / run 53302899102: FAILURE** no job Windows x64. O smoke UIA vivo passou: PID 4592, 19 elementos limitados, sem input APIs. O smoke WGC falhou com o mesmo Unsupported. A conclusão global do run #2060 é FAILURE, apesar do job Windows 11 ARM64 / target x64 ter concluído SUCCESS e passado UIA + WGC.
- Assim, existem duas reproduções independentes de WGC Unsupported nos runners x64 (#2059 e #2060), e uma execução positiva no Windows 11 ARM64 (#2060). Não generalizar o resultado ARM64 para x64 nem declarar WGC cross-environment validado.
- **Diagnóstico exato permanece aberto:** o helper Capri map_wgc_start_error converte em DesktopAdapterFailure::Unsupported três variantes distintas: GraphicsCaptureApiError::Unsupported, CursorConfigUnsupported e SecondaryWindowsUnsupported. O log do teste expõe somente o valor mapeado; não identifica qual variante ocorreu.
- A documentação upstream de windows-capture 2.1.0 descreve Unsupported como API WGC indisponível no OS, e as variantes de cursor/secondary windows como opções não suportadas pelo build/plataforma. A resolução verifica presença das propriedades WinRT e, com UnsupportedOptionPolicy::Error, retorna a variante específica se a propriedade solicitada não existir. Fontes: https://docs.rs/crate/windows-capture/2.1.0/source/src/graphics_capture_api.rs e https://docs.rs/crate/windows-capture/2.1.0/source/src/settings.rs.
- A configuração Capri solicita explicitamente WithoutCursor e SecondaryWindowSettings::Exclude, com UnsupportedOptionPolicy::Error. **Não** trocar para UnsupportedOptionPolicy::Skip nem para defaults que possam capturar cursor/janelas secundárias: isso relaxaria os limites de privacidade/escopo do frame.
- Próxima investigação funcional, após terminar a CI #2061: preservar a categoria exata do erro (diagnóstico estático e sem conteúdo da janela/provider), confirmar propriedades e capacidade WGC no OS/build do runner x64, e testar o target Windows 10 22H2. Só então decidir entre requisito de ambiente e incompatibilidade real da implementação.
- #2061 / run 53304520910, PR event, foi disparado pelo commit documental 9099b4010da6ccf51f92c0ca118a8240fde9f389 na branch funcional. Compare 74ff4883... → 9099b401 confirma um commit com sete arquivos somente documentais e nenhum arquivo Rust, manifest ou workflow. #2061 permanecia IN_PROGRESS na última observação; os dois jobs x64 e Windows 11 ARM64 estavam ativos.
- Os três bloqueios previamente identificados continuam: validação row_pitch * height <= depth_pitch antes de as_raw_buffer(); cancelamento propagado/pollado em toda a cadeia; shutdown/join de WGC confinado ao supervisor, com falha terminal limitada.
- Cargo.lock: artifacts #2059/#2060 seguem idênticos (169.346 bytes; SHA-256 0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267, 668 packages). O lock ainda não foi versionado; não o incorporar até a conclusão dos runs ativos e reconciliação do SHA atual.
- M0013 permanece IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED. R10 (cópia row-by-row/padding) continua corrigido; não fechar o requisito de captura enquanto o caminho WGC x64 falhar.


## Revisão do gate Windows Server 2022 e execução #2063 — 2027-01-02

- O environment log do run #2059 confirma: Windows Server 2022 Datacenter, DisplayVersion 21H2, build 20348, Edition ServerDatacenter, arquitetura AMD64, ImageOS win22, ImageVersion 20261213.394.1. O job x64 de #2060 também usou o label windows-2022. Portanto a detecção introduzida em ddb662 corresponde ao runner observado, não a uma inferência genérica de sistema.
- Commit funcional ddb662536b3545d95dd822c38e2e81f503481b24 altera somente windows_computer_use.rs (teste) e scripts/dev/validate-windows.ps1 (harness): define CAPRI_CI_EXPECT_WGC_UNSUPPORTED=1 somente no Windows Server 2022 Datacenter / build 20348 / ImageOS win22; a variável é restaurada em finally. O comportamento/runtime de captura não mudou.
- O teste passa a aceitar DesktopAdapterFailure::Unsupported nesse ambiente específico. O job Windows 11 ARM64 não define a variável; lá a captura de um frame BGRA real continua obrigatória.
- Revisão crítica: a exceção é limitada ao runner correto e mantém o adapter fail-closed, mas o mapeamento Capri ainda reúne Error::Unsupported, CursorConfigUnsupported e SecondaryWindowsUnsupported em DesktopAdapterFailure::Unsupported. Logo, o gate ainda aceita qualquer uma das três condições e não prova que GraphicsCaptureSession.IsSupported() retornou false especificamente.
- Microsoft Learn lista GraphicsCaptureSession.IsSupported como o método que retorna true quando captura está disponível no dispositivo; build 20348 está na tabela de builds aplicáveis. Isso não prova que o dispositivo virtual/sessão do runner oferece captura, mas impede afirmar que “Windows Server 2022 não suporta WGC” como regra geral. Fontes: https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession.issupported e https://learn.microsoft.com/en-us/uwp/api/windows.graphics.capture.graphicscapturesession.
- A referência windows-capture 2.1.0 separa API Unsupported de configurações cursor/secondary windows não suportadas; SessionOptions verifica as propriedades WinRT e UnsupportedOptionPolicy::Error propaga a variante específica. Sources: https://docs.rs/crate/windows-capture/2.1.0/source/src/graphics_capture_api.rs e https://docs.rs/crate/windows-capture/2.1.0/source/src/settings.rs.
- Parecer: manter a exceção apenas para o runner Server 2022 enquanto o job Windows 11 exige frame real é aceitável como política de CI específica de ambiente, sem alterar runtime. Para fechar a lacuna de evidência, adicionar classificação de erro sem dados sensíveis (ApiUnavailable, CursorConfigUnsupported, SecondaryWindowsUnsupported, etc.) e teste que prove que somente API-level Unsupported pode satisfazer essa condição de CI. Não usar UnsupportedOptionPolicy::Skip: isso pode desativar a garantia de cursor oculto e exclusão de janelas secundárias.
- CI #2061 / run 53304520910 foi cancelado antes da etapa de validação: os dois jobs começaram setup, mas o bootstrap foi cancelado no x64 e a validação/teste foi cancelada no ARM64; captura e upload ficaram skipped/failed secundariamente. O cancelamento ocorreu depois da chegada do commit ddb662.
- CI #2063 / run 53304799721 foi iniciada em HEAD ddb662536b3545d95dd822c38e2e81f503481b24. Na última consulta, os dois jobs estavam in_progress: x64 em Bootstrap generated Cargo.lock (temporary), ARM64 em Test and build Capri x64 on Windows 11 ARM64. Nenhum resultado do novo gate deve ser antecipado.
- M0013 continua IN_PROGRESS, 0/6 AC PASS e 6/6 NOT_VERIFIED. Não fechar WGC com base só no pass condicionado do Server 2022; o frame real do Windows 11 deve continuar obrigatório e os critérios devem ser avaliados individualmente.


## Reconsulta CI #2063, lockfile e refinamento da revisão técnica — 2027-01-02

- CI #2063 / run 53304799721, HEAD ddb662536b3545d95dd822c38e2e81f503481b24, continuava IN_PROGRESS na última consulta: Windows Server 2022 x64 no step integrado de validação; Windows 11 ARM64 no build/teste x64. APIs de logs retornavam BlobNotFound enquanto os jobs estavam ativos. Sem resultado final para declarar.
- Artifact de Cargo.lock #2063: ID 18468970496. Extraído para inspeção. SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`, 169.346 bytes. Comparado byte a byte, idêntico aos arquivos #2059 e #2060 (e à série #2051/#2053). Cinco execuções independentes agora confirmam o mesmo conteúdo de lock gerado. Ainda não está versionado no branch funcional; isso não substitui `cargo --locked` contra o arquivo do repositório.
- Código de captura — `copy_bgra_frame` valida formato, dimensões e `row_pitch >= stride`, mas chama `buffer.as_raw_buffer()` antes de comparar o tamanho calculado com `depth_pitch`. `pack_bgra_rows` só verifica o comprimento depois de receber a slice; isso é tarde demais para proteger a construção da slice upstream. Correção: helper puro com checked_mul de `row_pitch * height`, comparação com `depth_pitch` e limite máximo de staging antes da chamada a `as_raw_buffer()`; testes para overflow, pitch insuficiente, depth insuficiente e staging acima do limite.
- Cancelamento — `submit()` já polla a resposta pública a cada 50 ms e cancela o contexto/fecha o adapter no timeout. Entretanto, o ramo `WorkerCommand::Capture` espera no `capture_result.recv_timeout(remaining)` uma vez, e `capture_one_frame` espera no `frame_receiver.recv_timeout(remaining)` uma vez. `CaptureFlags` não contém contexto cancelável e a cópia por linha não checa cancelamento. Propagar clone de `ObservationContext` para callback e cópia; pollar os dois receivers em intervalos limitados; checar contexto antes/depois de readback e em cada row; zeroizar saída parcial ao abortar.
- Shutdown — a implementação atual já coloca `CaptureControl::stop()`/`wait()` no thread supervisor `capri-window-capture-supervisor`, fora do worker COM/UIA. Corrigir a descrição anterior: não existe join WGC no worker COM; o risco remanescente é a chamada síncrona de join poder bloquear o supervisor. O caller e worker COM devem observar timeout/cancelamento, marcar adapter terminalmente indisponível e não iniciar novos supervisors. Um supervisor bloqueado pode sobreviver ao prazo; não há join cancelável seguro exposto pelo wrapper.
- WGC capability gate — o commit ddb662 limita o tratamento de `Unsupported` ao Windows Server 2022 build 20348/ImageOS win22. Porém o enum público do adapter ainda agrupa API Unsupported, CursorConfigUnsupported e SecondaryWindowsUnsupported. Melhor refinamento: manter categorias separadas no `DesktopAdapterFailure` (p.ex. API indisponível vs requisito de cursor/janelas secundárias não suportado); o sinal de CI para a API ausente deve aceitar exclusivamente a variante API-level. Configuração de cursor/janelas secundárias deve continuar fail-closed.
- Estado: #2059/#2060 x64 falharam em WGC live após UIA live passar; #2060 ARM64 passou UIA e frame real WGC; #2061 cancelado; #2063 em andamento. M0013 permanece IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED.


## Follow-up do commit d447cdb e CI #2065 — 2027-01-02

- A cabeça da PR #42 avançou para `d447cdb3913dedd0d87ebe8a7ccb718f1add24d0` (`fix(M0013): distinguish WGC option failures from API availability`). O diff é estrito a `crates/capri-application/src/computer_use.rs` e `crates/capri-infrastructure/src/windows_computer_use.rs`.
- O novo `DesktopAdapterFailure::CaptureOptionUnsupported` diferencia as cinco opções rejeitadas: cursor, borda, janelas secundárias, intervalo mínimo de atualização e regiões sujas. `map_wgc_start_error` agora deixa `DesktopAdapterFailure::Unsupported` reservado à variante upstream `Error::Unsupported` da inicialização WGC; teste unitário cobre as cinco variantes de opções. Isso mantém as opções obrigatórias fail-closed e evita que a exceção do Server 2022 aceite aquelas falhas.
- **Ainda existe uma colisão no gate:** `copy_bgra_frame` também retorna `DesktopAdapterFailure::Unsupported` quando `frame.color_format() != Bgra8`. Como o teste live aceita o mesmo `Unsupported` quando `CAPRI_CI_EXPECT_WGC_UNSUPPORTED=1`, um frame real em formato inesperado poderia ser confundido com indisponibilidade da API. Próxima correção recomendada: introduzir categoria própria `FrameFormatUnsupported` (ou equivalente) e teste puro para a política; somente `Error::Unsupported` de `map_wgc_start_error` poderá satisfazer o gate do host Server 2022.
- A tentativa #2063 / run `53304799721` foi cancelada devido ao commit d447cdb; os testes de validação foram cancelados antes de um resultado. A falha de upload de screenshot nesse run é secundária ao passo de captura ter sido skipped após cancelamento; não é evidência de falha de captura em execução normal.
- A nova CI #2065 / run `53305735861` começou em HEAD d447cdb. Na última consulta (2027-01-02, aproximadamente 10:49 BRT), x64 estava em Bootstrap generated Cargo.lock (temporary), e Windows 11 ARM64 em Install Rust 1.100.1 and x64 target. Não havia conclusão ou artifacts ainda.
- Cargo.lock do artifact #2063 (ID 18468970496) foi extraído e comparado byte a byte com #2059/#2060: idênticos, 169.346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`. A versão continua ainda não commitada na branch funcional.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`. PR #42 continua Draft; PR #40 continua Draft.
- Três correções funcionais ainda aguardam implementação após a CI ativa: (1) validar checked `row_pitch * height` contra `depth_pitch` e o limite de staging antes de `as_raw_buffer()`; (2) propagar cancelamento/polling no receiver do worker, receiver do frame, callback e cópia linha a linha; (3) classificar o formato de frame separadamente do erro de API para gate Server 2022. O join WGC já ocorre no supervisor separado do worker COM/UIA; manter assim, com adapter terminalmente indisponível se o supervisor não terminar.
- M0013 permanece `IN_PROGRESS`, 0/6 AC `PASS`, 6/6 `NOT_VERIFIED`.


## Artifact Cargo.lock da CI #2065 — 2027-01-02

- Run #2065 / 53305735861, HEAD funcional d447cdb3913dedd0d87ebe8a7ccb718f1add24d0, permanece IN_PROGRESS na última consulta: job Windows x64 na etapa integrada de lifecycle; job Windows 11 ARM64 no teste/build x64.
- Artifact #2065 ID 18469092703 foi baixado e extraído. `Cargo.lock`: 169.346 bytes, 668 pacotes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`.
- Comparação byte a byte confirma identidade com artifacts #2059, #2060 e #2063; as versões anteriores #2051 e #2053 também tinham o mesmo hash. Cinco gerações independentes da sequência atual repetem a mesma resolução.
- A reprodutibilidade do lock está demonstrada no artifact; o arquivo não está commitado em `mission/M0013-uia-read-only-inspection`. Próximo passo depois de #2065: incorporar o Cargo.lock autêntico gerado pelo Cargo, validar os comandos `--locked` com o arquivo versionado, depois remover os passos temporários de geração e bootstrap do workflow. Não atualizar funcionalidade antes de a execução atual concluir.


## M0013-R12 — Read-only observation is not wired into desktop/model flow

- State: OPEN; mission-completeness blocker.
- The M0013 task list explicitly requires exposing observations to the model as untrusted data.
- The Domain contracts, Application `ReadOnlyDesktopService`, and Infrastructure Windows adapter are exported from their crates, but the desktop entry points `apps/capri-desktop/src/lib.rs` and `apps/capri-desktop/src/main.rs` contain no references to `computer_use`, `ReadOnlyDesktopService` or `WindowsReadOnlyDesktopAdapter` at functional HEAD `d447cdb3913dedd0d87ebe8a7ccb718f1add24d0`.
- Live smoke tests instantiate the adapter directly; they prove UIA/WGC behavior but not end-to-end delivery to an agent/model, untrusted-data envelope, GPUI path, serialization redaction or no-persistence behavior.
- Required closure: compose the adapter/service in the correct desktop boundary off the GPUI thread; expose observations as explicitly untrusted tool/model data; enforce redaction/size limits at serialization; prove no default disk/log/telemetry persistence; add end-to-end integration test adapter → service → untrusted observation consumer. Do not move this requirement into M0014.


## Errata AC-M0013-01 — read-only smoke versus GUI lifecycle (2027-01-02)

O job Windows x64 executa `-UiaReadOnlySmoke` sem `-ScreenshotPath`, e nesse caminho roda apenas os testes live UIA/WGC. O job Windows 11 ARM64 chama `test-window-lifecycle.ps1` com ambos `-UiaReadOnlySmoke` e `-ScreenshotPath`: os testes read-only ocorrem primeiro; depois o bloco de screenshot ativa/redimensiona a janela e navega com Tab/Enter. Essa automação posterior é do lifecycle do shell e não é chamada pelo adapter, mas significa que o job ARM64 inteiro não pode ser descrito como “sem input”. Manter essa distinção em AC-01; recomendada uma etapa separada para o smoke read-only sem screenshot/navegação.

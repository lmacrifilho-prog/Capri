# Contexto atual da Capri

Atualizado em 2027-01-01 (America/Sao_Paulo). Repositório: https://github.com/lmacrifilho-prog/Capri

## Snapshot operacional histórico — 2026-12-24 (supersedido)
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


## Snapshot operacional vigente — M0013 / PR #42 (2027-01-01)

- Repo oficial: `https://github.com/lmacrifilho-prog/Capri`; `main` = `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- Missão ativa única: M0013 — Computer Use — inspeção somente leitura; `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED. M0003/M0004/M0009 concluídas; M0012 não é dependência.
- Branch `mission/M0013-uia-read-only-inspection`; código HEAD `a2ad3e611dc80e57732e24240ef2fd39512d88f2`. PR #42 aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`. Commit documental posterior: `bf7244db80292ae43623307396090ec5a6556db0`.
- Errata: o caminho ativo não habilita upstream `input`. A PR #42 usa `vendor/uiautomation 0.25.2`, subconjunto read-only sem o módulo público `inputs`; a fonte vendor mantém `unsafe` interno para interop COM.
- CI #1986 falhou 2/2 no SHA anterior `695ffeb`, por `E0432 unresolved import crate::inputs`; testes workspace não chegaram a executar. CI #1988 (push) e #1989 (PR) estão em andamento em `a2ad3e6`; aguardar os dois jobs e os logs finais.
- Testes Cargo locais: NÃO EXECUTADOS (workspace local não montado); working tree local NOT_VERIFIED. Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-1986-AND-1989-STATUS-2027-01-01.md`.
- Revisões pendentes: teste do guard de API vendorizada, provider real/stale HWND/timeout/cancelamento/limites, worker MTA, captura e prova end-to-end de ausência de side effects.
- Não mesclar PRs, não alterar `main`, não mudar Draft para Ready, não habilitar execução de scripts e não reabrir missões concluídas.


## Atualização após correção estrutural do adapter — 2027-01-01

**Código/CI observado:** branch `mission/M0013-uia-read-only-inspection`; código `a1e68a02963f33dc831c06a52119ee69b3044c9e`; HEAD da branch incluindo ajuste do workflow `43a7a9b6f1537dd411b2effa025985563953abcf`. PR #42 permanece aberta e Draft, base `mission/M0013-computer-use-read-only-isolated`. `main` não foi alterada e permanece `4940282a88f95b113654cf379df26d96cdd484f2`.

- CI #1988 / run `53218273215`, no SHA `a2ad3e611dc80e57732e24240ef2fd39512d88f2`, falhou no `cargo check` por 26 erros em `windows_computer_use.rs`: helpers UIA estavam posicionados dentro do `impl ReadOnlyDesktopPort`, criando itens sem correspondência no trait e duplicando `inspect_window`. Esse erro antecede o commit de correção.
- Correção em `a1e68a0`: helpers movidos para escopo de módulo; o impl contém somente os três métodos definidos pelo port. Comentário de topo atualizado para refletir a inspeção UIA implementada e a captura ainda Unsupported.
- Ainda em `a1e68a0`, a leitura de metadados agora consulta `is_password()` antes de AutomationId e Name; em controles password ambos são omitidos, e erro do provider encerra a inspeção sem consultar esses valores.
- Ajuste de workflow em `43a7a9b`: remove a emissão de Base64 grande no log e publica `Cargo.lock` gerado como artefato `capri-generated-cargo-lock-<run_id>` após bootstrap. Não há Cargo.lock versionado confirmado neste snapshot.
- CI #2001 / run `53218800697`, evento pull_request, SHA `43a7a9b`: **in_progress** na última consulta. Windows 11 ARM64 job `164804342574` estava em `Test and build Capri x64 on Windows 11 ARM64`; Windows x64 job `164804343100` estava em `Bootstrap generated Cargo.lock (temporary)`. Conclusões dos jobs: ainda inexistentes. Nenhum artefato havia sido listado.
- CI #2000 / run `53218795182`, evento push, mesmo SHA: job x64 `164804395039` em bootstrap do lockfile; job Windows GUI foi skipped por evento push. Não tratar o run push como validação GUI.
- PR #42 continua Draft. Testes Cargo locais: **NÃO EXECUTADOS**; workspace não está montado. Não declarar testes, compilação ou GUI smoke PASS neste snapshot.
- Risco aberto: a feature `input` ligada em `uiautomation 0.25.1` para contornar import incondicional da crate também disponibiliza APIs de teclado/mouse na dependência. O adapter Capri examinado não as chama nem reexporta e o port Application só contém enumeração/inspeção/captura, mas AC-05/AC-06 permanecem NOT_VERIFIED até guarda estrutural e testes adequados.
- Estado de M0013: `IN_PROGRESS`, **0/6 AC PASS; 6/6 NOT_VERIFIED**. Não mesclar, não alterar `main`, não promover PR Draft e não reabrir missões concluídas.


## Estado operacional atualizado — CI #2006 a #2010 (2027-01-01)

- HEAD consultado: `aa14cb3ff65a9b2775b74bcb0c5f30564636d9a8`; PR #42 permanece aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`. `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`, sem alteração.
- O vendor atual é `vendor/uiautomation 0.25.2`, path dependency de `capri-infrastructure`, excluído do workspace root. A feature upstream `input` não está declarada nem habilitada; `lib.rs` publica apenas `core`, `errors`, `filters`, `types` e `variants`. 27 métodos mutáveis/foco/eventos permanecem sob `#[cfg(any())]`.
- CI #2006 / run `53219462136`, SHA `5f3d5b8a2a74b92ed0878c8f9a6ad428cd7c7fd2`: `cargo check --workspace --all-targets --locked` passou no Windows x64; o run falhou em `cargo fmt --all -- --check` ao formatar fonte upstream do vendor. Clippy e testes workspace não foram alcançados. Toolchain smoke isolado passou 1/1.
- CI #2008 / run `53220008611`, SHA `09bf32d1141bec084b09fe93beaa1508f4946383`: falhou 2/2 no mesmo `cargo fmt --all`, com diffs em `vendor/uiautomation/src/variants.rs`. O step de GUI/build falhou antes da captura; screenshot não foi gerado.
- Commit `aa14cb3ff65a9b2775b74bcb0c5f30564636d9a8` adicionou `#[rustfmt::skip]` aos módulos do vendor para preservar o formato upstream. CI #2009 (push, run `53220501018`) e #2010 (PR, run `53220506364`) estão em andamento nesse SHA; x64 ainda no bootstrap do Cargo.lock e job GUI instalando toolchain na última consulta.
- Um guard PowerShell de arquitetura está preparado para verificar que módulos de input não sejam exportados e que os 27 métodos mutáveis/foco/eventos continuem compilados fora; a validação do guard depende de commit e CI posterior.
- O vendor contém `unsafe` interno de COM herdado do upstream; os crates Capri mantêm `forbid(unsafe_code)`. Não descrever o repositório inteiro como sem `unsafe`; manter a dependência isolada e revisada.
- Testes Cargo locais NÃO EXECUTADOS; workspace não montado. M0013 continua `IN_PROGRESS`, **0/6 AC PASS, 6/6 NOT_VERIFIED**.

## Continuidade atual — CI #2015/#2016 (2027-01-01)

- Repositório exclusivo: `lmacrifilho-prog/Capri`; branch `mission/M0013-uia-read-only-inspection`; HEAD `ef22da26320a66c538889427577f93fc976c091a`; `main` `4940282a88f95b113654cf379df26d96cdd484f2`.
- PR #42 continua Draft, base `mission/M0013-computer-use-read-only-isolated`.
- #2016 GUI job SUCCESS em Windows 11 ARM64: fmt, Clippy, workspace tests (311 passed / 0 failed), Release build, criação/resize/captura/fechamento do shell e duas fixtures passaram.
- Artefato de evidência: 18434457735; nome `capri-windows11-desktop-53221723984`.
- Job x64 na #2016 e run #2015 ainda estavam em validação na última consulta. Buscar logs/conclusão antes de declarar CI completa.
- Runner não concedeu foreground activation; `PrintWindow` capturou o HWND confirmado. A script fixture não aciona approval/deny/resume em Skills/Agents.
- Limitação funcional permanece: `capture_window` é `Unsupported`; smoke não exercita a API UIA de Computer Use contra janela externa. M0013 = 0/6 PASS; 6/6 NOT_VERIFIED.
- Próximo passo: esperar o job x64 completar, corrigir somente falhas observadas e ampliar o guard estático para os cinco métodos UIA já sob `#[cfg(any())]` que ainda não estavam enumerados: `get_focused_element`, `get_focused_element_build_cache`, `get_pattern`, `get_cached_pattern`, `process_id`. Não tocar `main`/merge.

## Continuidade atual — M0013 no HEAD 937aa42 (2027-01-02)

**Fonte de verdade desta atualização:** estado remoto consultado no repositório oficial `lmacrifilho-prog/Capri`; branch `mission/M0013-uia-read-only-inspection`.

- `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`; não foi alterada.
- Código HEAD da missão: `937aa427aaa58be6f7bf734490a22241911d36e8`.
- PR #42: aberta, Draft, não mesclada; base `mission/M0013-computer-use-read-only-isolated` (SHA `246057218530243df0738c1962e5cb8cd51e60cf`).
- PR #42 contém a correção de fila #39; não reaplicar o trabalho dessa PR. PR #37 legada permanece fora da linha de integração. PR #40 é docs/histórico divergente; não adotá-la como branch de trabalho.
- CI #2033 / run `53227960587`: 2/2 SUCCESS em SHA anterior `bda2a7f`, incluindo Windows x64 e Windows 11 GUI com UIA read-only smoke. Não valida commits posteriores.
- Commit `5be095c`: invariantes de snapshot password rejeitam AutomationId e nome acessível. Commit `937aa42`: teste do adapter prova por contador que os getters de labels não são chamados em password.
- CI #2036 (push) permanecia em andamento na última consulta; job x64 na validação completa, GUI skipped por evento push. #2037 tentativa 1 foi cancelada durante a compilação, sem erro de compilador identificado; upload de captura falhou secundariamente porque a captura foi skipped. A tentativa 2 reiniciou o job GUI ID `165062815702` (in_progress); job x64 da tentativa 2 `165062817358` permaneceu cancelled. Consultar os estados atuais antes de qualquer conclusão de CI.
- Cargo.lock versionado (blob `83832c1`, 163682 bytes) não contém pacote UIA. Artefato do Cargo #2033: 165098 bytes, SHA-256 `2b0239f188a874ef5b76ddadf89bb19255db42bc3a2a9e3569ed8089213a8c35`, inclui `uiautomation 0.25.2`. O workflow regenera lock temporário. Risco M0013-R7 aberto; não editar lockfile manualmente.
- M0013 está `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED. `capture_window` permanece `Unsupported`; OCR/integração GPUI e evidência direta por critério pendentes.
- Cargo local NÃO EXECUTADO; workspace não montado e `cargo` não está instalado neste ambiente. Working tree local NOT_VERIFIED.
- Vendor UIA inclui unsafe interno upstream para COM; crates Capri first-party preservam `forbid(unsafe_code)`. Não afirmar que dependências externas não contêm unsafe.

Primeiro passo da próxima sessão: consultar novamente runs #2036/#2037 no SHA `937aa427...`; obter logs/artefatos e verificar os testes novos. Depois, incorporar o lockfile gerado pelo Cargo e seguir a captura read-only em worker separado/limitado. Não alterar `main`, não mesclar, não promover PR Draft, não executar scripts arbitrários e não reabrir missões concluídas.

Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-2032-2037-AND-PASSWORD-PRIVACY-2027-01-02.md`.



## Errata operacional — concorrência CI e filtros Markdown (2027-01-02)

- Os commits Markdown de continuidade dispararam sucessivos eventos PR (#2038–#2045), pois o filtro antigo !**.md não excluía todos os caminhos aninhados. O grupo com cancel-in-progress: true cancelou/substituiu as execuções anteriores; isso também substituiu o push #2036. Não houve erro de compilador observado nesses cancelamentos.
- Corrigido em .github/workflows/windows-ci.yml, commit 353e4023b90e91f51be19c323484f67b7740d89a: exclusões !*.md e !**/*.md adicionadas para push/PR; docs/UI_DESIGN_SYSTEM.md continua explicitamente incluído.
- Branch HEAD 353e402; código Capri 937aa42; main inalterada; PR #42 Draft.
- #2046 push e #2047 PR estavam in_progress na última consulta. #2047 inclui Windows 11 GUI; consultar resultados finais.


## Fechamento de CI desta sessão — atualização final 2027-01-02

- Branch HEAD documental: 5769bdccd2c4f79b1e9b98c1c9aa5ab277cfc896. O código Capri continua em 937aa427aaa58be6f7bf734490a22241911d36e8; workflow atualizado em 353e4023b90e91f51be19c323484f67b7740d89a.
- CI #2047 / run 53300039468, PR event, HEAD 353e402: terminou cancelled em ambos os jobs. A compilação/teste foi cancelada antes da validação do workspace; captura ficou skipped; upload reportou ausência do artefato como consequência. Nenhum erro de compilador/teste foi observado antes da interrupção.
- CI #2046 / run 53300033045, push event, HEAD 353e402: continuava in_progress no job Windows x64, na etapa “Validate toolchain, smoke crate, workspace, and native window lifecycle”; job GUI skipped pelo evento push. Não há resultado final para registrar.
- Commit documental 5769bdc, feito após a correção dos paths, não gerou novo workflow. Isso confirma que as exclusões !*.md e !**/*.md corrigiram os disparos por Markdown aninhado.
- Resultado global: a CI do código 937aa42 permanece NOT_VERIFIED neste ciclo; #2033 anterior (bda2a7f) passou 2/2, mas não cobre os dois commits de privacidade. Não classificar os runs cancelados como falha do código nem como sucesso.


## Snapshot operacional — M0013 após CI #2060 (2027-01-02)

- Repo oficial: `lmacrifilho-prog/Capri`. Branch de código validada: `mission/M0013-uia-read-only-inspection`; SHA de código: `74ff48830147f95ae035d8797f809e66c23f5b4a`.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada. PR #42 permanece aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`.
- CI #2060, job Windows 11 ARM64/x64, SUCCESS: check, fmt, Clippy, workspace tests, build Release, live UIA e live WGC passaram; artifact 18468416908.
- Live UIA identificou e inspecionou o processo alvo com 19 elementos. Live WGC retornou um frame BGRA8 1026×752 / 3.086.208 bytes. Os testes de serviço ocorreram antes do smoke de navegação do shell.
- O job Windows x64 em #2060 ainda estava in_progress; #2059 push também aguardava o job x64. Consultar ambos antes de registrar CI completa.
- O lockfile gerado por Cargo é reproduzível entre push/PR (169346 bytes; SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`), mas o `Cargo.lock` versionado ainda não foi reconciliado.
- O bug de cópia no-padding foi corrigido e seus testes tight/padded/truncated, além do live WGC, passaram. R10 pode ser encerrado.
- M0013 continua IN_PROGRESS; manter 0/6 AC PASS e 6/6 NOT_VERIFIED até evidência individual por AC. R2 (no-input/side effects), R7 (lockfile), R9 (supply-chain) e integração GPUI/model continuam pendentes.
- Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-2060-WIN11-UIA-WGC-2027-01-02.md`.


## Snapshot operacional autoritativo — M0013 após CI #2066/#2067 (2027-01-02)

Fonte: estado remoto atual do repositório oficial `lmacrifilho-prog/Capri`, branch `mission/M0013-uia-read-only-inspection`, PR #42 e workflow runs #2066/#2067. Esta seção supersede snapshots anteriores da M0013 que apontam para #2060/#2064/#2065 ou SHAs anteriores.

- Código validado: `d9eb02b087f00cc87e6946ae8254b692e7a89b9b`.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- PR #42 aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`, sem merge.
- CI #2066 push Windows x64 SUCCESS; CI #2067 PR Windows x64 SUCCESS + Windows 11 GUI SUCCESS.
- Matriz principal: Application 134, Desktop library 29, Desktop binary 2, Domain 47, Infrastructure 107 (2 ignored), skill-catalog integration 1; total 320 passed, 0 failed, 2 ignored. Smoke de integração real Ollama passou; UIA live e WGC live foram invocados explicitamente no Windows 11 e passaram.
- UIA live: 19 elementos delimitados. WGC live: um frame BGRA8 1026×752, 3.086.208 bytes. O processo observer não invocou mouse/teclado/foco/Invoke/Select/SetValue. Screenshots/Tab/Enter ocorreram em processos Capri distintos.
- Server 2022 mantém UIA-only; opções WGC não suportadas resultam em erro explícito/fail-closed. Windows 11 é o runner de WGC live.
- Guard de arquitetura revalidado: camadas, GPUI composition, view sem I/O/rede/processos, crates first-party proibindo unsafe, UIA vendor sem módulos input exportados e 32 métodos mutáveis/foco/eventos compilados fora.
- Lockfile Cargo: 169.346 bytes / SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`, reproduzido em push e PR. Ainda não versionado.
- Riscos: R1/R2/R6/R10 CLOSED; R5 mitigado, fixture password real pendente; R7 OPEN (lockfile versionado); R9 OPEN (auditoria transitiva/SBOM); R11 OPEN (FramePool pode ser recriado dentro do upstream antes do callback, sem limite rígido demonstrado para alocação D3D).
- M0013 permanece IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED até evidências individuais. Testes Cargo locais nesta sessão: NÃO EXECUTADOS; validação veio dos runs remotos identificados.
- Próxima retomada: tratar R11 sem unsafe first-party nem relaxar opções; versionar Cargo.lock autêntico; concluir R9; fixture password; evidências individuais AC-01..06.
- Governança: não alterar main, não mesclar, não publicar, não mudar acesso, não promover PR #42 de Draft; não reabrir missões concluídas.


## Snapshot autoritativo M0013 — ACs revisados (2027-01-02)

- Estado: IN_PROGRESS, **4/6 PASS, 0 FAIL, 2 NOT_VERIFIED**.
- PASS: AC-02, AC-03, AC-05, AC-06. NOT_VERIFIED: AC-01 (falta prova before/after) e AC-04 (falta prova de retenção/egress e integração GPUI/model).
- Fichas: `07_STATE/EVIDENCE/M0013/AC-M0013-01.md` a `07_STATE/EVIDENCE/M0013/AC-M0013-06.md`.
- Código validado d9eb02b; CI #2067 2/2 SUCCESS; main inalterada; PR #42 Draft.
- R5/R7/R9/R11 pendentes; não repetir #2066/#2067, isolamento observer, UIA/WGC smoke nem correção R10.


## Retomada operacional — CI #2077 e CR-0001 (2027-01-02)

- Repositório oficial: `lmacrifilho-prog/Capri`. Branch M0013: `mission/M0013-uia-read-only-inspection`; HEAD documental: `948c5399d2d3add9b92cae9b7f4b55ab4a09bb9e`. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`, sem alteração.
- PR #42 permanece aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`, sem merge.
- CI #2077 / run `53312682477`, evento `pull_request`, HEAD `948c5399d2d3add9b92cae9b7f4b55ab4a09bb9e`: no snapshot de 2027-01-02 14:46:20 UTC, status `in_progress`, sem conclusão. Windows x64 job `165103195112`: bootstrap de Cargo.lock e upload do artefato concluídos; validação de toolchain/workspace/lifecycle em andamento. Windows 11 GUI job `165103195405`: toolchain e cross-linker configurados; teste/build em andamento; smoke UIA/WGC e screenshots ainda pendentes.
- Não classificar #2077 como PASS/FAIL enquanto a execução não terminar. CI #2066/#2067 continua sendo evidência válida apenas para o SHA de código `d9eb02b087f00cc87e6946ae8254b692e7a89b9b`; #2077 é a validação corrente do HEAD documental.
- M0013 permanece `IN_PROGRESS`, **4/6 AC PASS, 0 FAIL, 2 NOT_VERIFIED**. AC-01 aguarda fingerprint externo before/after e contador/event log; AC-04 aguarda prova de ciclo de vida efêmero, ausência de persistência/egress e contrato GPUI/model. R5 (fixture password real), R7 (Cargo.lock versionado), R9 (auditoria transitiva/SBOM) e R11 (limite antes de recriação interna do WGC FramePool) seguem abertos.
- CR-0001 — bounded WGC FramePool: proposta documental isolada em `change/CR-0001-bounded-wgc-framepool`, commit `6f26c79c715b01c7a4b566d6ca6fcac97b1b8071`, baseada no HEAD M0013 acima. É somente proposta; não contém implementação, não foi mesclada e aguarda aprovação humana explícita. Nenhuma mudança crítica de dependência será implementada sem essa aprovação.
- Esta atualização contém somente documentação Markdown; nenhum código, dependência, workflow ou configuração de acesso foi alterado. O workflow exclui Markdown dos gatilhos push/PR, exceto `docs/UI_DESIGN_SYSTEM.md`.
- Evidência detalhada do CI: `07_STATE/EVIDENCE/M0013/CI-RUN-2077-STATUS-2027-01-02.md`.


## Errata operacional — reconciliação CI #2077/#2078 e prompt (2027-01-02)

- Consulta remota após o commit documental `3a6c3286f9207c187236a1545420d935adff3d9d`: branch M0013 avançou apenas em `09_PROMPTS/M0013_NEXT_SESSION_PROMPT.md`; último código validado continua `d9eb02b087f00cc87e6946ae8254b692e7a89b9b`. Compare confirma que os commits desde esse SHA são somente Markdown/evidências.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`. PR #42 continua aberta, Draft, sem merge, base `mission/M0013-computer-use-read-only-isolated`.
- CI #2077 / run `53312682477` (HEAD `948c539`) terminou CANCELLED antes do smoke UIA/WGC final; não é evidência PASS. CI #2078 / run `53313570815` (HEAD `ebc1903`) foi observada IN_PROGRESS às 14:54:32 UTC; reconsultar resultado e jobs antes de concluir. O prompt de continuidade foi corrigido para refletir essa diferença.
- M0013 permanece `IN_PROGRESS`, 4/6 AC PASS, 0 FAIL, 2 NOT_VERIFIED (AC-01 e AC-04). R5, R7, R9 e R11 permanecem abertos.
- CR-0001 permanece PROPOSED e aguarda aprovação humana. Não implementar vendor/fork nem alterar dependência WGC antes dessa aprovação. Em particular, a validação da Capri no callback não intercepta a chamada upstream `FramePool::Recreate` que precede o callback.
- Esta errata é documental. Não alterou código, Cargo manifests/lock, workflow, permissões, branch protection, `main` ou estado Draft; não reabriu missões concluídas.


## Errata — conclusão da CI #2078 (2027-01-02)

- A consulta final ao GitHub confirmou que PR CI #2078 / run `53313570815`, no HEAD `ebc190314e58fa2b5d05981c1ec83b263809aca8`, terminou **CANCELLED** em 14:56:46 UTC.
- Windows x64 foi cancelado durante o bootstrap temporário do Cargo.lock; a validação posterior de workspace/lifecycle foi pulada. Windows 11 foi cancelado durante build/test; o smoke UIA/WGC foi **skipped**. O erro de upload do screenshot é consequência de o artefato não ter sido produzido; não classificar o run como falha de código nem como sucesso.
- #2077 também permanece CANCELLED. A última CI completa 2/2 continua sendo #2067 / run `53309162611`, SHA de código `d9eb02b087f00cc87e6946ae8254b692e7a89b9b`.
- Estado remoto desta errata: branch M0013 em `93f7f6809ba8d738fab5dc06fe84d8ecda5da7c6`; `main` em `4940282a88f95b113654cf379df26d96cdd484f2`; PR #42 aberta/Draft, sem merge. Commits após `d9eb02b` são apenas Markdown/evidências; o código validado permanece idêntico, mas é necessária nova CI completa para confirmar o HEAD de PR depois da sequência de cancelamentos.
- M0013 continua `IN_PROGRESS`, 4/6 AC PASS, 0 FAIL, 2 NOT_VERIFIED. CR-0001 continua PROPOSED, sem aprovação; R5/R7/R9/R11 permanecem abertos.
- Nenhum código, dependência, workflow, acesso, branch protection, `main` ou estado Draft foi alterado por esta errata.


## Snapshot operacional autoritativo — M0013 após CI #2120/#2121 — 2027-01-02

- Repositório oficial: `lmacrifilho-prog/Capri`; branch `mission/M0013-uia-read-only-inspection`; HEAD validado `23eeb3d99b6cb2f47d4d1cb0bb0f19d53df6ede8`.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada. PR #42 aberta/Draft, não mesclada, base `mission/M0013-computer-use-read-only-isolated`.
- CI #2120 push SUCCESS; CI #2121 PR **2/2 SUCCESS** (Windows x64 e Windows 11 ARM64). Release build, Rustfmt, Clippy e suites x64 passaram; Desktop/GPUI 32/32, incluindo clear/route-exit/root-view-drop cancellation. UIA live 19 elementos; WGC live um frame BGRA8 1026×752.
- O processo observer foi isolado dos processos de screenshot/navegação e não invocou APIs de input. Screenshot usa PrintWindow porque o runner não concedeu foreground activation. Artefato Windows 11: ID `18475530641`, SHA-256 `7ddecbeeacd75a0da39f545387256dc1e0cc7279c4ad849c8d99b3da036d1c56`.
- M0013 continua **IN_PROGRESS, 4/6 AC PASS, 0 FAIL, 2 NOT_VERIFIED**. AC-01 requer fingerprint independente before/after e event log/contador externo; AC-04 requer prova instrumentada de ausência de cópias em stores/logs e de persistência/egress.
- R5 fixture password, R7 lockfile versionado, R9 auditoria transitiva completa e R11 limite de resize interno do WGC FramePool permanecem OPEN. CR-0001 permanece PROPOSED e não autoriza alterações do backend.
- Próxima ordem: resolver R7 com o Cargo.lock autêntico de CI e validar `--locked`; completar R9; fixture password R5; produzir evidência independente AC-01 e instrumentação de retenção/egress AC-04. Retomar R11 somente após aprovação explícita de CR-0001.
- Não alterar `main`, não mesclar/publicar, não modificar acesso/branch protection e não mover PR #42 de Draft. Testes locais nesta sessão: NÃO EXECUTADOS; os resultados acima são da CI remota identificada.

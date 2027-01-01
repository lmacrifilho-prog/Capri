## Snapshot vigente — UIA upstream incompatível; baseline restaurado (2027-01-01, America/Sao_Paulo)

- Repositório oficial: https://github.com/lmacrifilho-prog/Capri.
- Branch: `mission/M0013-computer-use-read-only-independent-base`; snapshot funcional restaurado de #1963: `6475fe5021972446b05c72ed499b34151320e284`.
- HEAD antes da restauração: `53696749f0df8795c10cbcc8a985156a74d6631c`; CI #1976 push e #1977 PR terminaram FAILURE por E0432 dentro de `uiautomation 0.26.0`.
- Causa: `core.rs` importa `crate::inputs::MouseButton` incondicionalmente; o módulo `inputs` só existe com feature `input`. Não habilitar `input`, pois ampliaria capacidades de teclado/mouse proibidas em OBSERVE.
- `cargo tree --workspace --locked` e checks de arquitetura passaram antes do Clippy; a compilação do workspace foi interrompida no crate upstream. Sem testes workspace ou capture GUI para estes runs.
- Código, manifesto de Infrastructure e Cargo.lock foram restaurados ao snapshot funcional de #1963; sem dependência UIA/WGC nova.
- Evidência: `07_STATE/EVIDENCE/M0013/UIA-UPSTREAM-COMPATIBILITY-BLOCKER-2027-01-01.md`; handoff: `07_STATE/HANDOFFS/HANDOFF_M0013_UIA_BLOCKER_2027-01-01.md`.
- Implementação real atual: enumeração/revalidação de janelas no worker COM MTA. `inspect_window` e `capture_window` continuam `Unsupported`.
- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED. PR #37 Draft/open/unmerged. `main` inalterada: `4940282a88f95b113654cf379df26d96cdd484f2`.
- Próximo passo: pesquisar wrapper UIA read-only compilável ou desenhar wrapper mínimo, mantendo todos os métodos de ação ausentes, COM confinado ao worker e limites de árvore; WGC é fase separada. Não ativar input ou enfraquecer `forbid(unsafe_code)` nos crates Capri.

---

## Snapshot vigente — após CI PR #37 / run #1963 (2027-01-01, America/Sao_Paulo)

- Repositório oficial e exclusivo: https://github.com/lmacrifilho-prog/Capri.
- Missão ativa: M0013 — Computer Use — inspeção somente leitura; `IN_PROGRESS`.
- Branch: `mission/M0013-computer-use-read-only-independent-base`; snapshot de código validado pela CI: `7e34af00f2eb1a23b43ac8693b6d7c981d106ae6`.
- CI #1963 / run `53212173715`: completed / success; Windows x64 e Windows 11 ARM64, 2/2 jobs SUCCESS. Logs x64 revisados; artefato GUI #18430589251 baixado e inspecionado.
- Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-1963-PR37-2027-01-01.md`; handoff: `07_STATE/HANDOFFS/HANDOFF_M0013_CI1963_2027-01-01.md`.
- Testes: 305 workspace tests / 0 falhas em x64; teste real Ollama separado: 1 passed / 91 filtered, modelo `qwen2.5:0.5b`, streaming /api/chat. Windows 11 também passou fmt/clippy/test/build e os smoke GUI/capturas.
- Artifact ZIP: 21 arquivos, SHA-256 `3fefb8825a181ec3dbf75e6cc7caccbd1fd247260bf598e56c7977d3a5ccb1c9`.
- Limite: o harness `test-window-lifecycle.ps1` opera a GUI do Desktop com Tab/Enter/foco/resize; não é o adapter OBSERVE e não pode ser usado como prova de ausência de input no Computer Use.
- Adapter: enumeração/revalidação de janelas em worker COM MTA. `inspect_window` e `capture_window` continuam `Unsupported`; sem UIA real, WGC, OCR e integração da observação na composition root.
- Critérios M0013: **0/6 PASS, 6/6 NOT_VERIFIED**. CI geral não promove AC.
- PR #37: open, Draft, unmerged; base `mission/M0009-controlled-tool-execution`. Não converter para Ready nem fazer merge.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- M0003/M0004/M0009 permanecem dependências DONE; M0012 não é dependência e nunca deve ser reaberta (DEC-022). Browser M0017A permanece fail-closed.
- Próximo passo: implementar inspeção UIA no worker MTA com superfície privada/read-only e walking explícito de árvore; avaliar WGC em incremento isolado. Sem APIs de input, foco, Invoke, Select, SetValue, scripts arbitrários, unsafe, ou bypass de Policy Engine.

---

## Atualização vigente — M0013 / 2027-01-01 (America/Sao_Paulo)

- Repositório oficial: https://github.com/lmacrifilho-prog/Capri. Não utilizar qualquer outro owner/repo.
- Missão ativa: **M0013 — Computer Use — inspeção somente leitura**, estado `IN_PROGRESS`; dependências M0003, M0004 e M0009 estão DONE por evidência. M0012 não integra a DAG e não será reaberta.
- Branch ativa: `mission/M0013-computer-use-read-only-independent-base`; base `mission/M0009-controlled-tool-execution` (`5284c50a5e525fe2db7d963769384f17390ed964`).
- HEAD de código inspecionado: `088af664af0162c779b98f5b041696924f798e24`. Commits documentais de continuidade foram adicionados na mesma branch; o HEAD remoto mais recente deve ser consultado antes de qualquer nova edição.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2` (merge M0007, 2026-12-18); sem alteração nesta retomada.
- Implementado até o HEAD de código: contratos Domain/Application read-only, deadlines/cancelamento, zeroização do frame transient, adapter Windows em worker COM MTA, enumeração limitada de janelas visíveis e revalidação HWND/PID/TID/process start. HWNDs e estruturas nativas ficam no worker.
- Limitações atuais: UI Automation/árvore de acessibilidade ainda não implementada; captura Windows Graphics Capture ainda não implementada; `inspect_window` e `capture_window` retornam `Unsupported`; sem OCR e sem integração completa do adapter à composition root GPUI. Não declarar Computer Use funcional.
- Dependência adicionada e fixada: `winsafe = "=0.0.29"`, feature `ole`, entrada presente no Cargo.lock. Metadata upstream indica MIT; revisão registrada em `07_STATE/EVIDENCE/M0013/WINDOWS-OBSERVER-ADAPTER-REVIEW-2027-01-01.md`.
- Evidência criada: `07_STATE/EVIDENCE/M0013/WINDOWS-OBSERVER-ADAPTER-REVIEW-2027-01-01.md`. Handoff novo: `07_STATE/HANDOFFS/HANDOFF_M0013_PROGRESS_2027-01-01.md`.
- CI atual: run #1956 / `53209345943` no HEAD de código `088af664af0162c779b98f5b041696924f798e24`; Windows x64 MSVC/Rust 1.100.1 estava `in_progress` na última consulta. Windows 11 GUI foi `skipped` porque o evento era push. Não há resultado PASS confirmado.
- Run anterior #1809 / `52887567191` foi cancelado. Os runs #1797/#1804/#1808 registraram falhas de Rustfmt; não contam como validação positiva.
- Critérios M0013: **0/6 PASS; 6/6 NOT_VERIFIED**. Evidência estática parcial não promove critérios.
- PRs observadas: #32 (M0012, Draft/open/unmerged), #34 (CR-0002, open/unmerged), #35 (CR-0003, open/unmerged). Nenhuma PR M0013 foi encontrada nesta consulta. Sem merge/Ready/release.
- Working tree local não é observável pela integração GitHub: `NOT_VERIFIED`.

## Próxima ação operacional

1. Consultar o run #1956 e conferir o job Windows x64 no SHA exato. Baixar logs somente após conclusão.
2. Se x64 terminar SUCCESS, abrir uma Draft PR de `mission/M0013-computer-use-read-only-independent-base` para `mission/M0009-controlled-tool-execution`, sem merge, para disparar a validação Windows 11 GUI. Se falhar, corrigir somente a falha observada.
3. Inspecionar o diff e o artefato Windows 11 antes de qualquer promoção de AC.
4. Continuar M0013 com UIA/captura real, sem APIs mutáveis e sem sair do escopo.

**Governança:** DEC-022 mantém M0012 concluída somente para MCP (7/7 PASS), sem reabertura. FR-014-BROWSER permanece Must em M0017A/fail-closed; R5 e R2/R8 permanecem em M0017, sem aceite.
---
## Snapshot autoritativo — M0013 em execução (2026-12-30, America/Sao_Paulo)

- Repositório oficial: https://github.com/lmacrifilho-prog/Capri
- Missão ativa: **M0013 — Computer Use — inspeção somente leitura**, estado `IN_PROGRESS`, 0/6 AC PASS e 6/6 `NOT_VERIFIED`.
- Branch: `mission/M0013-computer-use-read-only-independent-base`; base `mission/M0009-controlled-tool-execution`, commit-base `5284c50a5e525fe2db7d963769384f17390ed964`.
- HEAD observado após o primeiro incremento: `8f5db55c2cf1e84f8f8855e7c6f01d1d70887343`.
- Main permanece `4940282a88f95b113654cf379df26d96cdd484f2`. Working tree local não é observável pela integração GitHub: `NOT_VERIFIED`.
- CI push #1797 / run `52886522157`, disparada no HEAD `8f5db55...`: job Windows x64 em execução; o job Windows 11 GUI foi ignorado porque o evento foi push, e será coberto por PR draft depois do primeiro gate. Não há resultado PASS declarado.
- Primeiro incremento de código:
  - `crates/capri-domain/src/computer_use.rs`: IDs opacos, bounds, snapshots de janela/árvore UIA, proteção de password fields, captura BGRA transitória e limites de observação.
  - `crates/capri-application/src/computer_use.rs`: `ReadOnlyDesktopPort` com exatamente três operações observacionais (enumerar, inspecionar e capturar), validação de identidade/limites/árvore e testes unitários com adapter fake.
  - Módulos registrados nos respectivos `lib.rs`.
- Limite real do incremento: ainda não há implementação Windows UIA/COM MTA, Windows Graphics Capture, integração GPUI, nem teste real de ausência de mutação no desktop. Não afirmar Computer Use funcional.
- Dependências M0013: M0003, M0004 e M0009 DONE por evidência. M0013 não depende de M0012.
- **DEC-022 / CR-0001 aprovada:** M0012 DONE apenas para FR-014-MCP (7/7 PASS) e nunca será reaberta. FR-014-BROWSER continua Must e pertence a M0017A (BLOCKED/fail-closed). M0017 audita R5/licenças e R2/R8/DNS; transferência não equivale a aceite.
- PR #32 segue Draft/open/não mesclada; PR #34 permanece independente. Não fazer merge, release, publicação ou alteração de main.

## Estado de critérios M0013

- AC-M0013-01 — `NOT_VERIFIED`: fronteira read-only definida no contrato; falta adapter real e teste de comportamento sem input/side effect.
- AC-M0013-02 — `NOT_VERIFIED`: IDs opacos e vínculo de PID/start time definidos; falta identificação/revalidação real de HWND/janela.
- AC-M0013-03 — `NOT_VERIFIED`: categorias de falha foram estabelecidas no port; falta comprovação de falhas reais de UIA/captura.
- AC-M0013-04 — `NOT_VERIFIED`: buffers limitados e captura transitória; falta provar retenção/ciclo de vida e minimização em runtime.
- AC-M0013-05 — `NOT_VERIFIED`: a interface pública de Application só oferece três operações de leitura; falta revisão do adapter e de todas as fronteiras de API.
- AC-M0013-06 — `NOT_VERIFIED`: testes unitários de contrato escritos; precisam passar em CI e ser complementados por teste de integração Windows que prove que o modo não possui caminho de mutação.

## Próximo passo exato

1. Consultar o run `52886522157` e os logs; corrigir formatação, Clippy, compilação ou testes sem enfraquecer critérios.
2. Quando o gate Windows x64 estiver verde no HEAD correto, abrir uma PR Draft para `mission/M0009-controlled-tool-execution` para disparar o job Windows 11 GUI; não mesclar.
3. Revisar diff integral e desenvolver adapter Windows real, em `capri-infrastructure`, usando worker COM MTA para UI Automation e captura nativa segura; não passar handles/objetos COM crus entre camadas e não introduzir APIs de input.
4. Só atualizar ACs para PASS com evidência real por critério. Manter Browser/CR-0001 fora desta missão.

O restante deste arquivo contém registros históricos de M0010/M0011/M0012 e não deve sobrepor este snapshot vigente.

---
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


## Snapshot de continuidade — M0013 — 2027-01-01

- Repositório oficial: `lmacrifilho-prog/Capri`. Nenhum outro repositório foi usado.
- `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`; não foi alterada.
- Branch ativa: `mission/M0013-computer-use-read-only-independent-base`.
- HEAD atual: `088af664af0162c779b98f5b041696924f798e24`.
- Missão ativa: **M0013 — Computer Use — inspeção somente leitura**, `IN_PROGRESS`; **0/6 AC PASS e 6/6 NOT_VERIFIED**.
- Dependências M0003, M0004 e M0009 constam como DONE por evidências nesta linha de trabalho. M0012 não é dependência; DEC-022 mantém M0012 encerrada somente para o slice MCP e proíbe reabertura.
- Implementação existente:
  - Domain: snapshots de janela/elementos, IDs opacos, limites rígidos, rejeição de accessible name em password fields, frame BGRA efêmero com zeroização.
  - Application: `ReadOnlyDesktopPort` com somente `enumerate_windows`, `inspect_window` e `capture_window`, validação e testes de contrato.
  - Infrastructure Windows: worker MTA com fila de capacidade 1, COM inicializado no worker, HWNDs retidos dentro do worker, enumeração de janelas visíveis, identidade baseada em PID/thread/process-start-time e falhas explícitas.
  - **Inspeção UIA e captura ainda retornam `Unsupported`**. Não há implementação UIA, Windows Graphics Capture, OCR, integração visual GPUI nem prova real de ausência de efeitos externos. Não declarar Computer Use completo.
- O CI #1834 / run `52892273707`, no HEAD `75bd11f18ceae003224d15fb4c78e1ef645889c5`, falhou em Rustfmt no novo `windows_computer_use.rs`. O log identifica somente diferenças de formatação (imports e quebras de linha); o smoke crate passou 1/1. O job Windows 11 GUI foi skipped por evento push. Nenhum AC foi promovido.
- Correção de formatação enviada em `088af664af0162c779b98f5b041696924f798e24`, sem mudança intencional de comportamento, no commit `fix(M0013): apply Rustfmt 1.100.1 to Windows observer adapter`.
- CI #1956 / run `53209345943`: `in_progress/sem conclusão`, HEAD `088af664af0162c779b98f5b041696924f798e24`, evento `push`. Jobs na última leitura:
- Windows x64 MSVC / Rust 1.100.1: in_progress/sem conclusão.
- Windows 11 Enterprise desktop / native GUI smoke: completed/skipped.
- Não foram executados testes locais neste ambiente. A validação atual é exclusivamente a CI remota em curso; não há PASS a declarar.
- PRs de M0013: nenhuma PR aberta para esta branch. PR #32 de integração M0012 continua Draft/open/não mesclada; PRs #34 e #35 de CRs continuam abertas e não alteram `main`.
- Próximo passo: consultar o resultado final do CI #1956. Se o job Windows x64 passar, abrir uma Draft PR para `mission/M0009-controlled-tool-execution` conforme o handoff, para disparar o job Windows 11 GUI. Se falhar, corrigir apenas a causa observada e revalidar. Não fazer merge.


## Precisão de HEAD — atualização 2027-01-01

- HEAD atual da branch após os commits documentais desta atualização: `4104516e99e71aa3c0d4b1efe09c63a6867c8499`.
- HEAD de código submetido ao CI #1956 / run `53209345943`: `088af664af0162c779b98f5b041696924f798e24`.
- Os commits entre o HEAD de código e o HEAD documental atual alteraram somente arquivos Markdown de estado/continuidade; o workflow exclui Markdown do gatilho e nenhum arquivo executável foi alterado depois do commit testado.
- Portanto, #1956 valida o snapshot de código `088af664af0162c779b98f5b041696924f798e24`, não o commit documental `4104516e99e71aa3c0d4b1efe09c63a6867c8499`. O job Windows x64 ainda estava em execução na última consulta; Windows 11 GUI foi skipped pelo evento push.


## Atualização vigente M0013 — após CI #1957 (2027-01-01)

- Repositório: `lmacrifilho-prog/Capri`; branch `mission/M0013-computer-use-read-only-independent-base`.
- HEAD de código: `33587d9be2e67738804149611760db48cbd183a3`; HEAD documental pode avançar por commits Markdown sem alterar o snapshot executado.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; nenhum merge ou alteração foi feito.
- CI #1956 / run `53209345943` terminou **FAILURE** no Clippy workspace: import `prelude::*` não utilizado, `WindowRecord: Copy` inválido por conter `HWND`, e `HWND: Clone` não implementado. Rustfmt workspace passou; o smoke crate passou 1/1; testes/build do workspace não foram executados. Windows 11 GUI foi skipped por evento push.
- Correção aplicada em `33587d9be2e67738804149611760db48cbd183a3`: remoção do import inútil e de `#[derive(Clone, Copy)]` em `WindowRecord`. O HWND continua privado ao mapa do worker e é consultado por referência.
- CI #1957 / run `53209743030`: https://github.com/lmacrifilho-prog/Capri/actions/runs/53209743030; HEAD `33587d9be2e67738804149611760db48cbd183a3`; no último check, Windows x64 estava `in_progress` e Windows 11 GUI estava `skipped` por evento push. Não há PASS final declarado.
- Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-1956-2027-01-01.md`.
- Implementação continua parcial: enumeração de janelas no worker MTA; inspeção UIA e captura continuam `Unsupported`. Sem OCR, integração GPUI ou prova real de ausência de input/side effects.
- M0013 permanece `IN_PROGRESS`, **0/6 AC PASS; 6/6 NOT_VERIFIED**.
- Próximo gate: consultar run #1957; se x64 concluir SUCCESS, abrir PR Draft contra `mission/M0009-controlled-tool-execution` para disparar Windows 11 GUI. Não mesclar. Se falhar, corrigir somente o erro observado.

## Snapshot operacional vigente — M0013 após CI #1957 (2027-01-01)

- Repositório oficial: `lmacrifilho-prog/Capri`; branch `mission/M0013-computer-use-read-only-independent-base`.
- HEAD de código após correção: `b6ef5c0fac175338e9929bf4e6441afaa3875714`; commits posteriores nesta branch atualizam apenas documentação/evidência.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; sem merge ou alteração.
- CI #1957 / `53209743030`, commit `33587d9be2e67738804149611760db48cbd183a3`: FAILURE no Clippy workspace. Diagnóstico: `clippy::unnecessary_lazy_evaluations` em `windows_computer_use.rs:227`, no encadeamento `and_then` que retorna `Unsupported`. A execução parou antes dos testes/build do workspace; Windows 11 GUI foi skipped por evento push.
- Correção mínima no commit `b6ef5c0fac175338e9929bf4e6441afaa3875714`: as duas expressões equivalentes (Inspect e Capture) usam agora `.and(Err(DesktopAdapterFailure::Unsupported))`. Ambas continuam explicitamente `Unsupported`; não houve adição de ação mutável.
- CI #1958 / run `53210056603`, no SHA corretivo: Windows x64 job `164776587889` em execução; GUI skipped por evento push. Aguardar o resultado antes de PR.
- Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-1957-2027-01-01.md`.
- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS e 6/6 `NOT_VERIFIED`. UIA real, captura real, OCR e prova integrada da ausência de input/side effects continuam pendentes.

## Próxima ação
1. Consultar CI #1958, passos e logs no SHA exato.
2. Se Windows x64 terminar SUCCESS em todas as etapas, revisar diff e abrir Draft PR para `mission/M0009-controlled-tool-execution` apenas para acionar Windows 11 GUI; não mesclar.
3. Se falhar, corrigir exclusivamente o diagnóstico concreto.



## Atualização operacional — CI #1958 e revisão da branch (2027-01-01)

- HEAD documental da branch na abertura desta atualização: `52d39caed25a1901016f56ead01af709d02cbfc5`; commits documentais posteriores ao código incluem `a5656430005513c8ee0817a0ef98e83b7c06f005` (pesquisa de dependências) e `52d39caed25a1901016f56ead01af709d02cbfc5` (link da pesquisa no handoff).
- Snapshot de código em validação: `b6ef5c0fac175338e9929bf4e6441afaa3875714`. Os commits posteriores são Markdown; o workflow `.github/workflows/windows-ci.yml` exclui `**.md` dos gatilhos de push/PR, portanto não alteram o snapshot executável da CI #1958.
- CI #1958 / run `53210056603`: continua `in_progress`; job Windows x64 `164776587889` está em execução no step 4 ("Validate toolchain, smoke crate, workspace, and native window lifecycle"). Setup, checkout e instalação do toolchain concluíram com sucesso. O job Windows 11 GUI `164776589655` foi `skipped` por evento `push`. Não há conclusão x64 nem artefato GUI para declarar.
- Revisão estática atual: `windows_computer_use.rs` e `capri-application/src/computer_use.rs` preservam `#![forbid(unsafe_code)]`; a interface continua limitada à observação. Nenhuma chamada de input/padrão de ação foi identificada na inspeção; `inspect_window` e `capture_window` continuam `Unsupported`. Isto não é prova runtime nem PASS de AC.
- Pesquisa documental em `07_STATE/EVIDENCE/M0013/READ-ONLY-DEPENDENCY-RESEARCH-2027-01-01.md`: `uiautomation 0.26.0` e `wgc 3.1.0` são apenas candidatos, com riscos explícitos de superfície API/COM e operação bloqueante/thread affinity. `gdi-capture 0.1.0` foi descartado neste fluxo por API unsafe. Nenhuma dependência foi adicionada ou testada em runtime.
- Comparação da branch com `mission/M0009-controlled-tool-execution`: `104` commits à frente, `0` atrás e `39` arquivos alterados; há conteúdo acumulado de M0012, M0017A e documentos de produto/governança além do código M0013. Revisar o escopo integral antes de qualquer eventual PR. Nenhuma PR M0013 aberta nesta consulta.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; sem merge ou alteração. M0013 permanece `IN_PROGRESS`, `0/6 PASS`, `6/6 NOT_VERIFIED`.
- Próximo gate: consultar #1958 novamente. Só após SUCCESS integral do job x64, revisão do diff e confirmação da base, abrir Draft PR para disparar Windows 11 GUI. Não mesclar. Se x64 falhar, corrigir somente o diagnóstico concreto.


## Atualização após abertura da Draft PR #37 — CI #1958 concluída; CI da PR ativa (2027-01-01)

### CI #1958 — PASS integral no Windows x64

- Run: https://github.com/lmacrifilho-prog/Capri/actions/runs/53210056603
- Evento: `push`; código efetivamente checkout/testado: `b6ef5c0fac175338e9929bf4e6441afaa3875714`.
- Runner: Windows Server 2022 / `windows-2022`; Rust 1.100.1; target `x86_64-pc-windows-msvc`.
- Run final: `completed / success`; job `164776587889`: `completed / success`; job GUI `164776589655`: `skipped` porque era evento push.
- Toolchain smoke: 1 teste passou; build do crate smoke passou.
- Workspace: seis blocos de resultado de teste totalizam 305 testes aprovados e 0 falhas (134 + 29 + 2 + 47 + 92 + 1). A execução direcionada do teste de Ollama também reportou 1 passed / 91 filtered, com instalação do Ollama, pull do modelo, verificação de identidade e streaming `/api/chat` através da Capri.
- Verificações de arquitetura reportaram PASS para direção de dependências Domain/Application/Infrastructure, composição GPUI em Desktop, restrições de import/I/O na view e `unsafe_code` proibido em todos os crates Capri.
- Build Release concluiu. O smoke nativo encontrou um HWND visível e confirmou fechamento da janela e processo terminado com exit code 0.
- Logs completos disponíveis para revisão pelo job x64. Estes resultados validam o snapshot de código indicado; não validam UIA real nem captura Computer Use, que continuam `Unsupported`.

### Draft PR #37 e CI #53211738482

- PR: https://github.com/lmacrifilho-prog/Capri/pull/37 — aberta, `draft=true`, `mergeable=true`, `merged=false`.
- Base: `mission/M0009-controlled-tool-execution` em `5284c50a5e525fe2db7d963769384f17390ed964`; head no evento: `afbfb8e7a642e868e3baf6583fe7a563fa04a9e2`.
- Comparação no momento de criação: 110 commits à frente, 0 atrás; 39 arquivos alterados; 4.376 adições e 122 remoções. O diff contém código e documentos M0013, além de documentos acumulados de governança/produto, M0012 e M0017A. A amplitude exige revisão do escopo e não está aprovada para merge.
- Run PR: https://github.com/lmacrifilho-prog/Capri/actions/runs/53211738482; última consulta: `in_progress`.
- Windows x64 job `164781916665`: setup, checkout e toolchain concluídos; passo de validação do workspace em andamento.
- Windows 11 ARM64 GUI job `164781916984`: checkout, Rust target x64 e configuração do linker MSVC x64 concluídos; passo de build/test do workspace em andamento. Etapa de captura `Capture the Capri window on the Windows 11 desktop and close it` ainda pendente; upload de screenshot também pendente.
- Logs/artifacts desta execução ainda não estavam disponíveis na última consulta; lista de artifacts vazia. Não declarar Windows 11 PASS antes de concluir os jobs e inspecionar o screenshot enviado.
- Não alterar o código nem promover a PR para Ready enquanto a execução estiver ativa; manter Draft e não fazer merge.

### Estado de aceitação

- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS e 6/6 `NOT_VERIFIED`.
- CI x64 e smoke de lifecycle não provam AC-M0013-01 (ausência end-to-end de side effect), AC-M0013-02 (alvo atual exercitado sob janela stale/reutilizada), AC-M0013-03 (falhas reais UIA/captura), AC-M0013-04 (minimização/persistência em captura real), AC-M0013-05 (fronteira completa sem API mutável) nem AC-M0013-06 (teste integrado de inacessibilidade mutável).
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; nenhum merge/release foi realizado.
- Próximo passo: consultar #53211738482 até conclusão; coletar logs e artefatos; inspecionar screenshots; revisar os 39 arquivos da PR e só então decidir se a branch pode seguir para revisão formal. Não marcar AC como PASS com base apenas no build/smoke.

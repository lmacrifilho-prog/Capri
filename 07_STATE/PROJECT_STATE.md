# Estado persistente do projeto Capri

**Atualizado:** 2026-12-23 (America/Sao_Paulo)  
**Repositório:** https://github.com/lmacrifilho-prog/Capri  
**Main:** `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada). **Branch ativa:** `mission/M0013-computer-use-read-only-isolated` (M0013; isolamento em relação à base M0009).  
**Branch M0008:** `mission/M0008-conversation-context-history`; commit funcional validado `7a8ea66f0666d5a64cf4e0cc8857776fd4d146d0`.  
**PR #7:** Draft e aberta, não mesclada.  
**Working tree local:** `NOT_VERIFIED`.

## Estado das missões

- M0003: DONE.
- M0004: DONE.
- M0005: DONE, 6/6 PASS.
- M0006: DONE, 6/6 PASS.
- M0007: DONE, 6/6 PASS; PR #6 integrada.
- **M0008: DONE na branch, 7/7 AC PASS; CI #50397034238 2/2 SUCCESS.**
- **M0009: DONE na branch**, 7/7 AC PASS; CI #567 2/2 SUCCESS no commit de código `3fb53d902140a59190c96f5c94623e25872fff2a`.

## Fechamento de M0008

- AC-01..07 PASS. Fichas individuais em `07_STATE/EVIDENCE/M0008/`.
- CI #50397034238: https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238.
- Windows x64 job `155489637026`: 150 testes do workspace, smoke real Ollama (1 pass), fmt, Clippy e release build.
- Windows 11 GUI job `155489637597`: suíte do workspace, build, smoke de janela/resize/focus e captura.
- Artefato GUI: https://github.com/lmacrifilho-prog/Capri/actions/runs/50397034238/artifacts/17272580938.
- DEC-017 resolveu B-002; DEC-018 resolveu B-007.
- Renomeação em `FEATURE-M0008-CONVERSATION-RENAME.md`.
- R2/R3/R4 mitigados com resíduos descritos em `RISK-M0008-R2-R3-R4.md`: usuário não teve sua própria instalação Ollama verificada; orçamento não é tokenizer exato; teste GPUI não é UAT físico com perfil pessoal.
- R5 mitigado com limitações; R6 aceito com risco residual.
- `main` continua em `4940282a88f95b113654cf379df26d96cdd484f2`; PR #7 requer revisão e aprovação humana específica antes de merge.


## Abertura da M0009 — 2026-12-22

- Branch: `mission/M0009-controlled-tool-execution`.
- Base: `33010bb3da264a47e8fe7f4fe561cd3f95c86992`; CI #50460977467 com 2/2 jobs SUCCESS.
- Dependências M0003/M0008 verificadas por evidência. M0008: 7/7 AC PASS.
- PR #7 permanece Draft e sem merge; `main` permanece inalterada. Working tree local continua `NOT_VERIFIED`.
- Inspeção de arquitetura: modular monolith de quatro crates. Criado `capri_domain::tools` com ToolId, ToolVersion, ToolRisk, ToolPermission, ToolOrigin, ToolValue, ToolSchema e ToolManifest; testes adicionados. Runtime de execução ainda ausente.
- CI #51138211275 falhou em `cargo fmt --check` no commit `8936ab9976008bd66026f6604b1b9b990d948d0c`; correções adicionais aplicadas no commit `2933cfb0a42bd33ebba21e72572d78d9c3a8107d`, após a CI #51138458205 ainda apontar diferenças de Rustfmt no commit `2ede38b...`. CI do HEAD atual ainda não observada; Clippy, testes e build não foram alcançados. AC-M0009-01..07: `NOT_VERIFIED`.

## M0009 — estado atualizado em 2026-12-22

- Estado: IN_PROGRESS. Implementação do pipeline presente na branch mission/M0009-controlled-tool-execution.
- Último commit de código: 618f277dc733672e04b84eea8ec855709c0bc732. Commits seguintes adicionam evidências/documentação, sem alterar código.
- HEAD documental ao iniciar esta atualização: 8c04517d7c7d9daf86cf51183b67515ce453a724.
- PR #8: Draft, aberta, head branch M0009, base mission/M0008-conversation-context-history. PR #7 segue Draft. Nenhuma mesclada.
- Main permanece 4940282a88f95b113654cf379df26d96cdd484f2.
- Entrega: contratos Domain; registry/policy/approval ledger/dispatcher em Application; executor text-metrics; audit SQLite; persistência em diretório protegido; dispatcher e audit sink ligados no bootstrap Windows.
- A política no bootstrap permanece vazia. Nenhum grant implícito existe; ferramenta de demonstração não fica habilitada por padrão.
- ToolApprovalPort e testes de aprovação/negação existem. Modal/broker GPUI não está conectado; manter tools sensíveis bloqueadas até existir broker visual e grants explícitos.
- Sete fichas de AC criadas em 07_STATE/EVIDENCE/M0009/; todas NOT_VERIFIED.
- CI #558/#559/#562 identificaram erros de Rustfmt corrigidos até 618f277. CI #564 (run ID 51147020392) última consulta IN_PROGRESS, sem artefato GUI.
- ACs: 0/7 PASS, 0 FAIL, 7 NOT_VERIFIED. Não declarar CI verde enquanto os dois jobs e inspeção da captura não terminarem.
- Working tree local do usuário: NOT_VERIFIED.


## M0009 — encerramento em 2026-12-22

- Estado: **DONE**, 7/7 AC PASS, na branch `mission/M0009-controlled-tool-execution`.
- Commit de código validado: `3fb53d902140a59190c96f5c94623e25872fff2a`; commits seguintes são documentação/evidência.
- CI #567: https://github.com/lmacrifilho-prog/Capri/actions/runs/51148576612 — Windows x64 e Windows 11 Enterprise GUI, 2/2 SUCCESS.
- Os cinco crates reportaram 180 testes aprovados por job, zero falhas. Rustfmt, Clippy, build release, smoke real Ollama e GUI smoke passaram.
- Captura GUI (artefato #17586491309) inspecionada; janela, Provedores, foco, seleção, resize e encerramento limpo verificados. O runner negou foreground activation e o script usou PrintWindow no HWND validado.
- Evidências: `07_STATE/EVIDENCE/M0009/AC-M0009-01.md` a `AC-M0009-07.md`, todas PASS; relatório de CI em `CI-RUN-51148576612-2026-12-22.md`.
- Limitação/gate: broker/modal GPUI não conectado. Bootstrap não concede grants, e tools sensíveis ficam desabilitadas. B-008/M0009-R6 deve ser resolvido antes da primeira tool Sensitive/Destructive.
- PR #8 Draft sobre M0008; PR #7 Draft. Nenhuma mesclada. Main permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- Working tree local do usuário: `NOT_VERIFIED`.


## M0010 — validação e promoção dos critérios (2026-12-22)

- **Estado: IN_REVIEW — 7/7 AC PASS.** Código validado no commit `9a3ed2e887d7736fc2c02f2b6a84f04a54db1fd7`; documentação/evidências sincronizadas no commit `f1f2f0843cb3ee3067847a03bec98607928e00b8`.
- Branch: `mission/M0010-skill-system`. PR #9 segue Draft e não mesclada; main permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- CI PR #629: https://github.com/lmacrifilho-prog/Capri/actions/runs/51219487550 — 2/2 SUCCESS. Windows x64 job `158205696543` e Windows 11 Enterprise GUI job `158205696291` SUCCESS. Push CI #628 também SUCCESS.
- Rustfmt, Clippy (`-D warnings`), testes do workspace, build release e smoke de janela nativa passaram. Grupos de testes do log x64: Application 75; desktop/GPUI 27; binário desktop 2; Domain 30; Infrastructure 59; smoke de toolchain 1.
- Windows 11: build release, janela nativa, captura, resize/DPI, foco/seleção via Tab/Enter e encerramento limpo. Foreground activation não foi concedida; captura por PrintWindow no HWND verificado.
- Artefato GUI #17616425367: https://github.com/lmacrifilho-prog/Capri/actions/runs/51219487550/artifacts/17616425367 — 7 arquivos; digest SHA-256 `2010d239ecf3ff570ec6bdeed31764512bbcd12c9b118910dccd98f3d653df56`. Captura principal inspecionada: shell renderizado e Skills/M0010 na navegação. Não há screenshot dedicada da tela de revisão.
- AC-M0010-01..07: **todas PASS**, fichas em `07_STATE/EVIDENCE/M0010/`; relatório `CI-RUN-51219487550-2026-12-22.md`.
- AC-03: revisão GPUI expõe capability, versão, risco, permissões e botões Aprovar/Negar; teste de aprovação única passou. O teste injeta o estado de revisão e não simula clique ponta a ponta; o artifact GUI não captura essa tela.
- Limitações: catálogo em memória e file picker ausente (B-009); dependências precisam estar previamente ativas; cancelamento de executor é cooperativo. B-008 permanece GATED para ferramentas Sensitive/Destructive. Nenhum grant foi concedido.
- **M0010 permanece IN_REVIEW**, não DONE. B-009 (SQLite + seletor GPUI) e testes de clique Aprovar/Negar foram implementados na branch; CI #693/#694 no HEAD `2f88a305` está revalidando. Captura gráfica dedicada da tela de revisão ainda pendente. Não iniciar M0011.


## M0010 — snapshot operacional atualizado (2026-12-23)

- Branch de código: `mission/M0010-skill-system`; último commit de código: `0f7c13755f585d65dd13f91e227ecf9104c88d38`. Commits posteriores nesta sequência atualizam apenas evidências Markdown.
- PR #9 está aberta, Draft e não mesclada. Main não foi alterada.
- A baseline #629/#639 tem 7/7 AC PASS; a implementação posterior acrescentou persistência SQLite, seleção/importação por pasta e testes de cliques GPUI em Aprovar/Negar. A suite ampliada está em revalidação.
- CI #705 (#51326317262) parou em Rustfmt no teste end-to-end. Commit `0f7c137` corrige o formato; [CI #706](https://github.com/lmacrifilho-prog/Capri/actions/runs/51326520922) é a validação completa atual.
- B-009 está implementado na branch, mas não é promovido a RESOLVED/PASS até CI #706 2/2 SUCCESS e revisão do artefato Windows 11.
- Não há screenshot dedicada da tela de revisão; há árvore de acessibilidade e cliques GPUI testados. Avaliar R2 com base no resultado #706 e no DoD, sem inventar captura.
- B-008 continua GATED. M0010 permanece IN_REVIEW; não iniciar M0011 nem mesclar PR #9 sem autorização específica.


## M0010 — estado após gates de código e B-009 (2026-12-23)

- Branch mission/M0010-skill-system; HEAD validado a5834c30969dc92d55d10949e9854709ad514086. Main 4940282a88f95b113654cf379df26d96cdd484f2 inalterada.
- PR #9 Draft, aberta e sem merge. CI push #712 Windows x64 SUCCESS; CI PR #713 Windows x64 + Windows 11 GUI 2/2 SUCCESS no mesmo HEAD.
- Testes: Application 78; Desktop/GPUI 28; startup 2; Domain 30; Infrastructure 64; integração skill_catalog_import 1. Rustfmt, Clippy, Release build, smoke real Ollama e lifecycle Windows passaram.
- B-009 RESOLVED/PASS: diretório real → filesystem reader → Domain/Application → SQLite → reopen → ImportedInactive; ativação sem consentimento negada e executor permanece 0.
- PR #10 / CI #716: 2/2 SUCCESS nos dois runners, com asserção geométrica para clique Negar. PR permanece Draft sem merge.
- PR #12: artefato #17661303594 mostra a fixture inativa e permissões, mas painel de revisão e botões Aprovar/Negar estão cortados. Gate visual não passou; correção solicitada.
- AC-03 comportamental PASS; R2/captura visual suplementar permanece IN_REVIEW. B-008 GATED; cancelamento cooperativo.
- PR #10/#12 Draft, PR #11 fechada como duplicata. Não iniciar M0011.


## M0010 — resultado inicial da PR #12 (2026-12-23)

- PR #12 / CI #722 terminou 2/2 SUCCESS no HEAD 02ae8d3; push #721 também terminou SUCCESS.
- Artefato #17661303594 inspecionado: captura Skills mostra a fixture inativa, capability, risco e permissão, mas o painel de revisão e os botões Aprovar/Negar estão fora da área capturada. Gate visual reprovado nesta tentativa.
- Solicitação de correção registrada na PR #12; M0010-R2 continua IN_REVIEW. B-009 permanece RESOLVED/PASS. M0010 não está DONE.
## M0010 — gate visual da revisão concluído (2026-12-23)

- PR #12 HEAD `cb7ef1735f07674adc99c7ede5d036feb6f71a2f`; [CI #730](https://github.com/lmacrifilho-prog/Capri/actions/runs/51403566030) terminou **2/2 SUCCESS**, Windows x64 + Windows 11 Enterprise GUI.
- Artefato [#17692207633](https://github.com/lmacrifilho-prog/Capri/actions/runs/51403566030/artifacts/17692207633) inspecionado: captura Skills 1044×788 mostra integralmente o painel de revisão, metadados e botões Aprovar ativação/Negar.
- M0010-R2: **MITIGATED — VISUAL GATE PASS**. Evidência em `07_STATE/EVIDENCE/M0010/CI-RUN-51403566030-2026-12-23.md`.
- Fixture manteve `ImportedInactive`; nenhum clique de decisão, grant ou execução ocorreu. B-008 permanece GATED.
- M0010 permanece IN_REVIEW até DoD final; PR #9 e #12 Draft, sem merge. M0011 não iniciada.


## M0010 — revisão final do DoD (2026-12-23)

- Branch `mission/M0010-skill-system`; HEAD documentado após avaliação: `6ff0b48bfb86db26b8ea20b659375638e2bcea2c`; commit integrado de código/captura/viewport: `d35764db7df9d098eccaf7d7222caaf89e03b39f`.
- PR #9 aberta/Draft/sem merge. PR #10/#12 seguem Draft; alterações auxiliares integradas na branch M0010.
- Gate visual M0010-R2 PASS em CI #730 2/2, artefato #17692207633 inspecionado. B-009 PASS pela CI #713 2/2 e teste integrado no HEAD a5834c3.
- CI #733 foi push-only e não executa job Win11; CI PR 2/2 no HEAD integrado ainda necessária.
- DoD não satisfeito: M0010-R7 TOCTOU no leitor de diretórios permanece OPEN; B-010 criado para mitigação/testes.
- GitHub API observada retornou repositório público (`private=false`/`visibility=public`), divergindo de DEC-004. R-011/B-011 aguardam confirmação humana; não alterei visibilidade.
- B-008 permanece GATED; nenhum grant Sensitive/Destructive. Main inalterada; working tree local NOT_VERIFIED; M0011 não iniciada.


## M0010 — snapshot final dos gates técnicos (2026-12-23)

- CI PR #760 / run 51419749656 concluiu **2/2 SUCCESS** no HEAD documental 56d8fdd7fc9b42dcb5f43c2ce4435a5f805d7972, incluindo o código de hardening e133c7b.
- Windows x64 e Windows 11 passaram Rustfmt, Clippy -D warnings, testes workspace --all-targets --locked e Release build --locked.
- Suites em cada target: Application 78, Desktop/GPUI 28, Startup 2, Domain 30, Infrastructure 67, skill_catalog_import 1.
- AC-M0010-01..07 revalidados PASS. B-009 PASS; B-010/M0010-R7 PASS (handle-relative/no-follow/validação do handle/limite de enumeração); M0010-R2 PASS com inspeção da captura #17701510294.
- Captura Skills 1044×788, SHA-256 e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418. Fixture ImportedInactive, sem grants ou execução.
- Evidência detalhada: 07_STATE/EVIDENCE/M0010/CI-RUN-51419749656-2026-12-23.md.
- B-011: usuário autorizou tornar o repo privado segundo DEC-004. API ainda retorna public; conexão GitHub não expõe mutation de visibilidade. Estado AUTHORIZED — ACTION PENDING, não concluir antes de verificar private=true.
- PR #9 segue aberta/Draft/sem merge; revisão formal pendente. Main 4940282a88f95b113654cf379df26d96cdd484f2 inalterada; B-008 GATED; M0011 não iniciada. cargo audit/SBOM não executados.
- M0010: gates técnicos PASS; status global IN_REVIEW até privacidade aplicada/verificada e review formal do PR.


## M0010 — atualização vigente em 2026-12-23 (DEC-019 / B-012)

- Branch `mission/M0010-skill-system`; HEAD de código atual: `62c20d0aa83f6b32156d4897d43e9cbbd766f29e` (verificar ref antes de qualquer nova escrita, pois há agentes paralelos).
- DEC-019 aprovada: Capri pode permanecer público; supersede somente a cláusula de visibilidade privada da DEC-004. B-011 `N/A_APPROVED`; R-011 `CLOSED`. Não mudar visibilidade.
- AC-M0010-01..07 PASS; CI PR #760 2/2 SUCCESS. B-009 PASS; B-010/M0010-R7 PASS; visual gate M0010-R2 PASS.
- B-012/M0010-R8: correção no commit `62c20d0` para incompatibilidade Domain (SkillId até 96) × SQLite (64). Migração v2 mantém migração v1 e seus registros, amplia limite para 96 e testa migração legado + ID máximo.
- CI PR #51425758599 e push #51425747105 no commit 62c20d: pendentes no momento deste registro. B-012 não é PASS até 2/2 SUCCESS.
- PR #9: aberta, Draft, não mesclada. Revisões e comentários formais inexistentes na última consulta. Nenhuma revisão de aprovação foi criada pela própria sessão. Revisão formal independente ainda pendente.
- B-008 continua GATED; nenhum grant Sensitive/Destructive. `cargo audit` e SBOM continuam atribuídos a M0017 e não foram executados aqui.
- Main `4940282a88f95b113654cf379df26d96cdd484f2` permanece inalterada. Não mesclar nem iniciar M0011 neste estágio.


## M0010 — validação B-012 concluída (2026-12-23)

- HEAD validado: `8ff51caf297c1dd12580e220d85225abfbebd47d`; branch `mission/M0010-skill-system`.
- CI PR #51429298118 **2/2 SUCCESS** e push #51429280224 SUCCESS. Windows x64 e Windows 11 passaram Rustfmt, Clippy `-D warnings`, workspace tests e Release build.
- Suítes por target: Application 78, Desktop/GPUI 28, Startup 2, Domain 30, Infrastructure 71, skill_catalog_import 1 — sem falhas.
- B-012/M0010-R8 RESOLVED/PASS: migrações V1/V2 preservadas, V3 amplia `files_json` para 1 MiB, checksums runtime e quatro regressões passam.
- Artefato Windows 11 #17704905129 baixado e inspecionado. PNG 1044×788, DPI 96, SHA-256 `e50c307b91e325ccffa5afa466c4731060accef280d1464fa8e41ff9c43a6418`; painel e botões completos. Fixture sem ativação.
- AC-M0010-01..07, B-009, B-010 e M0010-R2 PASS; B-011 N/A_APPROVED pela DEC-019.
- PR #9 segue Draft/aberta/sem merge, sem review formal independente; main `4940282a88f95b113654cf379df26d96cdd484f2` intacta.
- M0010 permanece **IN_REVIEW** apenas para decisão/revisão formal da PR #9. B-008 continua GATED; M0011 não iniciada. `cargo audit`/SBOM seguem no gate M0017.

## Estado vigente — M0010 encerrada e M0011 iniciada (2026-12-23)

- M0010: **DONE, 100%, 7/7 AC PASS**. PR #9 merged na branch M0009 em 2026-12-23; merge commit `d8e39f2d8d917e51c3e9d94e2aceb7a38fa22c43`. CI final do HEAD documental #51433059000 2/2 SUCCESS. `main` permanece inalterada.
- M0011: **IN_PROGRESS**. Branch `mission/M0011-agent-orchestration`, PR #13 Draft, base `mission/M0009-controlled-tool-execution`. A branch foi originada do HEAD M0010 `4e5e5cf8bb3a5f7f126f15fef89b23872d177870`, que integra como segundo parent do merge de M0010 no ramo M0009.
- Implementação inicial: `capri-domain::tasks` com TaskId/TaskDefinition/TaskGraph, DAG/topological sort, validation, budgets, state machine, resume decisions; `capri-application::agent_orchestration` com DelegationScope, TaskCancellation, TaskScheduler, checkpoint snapshot e TaskCheckpointStore port.
- CI inicial #51442832476 falhou somente em Rustfmt; correções formatadas foram aplicadas. Novas execuções push/PR foram disparadas; o resultado do HEAD atual ainda precisa ser verificado.
- M0011 ACs: 0/7 PASS; 7 NOT_VERIFIED. AC-01/02/03/04/05/07 possuem testes iniciais no código, pendentes de CI. AC-06 ainda não possui adapter SQLite durável; somente contrato/snapshot.
- Pendências: integrar tool gateway delegado ao ToolDispatcher/Policy Engine; persistir checkpoints em SQLite com sequência atômica; completar recuperação/replay seguro e logs/progresso observáveis; validar budgets e cancelamento em testes; produzir fichas/evidências por AC.
- Segurança: B-008 continua GATED; nenhum grant Sensitive/Destructive; nenhuma tool sensível habilitada. Nenhum prompt, output ou segredo é persistido nos checkpoints desenhados.
- PR #8 (M0009) segue Draft e não mesclada; PR #7 (M0008) segue Draft. A integração M0010 é na branch M0009, não em main.
- Working tree local: NOT_VERIFIED; alterações foram feitas remotamente por commits GitHub na branch M0011.

## Atualização M0011 — incremento SQLite/gateway (2026-12-23)

- HEAD de trabalho antes desta atualização documental: `7377af2f56f599ee80c6152c0eca2a0777027adb`; branch `mission/M0011-agent-orchestration`; PR #13 Draft.
- `SqliteTaskCheckpointStore` implementado e exportado no crate Infrastructure; migração V1 com checksum, gravação `BEGIN IMMEDIATE`, sequence monotônica e `load_latest` validado em testes in-memory e arquivo reaberto.
- `DispatcherBackedAgentToolGateway` implementado na Application; valida subset de permissions e encaminha via ToolDispatcher. Cancelamento compartilhado chega ao dispatcher/executor.
- `TaskScheduler::checkpoint` agora exige efeito/retry safety explícitos por tarefa; metadados ausentes falham fechados. `TaskCheckpoint` limita 128 snapshots e tentativas conforme hard cap.
- Run PR #51443992591 no HEAD `7377af2f56f599ee80c6152c0eca2a0777027adb` estava em execução (Windows x64 e Windows 11 GUI) na última consulta. Falhas anteriores de CI foram apenas Rustfmt em HEADs intermediários, corrigidas; nenhuma CI 2/2 SUCCESS do HEAD validado foi registrada ainda.
- AC-M0011-01..07 permanecem 7 NOT_VERIFIED. AC-06 ainda requer audit trail temporal de estados/correlation IDs para reconstrução; UI de progresso real ainda pendente.

## M0011 — atualização completa de Domain/Application/Infrastructure (2026-12-23)

- Branch ativa: `mission/M0011-agent-orchestration`; PR #13 Draft; base M0009 em `d8e39f2d8d917e51c3e9d94e2aceb7a38fa22c43`.
- Domain: grafo DAG, validação de ciclos/referências, hierarquia de delegação, permissions subset, hard budgets, state machine e regras de resume.
- Application: TaskScheduler, cancelamento hierárquico, deadline, partial outcome, approval lifecycle explícito, OrchestrationSession, TaskAuditSink, diário temporal sanitizado e DispatcherBackedAgentToolGateway com enforcement via ToolDispatcher.
- Infrastructure: SQLite checkpoint store e SQLite append-only task audit sink; ambos com migration checksum e transações; audit append e checkpoint save exatos são idempotentes após commit ambíguo.
- OrchestrationSession persiste evento inicial, flush de `Running` antes de entregar token ao worker e checkpoint após persistência dos eventos. Teste end-to-end confirma reopen de ambos os adapters no mesmo arquivo SQLite.
- Evidence docs: `07_STATE/EVIDENCE/M0011/AC-M0011-01.md` até `AC-M0011-07.md`; todos permanecem NOT_VERIFIED.
- CI push #51445193952 falhou exclusivamente em Rustfmt no HEAD `e2ecdf047c265d18d97deda73eae4d250646f04d`. Os diffs foram corrigidos em commits posteriores. PR CI #51445473294 foi disparada para HEAD `24aefe3437016d62fa49d0b12c142277f0b43a9e`; resultado ainda pendente na última consulta.
- 7 ACs: **0 PASS, 7 NOT_VERIFIED**. Sem promoção até Windows x64 + Windows 11 2/2 SUCCESS, inspeção de logs/artefatos e revisão de gaps.
- Gaps conhecidos: restore/resume completo do scheduler após restart; UI de progresso; conexão do broker de aprovação humana; ligação a executor de agente real. Nenhum grant Sensitive/Destructive; B-008 GATED.
- Main `4940282a88f95b113654cf379df26d96cdd484f2` permanece inalterada. Working tree local não observada; alterações realizadas remotamente na branch de missão.
## M0011 — recuperação, fingerprints e validação pendente (2026-12-23)

- Restore após reinício implementado em `TaskScheduler::restore` e `OrchestrationSession::restore`, reconciliando checkpoint + audit tail.
- Checkpoint vincula run ID, sequência, high-water mark do audit, timestamp original, tokens acumulados, snapshots e fingerprints SHA-256 do grafo e do budget.
- Restore valida identidade da execução, IDs do grafo, fingerprint do grafo, fingerprint do budget, sequência contínua, transições, tentativas e consumo de tokens. Qualquer divergência invalida a recuperação.
- Tarefas que estavam Running/Cancelling e têm side effect incerto são `OutcomeUnknown`; retry exige `confirm_outcome_unknown_retry`. `Completed` é restaurado como Succeeded; `NotStarted` pode voltar à fila; `WaitingApproval` requer decisão humana renovada.
- Sem checkpoint, o restore exige journal completo com inicialização explícita de todas as tarefas e preserva o timestamp original para o deadline.
- Ciclos de dependência que exigiriam um descendente antes do pai (`ParentDependencyCycle`) são rejeitados para evitar deadlock do scheduler.
- Testes adicionais: restore de side effects, audit tail, graph drift, budget expansion, inicialização incompleta, approval pendente e fluxo SQLite com múltiplas reaberturas.
- Estado de aceitação: AC-M0011-01..07 continuam `NOT_VERIFIED` até CI 2/2 no HEAD final e inspeção dos resultados. Não declarar PASS por código ou testes escritos.
- Gaps restantes: interface GPUI de progresso ainda não recebe uma sessão/runtime de agente; broker visual de aprovação humana ainda não conectado; executor/runtime real de agente ainda não ligado. B-008 permanece GATED.
- A branch M0011 e PR #13 continuam em Draft, base M0009. `main` permanece inalterada.
## M0011 — preparação de encerramento (2026-12-24)

- Estado: IN_PROGRESS; PR #13 Draft e aberta; branch mission/M0011-agent-orchestration. No início desta atualização, o HEAD documental era 8326a863feda74aee0fceb4e1f64a05d8dc68acb; o último commit com alterações de código/testes é 05d0e4e361c8d114dac5e97314ce35983a8116e9 e o snapshot de evidência AC-07 subsequente é 0d66e80f8bf32bb897d56388899c678572e6b778.
- Implementação integrada: task graph/budgets, scheduler e delegação restrita; gateway exclusivamente via ToolDispatcher; cancelamento cooperativo e resultados parciais; audit trail e checkpoints SQLite; restore por journal + checkpoint e fingerprints; registro persistente de definição da execução; retomada explícita após restart.
- Ações humanas recuperadas: aprovar e negar cada tarefa WaitingApproval individualmente, com eventos auditados, sem iniciar worker ou habilitar permissões; retomar execução é ação separada. OutcomeUnknown mantém confirmação específica de retry.
- Correção de CI aplicada: removido Role::Alert de gpui::Div, API não suportada pela versão pinada. Teste novo cobre negação individual após restart. AC-M0011-07 continua NOT_VERIFIED até validação.
- CI PR #1166 / run 51583259371 foi disparada no commit de código/evidência 0d66e80; resultado e artefatos precisam ser consultados antes de promover qualquer AC. O run anterior #1155 falhou na compilação por Role::Alert; a correção está no commit posterior.
- Estado dos critérios: AC-M0011-01..07 = 0/7 PASS, 7/7 NOT_VERIFIED. Próximos gates: confirmar Windows x64 e Windows 11 2/2; inspecionar captura GUI; revisar logs, migrations/checksums e cobertura de cada AC; registrar riscos residuais.
- Riscos: R1/R2 mitigados em código por audit-tail replay e restore fail-closed, validação pendente; R3 possui broker UI do ToolDispatcher e ações individuais de aprovação/negação pós-restart; R4 cancelamento continua cooperativo e aceito com risco residual; R6 minimização de dados aceita. B-008 permanece GATED.
- Governança: main 4940282a88f95b113654cf379df26d96cdd484f2 inalterada. Não fechar missão como DONE, não converter PR para Ready e não mesclar até todos os gates e autorização humana.

## M0011 — validação final técnica (2026-12-24)

- CI PR #1188 / run 51588540255 terminou **2/2 SUCCESS** no código `d0f22708136a5f56b064daf10dc39b239a065374`: Windows x64 MSVC e Windows 11 Enterprise em host ARM64 com target x64; Rust/Cargo 1.100.1.
- Rustfmt, Clippy `-D warnings`, testes workspace e Release build passaram nos dois jobs. Suítes por target: Application 117, Desktop/GPUI 29, Startup 2, Domain 41, Infrastructure 90 e `skill_catalog_import` 1 — **280/280 testes**; smoke de toolchain 1/1. No job x64, integração Ollama real 1/1.
- Artifact Windows 11: 17768923162; ZIP SHA-256 `cddfb2c0bbf4679ca0790c9dd45371a925e82e39f1fb030930c7bc6ef5f267da`. Captura Agents 1044×788, DPI 96, PNG SHA-256 `c8272af7858c02881bb38e43e7c672db0cde20179377a7ce2ab6d66b049693e8`; foreground activation não foi concedida, então o HWND verificado foi capturado via PrintWindow.
- Inspeção visual confirmou WaitingApproval recuperado, Aprovar/Negar individuais e Retomar separadamente visíveis. Nenhum botão foi ativado.
- **AC-M0011-01..07: 7/7 PASS.** Evidência detalhada em `07_STATE/EVIDENCE/M0011/CI-RUN-51588540255-2026-12-24.md`.
- Limitações: runner executa tarefas prontas sequencialmente por opção conservadora; cancelamento é cooperativo; audit e checkpoint são stores SQLite separados, com replay idempotente e restore fail-closed.
- B-008 continua GATED; nenhum grant Sensitive/Destructive. PR #13 continua Draft e aberta; main permanece `4940282a88f95b113654cf379df26d96cdd484f2`. M0011 permanece `IN_REVIEW` até revisão formal/decisão de merge; nada foi mesclado.

## M0011 — validação atualizada após CI #1203 (2026-12-24)

- Estado: **IN_REVIEW — 7/7 AC PASS**. PR #13 Draft, aberta e não mesclada; branch `mission/M0011-agent-orchestration`, base M0009.
- Código validado: `a50d44d01bf554cf2af881ad9f3beb3847e155c8`. CI [#1203 / run 51597484907](https://github.com/lmacrifilho-prog/Capri/actions/runs/51597484907) terminou **2/2 SUCCESS** em Windows x64 e Windows 11 Enterprise host ARM64 / target x64.
- Rustfmt, Clippy `-D warnings`, workspace tests e Release build locked passaram. Por target: Application 119/119; Desktop/GPUI 29/29; Startup 2/2; Domain 41/41; Infrastructure 90/90; skill_catalog_import 1/1 — **282/282**.
- Novos testes do runner: `runner_executes_independent_ready_tasks_concurrently_within_budget` e `runner_serializes_tasks_with_mutating_or_shared_resource_permissions`. Somente tarefas com escopos de leitura podem compartilhar lote; permissões mutáveis/rede/desktop são exclusivas. Transições, tokens, audit e checkpoints continuam serializados.
- Integração Ollama real no x64: Windows Ollama oficial, `qwen2.5:0.5b`, identidade verificada e streaming real `/api/chat` — 1/1 PASS.
- Artefato visual Windows 11: [17771744892](https://github.com/lmacrifilho-prog/Capri/actions/runs/51597484907/artifacts/17771744892); ZIP SHA-256 `6e7a910dba6b30f97a143cdb15947a7a91335615a9d7efd7f730c7820ee5cdab`. Captura Agents 1044×788 / DPI 96, PNG SHA-256 `c8272af7858c02881bb38e43e7c672db0cde20179377a7ce2ab6d66b049693e8`; inspeção confirmou Aprovar/Negar individuais e Retomar separado. Nenhum controle de decisão foi acionado.
- Evidência central: `07_STATE/EVIDENCE/M0011/CI-RUN-51597484907-2026-12-24.md`; AC-M0011-01..07 revalidados.
- Limitações: cancelamento cooperativo e stores SQLite separados permanecem riscos residuais, mitigados por journal-before-checkpoint, replay idempotente e restore fail-closed. B-008 permanece GATED.
- Governança: PR #13 continua Draft, sem merge. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`. Revisão formal independente e decisão humana pendentes; M0012 não iniciada.


## M0011 — revalidação de hierarquia e deadline (2026-12-24)

- CI [PR #13 / run #1220 / ID 51604853499](https://github.com/lmacrifilho-prog/Capri/actions/runs/51604853499) terminou **2/2 SUCCESS** no código `5638c50e8d18983f0640762a092e268dd3ec243b`.
- Ambientes: Windows x64 MSVC e Windows 11 Enterprise host ARM64 / target x64; Rust/Cargo 1.100.1.
- Rustfmt, Clippy `-D warnings`, testes do workspace e build Release passaram nos dois jobs.
- Total por target: Application 123, Desktop/GPUI 29, Startup 2, Domain 41, Infrastructure 90 e skill_catalog_import 1 — **286/286**, zero falhas.
- Correções: scheduler mantém filha elegível depois do sucesso do pai; pai que falha bloqueia filhos. Watchdog do runner impõe deadline durante execução, sinaliza cancelamento, aguarda o worker cooperativo e reporta `RuntimeBudgetExceeded`.
- Quatro testes novos de hierarquia/runner/deadline passaram nos dois targets. Ollama real `qwen2.5:0.5b` e streaming `/api/chat` 1/1 PASS no x64.
- Windows 11: release build, smoke da janela e captura Agents Recovery concluídos. Artifact [17776398316](https://github.com/lmacrifilho-prog/Capri/actions/runs/51604853499/artifacts/17776398316), ZIP SHA-256 `89da7157ff9531f63eb11464eee442a68beb5d21139604772fa8106632950dac`; PNG Agents 1044×788 SHA-256 `c8272af7858c02881bb38e43e7c672db0cde20179377a7ce2ab6d66b049693e8`. Aprovar/Negar e Retomar aparecem separados; nenhum controle foi acionado.
- AC-M0011-01..07 permanecem **7/7 PASS**; AC-M0011-02 reancorado no run #1220. Limites residuais: cancelamento cooperativo e stores SQLite separados. B-008 GATED.
- Governança: M0011 **IN_REVIEW**, não DONE; PR #13 Draft, aberta e sem merge; main permanece `4940282a88f95b113654cf379df26d96cdd484f2`; revisão independente pendente; M0012 não iniciada.

## M0013 — estado operacional (2027-01-01)

- Missão ativa: M0013 — Computer Use — inspeção somente leitura.
- Estado: IN_PROGRESS; 0/6 AC PASS, 6/6 NOT_VERIFIED.
- Dependências: M0003, M0004 e M0009 concluídas por evidência. M0012 não é dependência e não será reaberta.
- Branch isolada: mission/M0013-computer-use-read-only-isolated, criada diretamente sobre mission/M0009-controlled-tool-execution / 5284c50a5e525fe2db7d963769384f17390ed964.
- A branch de trabalho anterior acumulou 110 commits e alterações de outras missões; não deve ser usada como origem de PR M0013.
- O adapter Windows inicial enumera/revalida janelas no worker MTA. UIA e captura continuam Unsupported; não declarar Computer Use funcional.
- CI #1958 na branch antiga permanece sem conclusão observável; a branch isolada exige sua própria validação.
- main segue 4940282a88f95b113654cf379df26d96cdd484f2; nenhuma mudança foi feita nela.


## M0013 — integração limpa e validação atual (2027-01-01)

- Branch isolada: `mission/M0013-computer-use-read-only-isolated`, commit `2ece88ac7ec54c95d3eee70e135ed1bc03bdfe09`, base M0009 `5284c50a5e525fe2db7d963769384f17390ed964`.
- Compare M0009: 1 commit ahead, 0 behind, 22 arquivos M0013. Os nove blobs de código/manifests/lockfile são idênticos ao snapshot validado pela CI #1958.
- CI #1958 terminou SUCCESS no Windows x64; testes workspace, Clippy, fmt, Release build, Ollama real e janela nativa passaram. Windows 11 GUI foi skipped por push.
- CI #1960 / run `53211896579` é a validação própria da branch isolada e continuava `in_progress` na última consulta.
- PR #37 pertence à branch antiga contaminada e permanece Draft; não representa a integração limpa.
- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED. UIA e captura permanecem pendentes.


## M0013 — fotografia após PR #38/#39 (2027-01-01 — fotografia remota atualizada)

- Repositório de trabalho: `lmacrifilho-prog/Capri`; branch padrão `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`. Nenhuma escrita foi feita em `main`.
- Missão ativa: M0013 — Computer Use — inspeção somente leitura. Dependências M0003, M0004 e M0009 permanecem concluídas por evidência; M0012 não é dependência e não foi reaberta.
- Integração limpa: PR #38, Draft, branch `mission/M0013-computer-use-read-only-isolated`, base `mission/M0009-controlled-tool-execution` (`5284c50a5e525fe2db7d963769384f17390ed964`), head `246057218530243df0738c1962e5cb8cd51e60cf`; 23 arquivos alterados. A antiga PR #37 permanece Draft sobre a branch acumulada e não é origem de integração.
- Correção empilhada: PR #39, Draft, branch `fix/M0013-worker-queue-contention`, base na branch da PR #38, head `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`; 2 arquivos alterados. Fila cheia retorna `Busy` sem marcar o worker indisponível; canal desconectado retorna `WorkerUnavailable` e marca indisponibilidade. Dois testes unitários cobrem a classificação.
- CI PR #38: run #1964 / `53212481787`, head `246057218530243df0738c1962e5cb8cd51e60cf`; jobs Windows x64 e Windows 11 em `in_progress` na consulta. CI PR #39: run #1965 / `53213119464`, head `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`; jobs Windows x64 e Windows 11 em `in_progress`. Nenhum resultado final foi observado.
- Revisão do diff #39 confirma alteração restrita aos dois módulos de aplicação/infraestrutura descritos; não adiciona APIs de input nem métodos UIA mutáveis.
- Testes locais Cargo nesta sessão: NÃO EXECUTADOS (workspace local não disponível). Validação remota: EM EXECUÇÃO; não declarar PASS/FAIL enquanto os runs não concluírem e os logs/artefatos não forem inspecionados.
- Limitações funcionais permanecem: `inspect_window` e `capture_window` estão `Unsupported`; UIA real, captura nativa, OCR, integração da composition root GPUI e teste end-to-end de ausência de input/side effects não foram demonstrados.
- M0013 permanece `IN_PROGRESS`, **0/6 AC PASS; 6/6 NOT_VERIFIED**. Working tree local: `NOT_VERIFIED` (nenhum workspace local foi aberto nesta sessão). Não mesclar nem promover PR a Ready; aguardar revisão e aprovação humanas.


### Reconsulta final dos workflows — 2027-01-01

- PR #38 / CI #1964 (`53212481787`), head de código `246057218530243df0738c1962e5cb8cd51e60cf`: job Windows 11 Enterprise GUI concluiu `SUCCESS`, incluindo build/test x64, captura da janela, upload do screenshot e post-checkout. Job Windows x64 MSVC ainda estava `in_progress`; o workflow geral permanece `in_progress`.
- PR #39: CI #1965 e #1966 foram canceladas após sincronizações de branch. O run atual #1967 (`53213502510`), head `3b86cb149b0d8db00c7e86b5ba794659ff6691f3`, permanece `in_progress` nos jobs Windows x64 e Windows 11; ambos passaram checkout e toolchain, x64 executava validação e Windows 11 executava build/test.
- Logs detalhados consultados via endpoint de logs retornaram `BlobNotFound`; esta atualização usa somente os estados publicados dos jobs/steps. Não registrar conclusão de CI para nenhum run enquanto o job x64 e o run completo não terminarem.
- Testes Cargo locais nesta sessão: NÃO EXECUTADOS (workspace local não montado). M0013 continua `IN_PROGRESS`, 0/6 AC PASS, 6/6 `NOT_VERIFIED`.

## M0013 — CI limpa concluída para integração #38 (2027-01-01)

- Run #1960 / 53211896579, commit 2ece88ac7ec54c95d3eee70e135ed1bc03bdfe09: SUCCESS no Windows x64; GUI skipped por evento push.
- Run #1964 / 53212481787, PR #38, commit 246057218530243df0738c1962e5cb8cd51e60cf: 2/2 SUCCESS, Windows x64 e Windows 11 Enterprise GUI.
- Logs x64 confirmam Rust/Cargo 1.100.1, fmt, Clippy -D warnings, 305 testes workspace (Domain 134, Desktop/GPUI 29, Startup 2, Application 47, Infrastructure 92, importador 1), Release build, smoke Ollama real 1/1 e janela nativa.
- O job Windows 11 executou build/smoke/capturas e upload do artefato 18429994806; screenshot Agents Recovery inspecionado. Evidência: 07_STATE/EVIDENCE/M0013/CI-RUN-1960-1964-SUCCESS-2027-01-01.md.
- Compare 2ece88a...2460572: um commit e oito arquivos, apenas Markdown. Nenhum código, manifesto ou lockfile mudou.
- PR #39 / run #1967 permanece em andamento no job x64; o job Windows 11 foi cancelado nessa tentativa. Não declarar a correção da fila validada até nova execução completa.
- M0013 continua IN_PROGRESS, 0/6 AC PASS e 6/6 NOT_VERIFIED. CI geral/smoke GPUI não substituem evidência UIA/captura nem prova de ausência de input/side effects.

## M0013 — nova tentativa CI da correção Busy (2027-01-01)

- PR #39 / run #1965, tentativa 3, commit de código 09925182d8a9c901e5a7d517618c2f7bbfbbeba3: workflow IN_PROGRESS na última consulta.
- Job Windows x64 164791500836: setup, checkout e toolchain SUCCESS; validação workspace em execução.
- Job Windows 11 GUI 164791500395: setup, checkout, toolchain e configuração do linker SUCCESS; build/test em execução; captura pendente.
- Compare do commit de código até o HEAD da PR #39 (858113c5adae7a53dbfdca0fe46e4270b92bd8e8): 16 commits e 9 arquivos, todos Markdown. Nenhum dos dois arquivos de código mudou. Logo, a tentativa #1965 valida o mesmo código da PR #39, se concluir.
- Runs #1967 tentativa 2 e #1968 tentativa 2 foram canceladas; #1965 tentativa 3 substitui essas tentativas para validar o código.
- M0013 permanece IN_PROGRESS, 0/6 AC PASS e 6/6 NOT_VERIFIED. Não iniciar a dependência UIA até esta gate concluir.


### Reconsulta operacional — 2027-01-01 (após nova consulta aos jobs e logs)

- Repositório confirmado via GitHub: `lmacrifilho-prog/Capri`; default branch `main`. O commit resolvido de `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- PR #38: aberta/Draft; CI #1964 confirmada em 2/2 SUCCESS (x64 e Windows 11 GUI).
- PR #39: aberta/Draft; head documental `858113c5adae7a53dbfdca0fe46e4270b92bd8e8`; o código validado pela tentativa corrente é `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`.
- CI #1965 tentativa 3 / run `53213119464`: jobs x64 `164791500836` e Windows 11 `164791500395` continuam `in_progress`. Steps ativos: validação workspace x64 e build/test Windows 11; captura/upload GUI ainda pendentes.
- Logs dos dois jobs retornaram `BlobNotFound`; artefatos ainda não listados. Nenhum PASS/FAIL pode ser inferido desta indisponibilidade.
- Revisão estática do diff #39: alteração de fila limitada; `Full → Busy` sem marcar worker indisponível e `Disconnected → WorkerUnavailable` com marcação. Os dois testes unitários estão presentes; não foram adicionadas operações de input.
- `inspect_window` e `capture_window` seguem explicitamente `Unsupported`. Dependência UIA não adicionada; nenhum novo teste de integração executado localmente.
- Testes Cargo locais: NÃO EXECUTADOS; workspace não montado. M0013 continua `IN_PROGRESS`, 0/6 PASS e 6/6 NOT_VERIFIED. Não alterar `main`, não mesclar e não mover PRs de Draft.

### Atualização remota — CI #1965 / resultado parcial do job Windows 11 (2027-01-01)

- PR #39 permanece aberta/Draft; head documental `858113c5adae7a53dbfdca0fe46e4270b92bd8e8`; SHA de código testado `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`.
- CI #1965 / run `53213119464`: job Windows 11 GUI `164791500395` **SUCCESS**; job x64 `164791500836` permanece `in_progress`. Workflow global permanece `in_progress`.
- Artefato GUI `18432106762`, ZIP SHA-256 `e4e378a07299d377a820b6c23d0bcc07ed9583ed6b2f3432713b25b3846aefb1`; 21 arquivos. Capturas e métricas inspecionadas; o conteúdo é somente GUI smoke da aplicação, não evidência dos ACs M0013.
- X64: checkout e toolchain passaram; validação de toolchain/workspace/lifecycle segue ativa. Download de logs retornou `BlobNotFound`; sem resultado final ou artefato x64 disponível.
- A correção Busy/WorkerUnavailable permanece NOT_VERIFIED até o job x64 e o workflow total concluírem. Testes Cargo locais não executados. M0013 permanece IN_PROGRESS, 0/6 PASS e 6/6 NOT_VERIFIED.


### Resultado final da CI #1965 — correção da fila validada (2027-01-01)

- Run #1965 / `53213119464`, SHA de código `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`: **completed / success, 2/2**.
- Windows x64 job `164791500836`: SUCCESS; Rustfmt, Clippy `-D warnings`, arquitetura/forbid unsafe, 307 testes workspace (Domain 134, GPUI 29, Startup 2, Application 47, Infrastructure 94, catálogo/importador 1), Release build, Ollama real 1/1 e janela nativa.
- Windows 11 GUI job `164791500395`: SUCCESS; build/test, captura e upload do artefato `18432106762`.
- Compare SHA de código → HEAD documental PR #39: 16 commits/9 arquivos somente Markdown; nenhum código mudou.
- PR #39 permanece aberta/Draft; não mesclar. A correção da fila agora está CI-VALIDATED.
- M0013 permanece IN_PROGRESS, 0/6 AC PASS, 6/6 NOT_VERIFIED. UIA, captura M0013 e prova end-to-end de ausência de input permanecem pendentes.
- Testes locais Cargo não executados; workspace não disponível nesta sessão.


## Snapshot operacional — UIA read-only em implementação (2027-01-01)

- Repositório exclusivo lmacrifilho-prog/Capri; main permanece 4940282a88f95b113654cf379df26d96cdd484f2.
- CI #1965 / PR #39 terminou 2/2 SUCCESS no SHA 09925182d8a9c901e5a7d517618c2f7bbfbbeba3: 307 testes workspace x64, Clippy/Fmt/Release, Ollama real 1/1; Windows 11 GUI também SUCCESS. PR #39 continua Draft e não foi mesclada.
- Nova branch mission/M0013-uia-read-only-inspection criada a partir do HEAD documental PR #39 858113c5adae7a53dbfdca0fe46e4270b92bd8e8.
- Alterações na branch nova: Infrastructure/Cargo.toml adiciona uiautomation=0.25.1 com defaults desligados; Application acrescenta LimitExceeded; Windows adapter inicializa UIA no worker COM MTA e implementa traversal read-only limitado, password redaction, strings sanitizadas, bounds e revalidação de alvo.
- HEAD da branch durante bootstrap: 10162d4d683fef232e5c1d190d251ec00316c0ea; contém alteração temporária no windows-ci.yml para runner x64 gerar Cargo.lock com Cargo. Remover a etapa temporária assim que o lockfile gerado for commitado.
- Cargo.lock ainda é o arquivo pré-dependência, não deve ser usado com --locked até gerar/commitar a revisão atualizada.
- CI push #1984 / run 53217528273: pending, sem jobs atribuídos na última consulta. Sem compile/test de UIA ainda.
- Sem merge, sem alteração em main, sem PR nova e sem promoção dos ACs. M0013 0/6 PASS e 6/6 NOT_VERIFIED. Cargo local não executado.
## M0013 — reconsulta da implementação UIA ao vivo (2027-01-01, America/Sao_Paulo)

- PR #42 permanece aberta/Draft no repositório oficial, branch mission/M0013-uia-read-only-inspection, HEAD f389f06245e6e48497d992d102fa7e9d051476d1; base mission/M0013-computer-use-read-only-isolated. Não houve alteração em main.
- Implementação inclui worker COM MTA, enumeração limitada, revalidação HWND/PID/TID/process-start, UIA control-view TreeWalker, limites de profundidade/elementos, IDs efêmeros e leitura de is_password antes de AutomationId/Name. Em password controls, AutomationId e nome são omitidos; erro na consulta password encerra a inspeção.
- O guard arquitetural agora verifica 32 métodos de input/foco/patterns/eventos/mutação compilados fora, além de módulos/feature proibidos. O código first-party Capri mantém #![forbid(unsafe_code)]; o vendor upstream COM contém internals unsafe e permanece isolado/requer revisão separada.
- Foi adicionado o teste ignorado live_uia_inspection_reads_target_pid_without_side_effects, ligado ao script test-window-lifecycle.ps1 com UiaReadOnlySmoke. Ele inicia a janela real, passa o PID ao processo Cargo test e executa apenas enumerate_windows e inspect_window; valida PID, árvore não vazia, raiz única e ausência de metadados em elementos classificados como password.
- Limitação de evidência: a janela principal pode não conter nenhum elemento password; a asserção pode ser vacuamente verdadeira. Ainda falta fixture com um controle password real para demonstrar o caso positivo.
- CI #2022 / push run 53224471036 e CI #2023 / PR run 53224479587 estão em execução no HEAD f389f06. Na última consulta: x64 em validação integrada nos dois runs; Windows 11 ARM64 em build/test no run da PR. Nenhum dos dois runs tinha conclusão final.
- Artefato Cargo #2023 id 18435104005: Cargo.lock gerado pelo runner, 165.098 bytes, SHA-256 2b0239f188a874ef5b76ddadf89bb19255db42bc3a2a9e3569ed8089213a8c35; inclui uiautomation 0.25.2 como path dependency local, uiautomation_derive 0.7.10 e windows/windows-core 0.62.2. O lock ainda não foi commitado; a cópia do branch permanece antiga. Não editar manualmente.
- CI #2015 x64 SUCCESS e CI #2016 Windows 11 GUI SUCCESS validam apenas o snapshot anterior sem o fixture UIA ao vivo. O x64 do #2016 foi cancelado pelo avanço da branch. Não transferir esses PASS para a fixture nova.
- Revisão identificou duas pendências adicionais para o próximo patch, depois dos jobs atuais: (1) enumeração ao detectar uma janela além de max_windows retorna os primeiros N sem sinal de truncamento; retornar LimitExceeded para estado explícito; (2) adicionar fixture password positiva. capture_window continua Unsupported; OCR não iniciado.
- M0013 permanece IN_PROGRESS, 0/6 AC PASS; 6/6 NOT_VERIFIED. Testes Cargo locais: NÃO EXECUTADOS. Não mesclar, não alterar main, não promover Draft para Ready e não reabrir missões concluídas.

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

## Estado operacional reconciliado — M0013 — 2027-01-02

- Repositório oficial: `lmacrifilho-prog/Capri`; branch funcional HEAD `7cd1782e22dd5d16f2b76fd8c8da742aeeed693f`; PR #42 aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; nenhuma mudança de main/merge ocorreu.
- Alterações funcionais de privacidade: `5be095c` rejeita AutomationId e accessible name em snapshots password; `937aa42` evita invocar getters dos labels em password, com testes unitários de zero chamadas.
- Última CI PR 2/2 verde é #2033 no SHA `bda2a7f`, não o HEAD atual. #2037 foi cancelada; #2040 também foi cancelada antes de compilar/testar o workspace. #2036 push permanecia `in_progress`, x64 apenas.
- Lock versionado segue atrasado (163682 bytes, blob `83832c1`, sem `uiautomation`). Artifact #2036 gerou lock 165098 bytes, SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`, com UIA 0.25.2.
- M0013 segue `IN_PROGRESS`, 0/6 PASS, 6/6 NOT_VERIFIED; captura adapter `Unsupported`, OCR/GPUI pendentes.
- Cargo local NÃO EXECUTADO; o ambiente não tem workspace/toolchain. Working tree local NOT_VERIFIED.
- Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-2032-2040-AND-PASSWORD-PRIVACY-2027-01-02.md`.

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



## M0013-R12 — Read-only observation is not wired into desktop/model flow

- State: OPEN; mission-completeness blocker.
- The M0013 task list explicitly requires exposing observations to the model as untrusted data.
- The Domain contracts, Application `ReadOnlyDesktopService`, and Infrastructure Windows adapter are exported from their crates, but the desktop entry points `apps/capri-desktop/src/lib.rs` and `apps/capri-desktop/src/main.rs` contain no references to `computer_use`, `ReadOnlyDesktopService` or `WindowsReadOnlyDesktopAdapter` at functional HEAD `d447cdb3913dedd0d87ebe8a7ccb718f1add24d0`.
- Live smoke tests instantiate the adapter directly; they prove UIA/WGC behavior but not end-to-end delivery to an agent/model, untrusted-data envelope, GPUI path, serialization redaction or no-persistence behavior.
- Required closure: compose the adapter/service in the correct desktop boundary off the GPUI thread; expose observations as explicitly untrusted tool/model data; enforce redaction/size limits at serialization; prove no default disk/log/telemetry persistence; add end-to-end integration test adapter → service → untrusted observation consumer. Do not move this requirement into M0014.

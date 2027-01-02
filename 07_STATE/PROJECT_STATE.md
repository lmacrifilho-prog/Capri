# Estado persistente do projeto Capri

**Atualizado:** 2027-01-01 (America/Sao_Paulo)  
**Repositório:** https://github.com/lmacrifilho-prog/Capri  
**Main:** `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada). **Branch ativa:** `mission/M0013-uia-read-only-inspection` (M0013; PR #42 Draft empilhada na integração limpa M0013/M0009).  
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


## Estado vigente — M0013 / PR #42 (2027-01-01)

- Repositório exclusivo: `lmacrifilho-prog/Capri`; `main` = `4940282a88f95b113654cf379df26d96cdd484f2`, sem alteração. Working tree local: NOT_VERIFIED.
- Missão ativa: M0013 — Computer Use — inspeção somente leitura; `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED.
- Branch: `mission/M0013-uia-read-only-inspection`. Código HEAD observado na CI #1989: `a2ad3e611dc80e57732e24240ef2fd39512d88f2`; commit subsequente `bf7244db80292ae43623307396090ec5a6556db0` contém apenas evidência documental. PR #42 permanece aberta e Draft, base `mission/M0013-computer-use-read-only-isolated`.
- Errata: a feature upstream `input` não foi habilitada. A integração atual usa `vendor/uiautomation 0.25.2`, subconjunto read-only com módulo `inputs` ausente e operações mutáveis compiladas fora.
- CI #1986 falhou 2/2 no SHA `695ffeb`, antes dos testes, com import `crate::inputs` ausente em `uiautomation 0.25.1`. CI #1988 (push) e #1989 (PR) estão em execução no SHA `a2ad3e6`; nenhum PASS final ainda.
- Testes Cargo locais NÃO EXECUTADOS; workspace local não montado. Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-1986-AND-1989-STATUS-2027-01-01.md`.
- Próximo gate: concluir CI #2010 no HEAD `aa14cb3`; confirmar rustfmt após `#[rustfmt::skip]` no vendor; prosseguir Clippy/testes workspace/build Release e validar GUI/screenshot em Windows 11; confirmar o guard de API read-only.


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

## Estado operacional — evidência GUI CI #2016 (2027-01-01)

- HEAD de código: `ef22da26320a66c538889427577f93fc976c091a`; branch de trabalho `mission/M0013-uia-read-only-inspection`.
- CI #2016 job Windows 11 GUI SUCCESS: fmt, Clippy `-D warnings`, workspace tests e build Release passaram. Foram reportados 311 testes e 0 falhas.
- Smoke do Windows 11 capturou shell, revisão Skills e recuperação Agents; resize/DPI e fechamento limpo passaram. Artefato: `capri-windows11-desktop-53221723984`, ID 18434457735.
- Job x64 separado continuava em execução na consulta. #2015 push também ainda não concluído. Não declarar o run completo verde.
- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED: o smoke GUI não chama o serviço UIA Computer Use; a captura do adapter continua `Unsupported`.
- Foreground activation foi negada no runner; o script capturou o HWND validado com PrintWindow. Registrar a limitação sem convertê-la em PASS de ativação.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; nenhuma mesclagem realizada.

## Estado operacional — M0013 atualizado em 2027-01-02

- Repositório oficial: `lmacrifilho-prog/Capri`; branch ativa `mission/M0013-uia-read-only-inspection`; código HEAD `937aa427aaa58be6f7bf734490a22241911d36e8`.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- PR #42 aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`; não mesclada.
- CI #2033 / run `53227960587` passou 2/2 no código anterior `bda2a7f`, com validação Windows x64, Windows 11 GUI e smoke UIA read-only. Não cobre os commits de privacidade seguintes.
- Commits no HEAD atual: `5be095c` valida que domínio rejeita AutomationId/Name em snapshots password; `937aa42` prova que os getters desses campos não são invocados para password.
- CI #2036 push no HEAD `937aa42` permanecia em andamento no job x64. #2037 tentativa 1 foi cancelada durante a compilação, sem erro de código indicado; tentativa 2 reiniciou somente o job GUI ID `165062815702`, enquanto o job x64 `165062817358` ainda estava cancelado. Não declarar PASS do novo HEAD até finalizar os jobs apropriados.
- Cargo.lock versionado é anterior à dependência UIA vendorizada. Lock gerado pelo Cargo no artefato #2033 contém `uiautomation 0.25.2`, 165098 bytes, SHA-256 `2b0239f188a874ef5b76ddadf89bb19255db42bc3a2a9e3569ed8089213a8c35`. Risco M0013-R7 aberto.
- M0013 permanece `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED. Captura nativa do adapter continua `Unsupported`; OCR e integração GPUI não entregues.
- Testes Cargo locais NÃO EXECUTADOS; workspace/Cargo indisponíveis neste ambiente. Working tree local NOT_VERIFIED.
- Sem alterações a `main`, merge, publicação, permissão, PR Draft ou missão concluída.
- Evidência detalhada: `07_STATE/EVIDENCE/M0013/CI-RUN-2032-2037-AND-PASSWORD-PRIVACY-2027-01-02.md`.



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


## Estado operacional atualizado — M0013 / WGC / CI #2050–#2053 (2027-01-02)

- Repositório oficial: `lmacrifilho-prog/Capri`; branch de trabalho `mission/M0013-uia-read-only-inspection`.
- Código remoto observado: `2dc7b60b756d3dc6bf51b1850cb6928add66564f`. PR #42 permanece aberta/Draft, base `mission/M0013-computer-use-read-only-isolated` / `246057218530243df0738c1962e5cb8cd51e60cf`.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- Dependências M0003, M0004 e M0009 continuam DONE por evidência; M0012 não é dependência e não foi reaberta.
- Correção concorrente em `7691cce` introduziu Windows Graphics Capture 2.1.0: captura de um quadro BGRA8, sem cursor, com limites de dimensão/orçamento e buffer transitório. O código está presente, mas o smoke ainda não passou no novo caminho.
- Commit `2dc7b60` corrigiu formatação e import unused identificados na CI #2051; não alterou a lógica da cópia do buffer.
- CI #2050 (push) e #2051 (PR), SHA `7691cce`, terminaram FAILURE no gate Rustfmt; `cargo check` chegou ao fim no runner GUI, sem conclusão do live capture smoke. Não há falha de compilação WGC registrada nesses logs.
- CI #2052 (push) e #2053 (PR), SHA `2dc7b60`, estavam `in_progress` na última consulta. #2053 tem jobs Windows x64 e Windows 11 ARM64; nenhuma conclusão pode ser presumida.
- Finding estático aberto: a chamada `FrameBuffer::as_nopadding_buffer(&mut Vec)` pode retornar o slice bruto sem preencher o vetor no caminho sem padding. Corrigir com cópia explícita de linhas via API safe e testes tight/padded/truncado após terminar a CI ativa.
- Novo risco de dependência: `windows-capture 2.1.0` adiciona bindings Windows `0.101.x`; a linha de dependências já contém UIA `0.62.x` e GPUI/zed-scap `0.61.x`. Auditoria transitiva/licenças/SBOM ainda incompleta.
- Cargo.lock gerado no #2051 foi preservado como artefato (169346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`); o lockfile versionado continua necessitando reconciliação. Não editar manualmente.
- M0013 segue `IN_PROGRESS`, **0/6 AC PASS; 6/6 NOT_VERIFIED**. OCR local e composição GPUI do observer também não estão comprovados.
- Testes Cargo locais: NÃO EXECUTADOS; workspace local não montado. Working tree local NOT_VERIFIED.
- Evidência desta atualização: `07_STATE/EVIDENCE/M0013/CI-RUN-2050-2053-WGC-IMPLEMENTATION-REVIEW-2027-01-02.md`.
- Nenhuma alteração em `main`, merge, publicação, mudança de acesso ou promoção da PR Draft.


## M0013 — revisão dos riscos após CI #2060 (2027-01-02)

| ID | Estado revisado | Evidência e risco residual |
|---|---|---|
| M0013-R1 | OPEN — FUNCTIONAL VALIDATION PARTIAL | UIA e WGC ao vivo passaram no Windows 11 ARM64/x64 em #2060; o job Windows x64 e a execução push #2059 ainda estavam em andamento. A interface GPUI continua placeholder e a exposição como dados não confiáveis ao modelo ainda não está integrada. |
| M0013-R2 | OPEN — NO-INPUT / SIDE-EFFECT PROOF PARTIAL | Os testes vivos de UIA/WGC registram que o adapter não invocou input APIs; o mesmo harness executa depois Tab/Enter para validar navegação do shell. Criar prova por AC que isole o adapter e descreva explicitamente o escopo do teste. |
| M0013-R5 | MITIGATED IN CODE — FIXTURE PASSWORD REAL PENDING | Testes workspace e inspeção viva passaram; getters de AutomationId/Name são ignorados quando is_password=true e o domínio rejeita snapshots password que exponham labels. Fixture real password ainda não comprovada. |
| M0013-R6 | MITIGATED BY SOURCE GUARD / REVALIDATE X64 | Vendor UIA segue sem módulos públicos de input; 32 métodos de mutação/foco/eventos ficam sob cfg(any()). O guard completo é executado pelo validador Windows x64; aguardar o job x64 #2060/#2059 para resultado deste SHA. O vendor contém unsafe COM interno; crates Capri first-party mantêm forbid(unsafe_code). |
| M0013-R7 | OPEN — VERSIONED LOCKFILE PENDING | Artefatos Cargo dos runs #2057/#2058/#2059/#2060 produziram o mesmo lock (169346 bytes; SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`). A resolução é reproduzível, mas o lockfile versionado permanece antigo. |
| M0013-R9 | OPEN — SUPPLY-CHAIN REVIEW INCOMPLETE | `windows-capture 2.1.0` está pinned e a metadata pública declara MIT; release publicada em 2026-12-30 acrescenta bindings Windows 0.101.x e transitivas. Licenças de todas as transitivas, advisories, manutenção e SBOM ainda não foram auditadas completamente. |
| M0013-R10 | CLOSED — NO-PADDING COPY FIX VALIDATED | Cópia explícita por linha com checked arithmetic e validação de row_pitch/buffer; testes tight, padded e truncated passaram em #2060 e o WGC vivo devolveu frame válido no Windows 11. |

**Estado da missão continua:** `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED até os relatórios individuais por critério.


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


## Estado autoritativo M0013 — revisão individual (2027-01-02)

- M0013 permanece IN_PROGRESS: **4/6 AC PASS, 0 FAIL, 2 NOT_VERIFIED**.
- PASS: AC-02 identidade dos alvos; AC-03 falhas explícitas/fail-closed; AC-05 superfície read-only sem APIs de mutação; AC-06 testes/guard.
- NOT_VERIFIED: AC-01 sem medição independente before/after do estado externo; AC-04 sem prova de retenção/egress e integração GPUI/model.
- Fichas: `07_STATE/EVIDENCE/M0013/AC-M0013-01.md` a `07_STATE/EVIDENCE/M0013/AC-M0013-06.md`.
- Código validado: d9eb02b; CI #2067 2/2 SUCCESS. PR #42 Draft; main `4940282a88f95b113654cf379df26d96cdd484f2` inalterada.
- R5/R7/R9/R11 permanecem pendentes. Testes Cargo locais não executados nesta sessão.
- Sem reabrir missões concluídas, merge, publicação ou alteração de acesso.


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


## Atualização operacional M0013 — CI #2120/#2121 — 2027-01-02

- Código validado: `23eeb3d99b6cb2f47d4d1cb0bb0f19d53df6ede8`; documentação de continuidade sincronizada posteriormente na branch.
- CI push #2120 SUCCESS; CI PR #2121 **2/2 SUCCESS** (Windows x64 + Windows 11 ARM64). Rustfmt, Clippy, Release e suites por crate passaram. GPUI Desktop 32/32, incluindo cancelamento por clear, saída da rota e destruição da root view.
- Windows 11: UIA live 19 elementos; WGC live frame BGRA8 1026×752 / 3.086.208 bytes. Processo observer separado de screenshot/navegação, sem APIs de input. Foreground activation não foi concedida; PrintWindow capturou o HWND verificado.
- Artefato Windows 11: ID `18475530641`, SHA-256 `7ddecbeeacd75a0da39f545387256dc1e0cc7279c4ad849c8d99b3da036d1c56`. Relatório: `07_STATE/EVIDENCE/M0013/CI-RUN-2120-2121-2027-01-02.md`.
- M0013 continua **IN_PROGRESS, 4/6 AC PASS, 0 FAIL, 2 NOT_VERIFIED**. AC-01 aguarda fingerprint independente/event log externo; AC-04 aguarda prova instrumentada de ausência de cópias, persistência e egress. O teste GPUI de teardown passou, mas não fecha toda a política de retenção.
- R5, R7, R9 e R11 continuam OPEN. CR-0001 segue PROPOSED; não alterar WGC backend/dependência sem aprovação humana.
- Main permanece `4940282a88f95b113654cf379df26d96cdd484f2`; PR #42 continua Draft e sem merge. Testes locais desta sessão NÃO EXECUTADOS.


## Estado operacional M0013 — CI #2136–#2139 e fixture password (2027-01-02)

- Branch de trabalho mission/M0013-uia-read-only-inspection, HEAD 895fc1a14d29e31bee701795b117f96b78de29bf; main permanece 4940282a88f95b113654cf379df26d96cdd484f2.
- PR #42 aberta/Draft; #43, #44 e #45 também abertas/Draft. Nenhuma foi mesclada.
- Windows 11 do #2139 passou com smoke UIA/WGC e fixture password independente; x64 ainda estava em andamento na última leitura.
- #2137 PR #44 passou em Windows x64 e Windows 11; #2136 PR #43 passou Windows 11, x64 pendente.
- Placar M0013: 4/6 PASS, 0 FAIL, 2 NOT_VERIFIED (AC-01 e AC-04). R5 mitigado somente quanto à fixture real password; R7/R9/R11 OPEN. CR-0001 continua PROPOSED, sem aprovação.
- Ver evidência: 07_STATE/EVIDENCE/M0013/CI-RUN-2136-2139-AND-OBSERVER-FINGERPRINT-2027-01-02.md.

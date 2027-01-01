# M0013 — Computer Use — inspeção somente leitura

## Relatório de execução — CI PR #37 / run #1963 (2027-01-01, America/Sao_Paulo)

- Snapshot de código validado: `7e34af00f2eb1a23b43ac8693b6d7c981d106ae6`; PR #37 permaneceu Draft/open/unmerged.
- CI #1963 / run `53212173715`: `completed / success`, 2/2 jobs. Windows x64 job `164783399092` SUCCESS e Windows 11 ARM64 job `164783399302` SUCCESS.
- Windows x64: Rustfmt, Clippy workspace `-D warnings`, fronteiras arquiteturais, 305 testes do workspace, teste real Ollama adicional (1 passed / 91 filtered), build Release e smoke de janela nativa com ExitCode 0.
- Windows 11 ARM64: Rustfmt, Clippy, 305 testes do workspace, build Release, captura das telas principal/Skills/Agents, resize/DPI, e encerramento de três processos com ExitCode 0.
- Artifact `18430589251`: 21 entradas (18 PNG, 3 métricas), 640.228 bytes; SHA-256 `3fefb8825a181ec3dbf75e6cc7caccbd1fd247260bf598e56c7977d3a5ccb1c9`. As três capturas principais foram inspecionadas visualmente.
- Evidência detalhada: `07_STATE/EVIDENCE/M0013/CI-RUN-1963-PR37-2027-01-01.md`; handoff: `07_STATE/HANDOFFS/HANDOFF_M0013_CI1963_2027-01-01.md`.
- Limite importante: o smoke GUI usa o script de teste da aplicação e envia Tab/Enter/foco/redimensionamento para a interface do Desktop. Esse harness é separado do adapter OBSERVE e não comprova que o Computer Use é read-only.
- Implementação M0013 permanece parcial: enumeração/revalidação de janelas no worker MTA; `inspect_window` e `capture_window` ainda retornam `Unsupported`; sem UIA real, WGC, OCR ou integração do adapter à composition root GPUI.
- **Critérios: 0/6 PASS; 6/6 NOT_VERIFIED.** A CI #1963 não promove ACs.
- `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`; nenhum merge/release/alteração de main.
- Próximo gate técnico: validar UIA read-only isolada no worker MTA e testar o walker com erros explícitos; avaliar captura WGC separadamente. Nenhuma dependência nova foi adicionada nesta atualização.


**Fase:** P04  
**Ordem:** 12  
**Estado:** `IN_PROGRESS` (iniciado em 2026-12-30).
**Branch ativa:** `mission/M0013-computer-use-read-only-independent-base`.
**Base de código:** `mission/M0009-controlled-tool-execution` (`5284c50a5e525fe2db7d963769384f17390ed964`).
**Dependências:** M0003, M0004 e M0009; M0012 não é dependência.  
**Estado atual após DEC-022:** `IN_PROGRESS` — M0003, M0004 e M0009 estão `DONE` por evidência; esta missão não depende de M0012.  
**Peso inicial:** 1 unidade no roadmap documental.

## 1. Objetivo

Construir captura e inspeção do desktop em modo estritamente read-only.

## 2. Resultado esperado

Adapters de screen/window/accessibility com capability read-only e relatório sanitizado.

## 3. Por que esta missão existe

Esta missão transforma uma parte do roadmap em resultado verificável. Ela não autoriza executar trabalho de missões futuras. O foco é produzir a menor entrega completa que satisfaça os requisitos associados, mantenha a arquitetura e reduza os riscos descritos.

## 4. Entradas obrigatórias

- `AI_RULES.md` e `AGENTS.md`.
- `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`.
- `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `ACCEPTANCE_TRACEABILITY.md`.
- `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md` e documentos do domínio correspondente.
- `04_ROADMAP/ROADMAP.md` e `PHASE_GATES.md`.
- `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`.
- Entregáveis/evidências de todas as dependências: M0003, M0004, M0009.

## 5. Tarefas detalhadas

1. Definir contratos screen capture, window listing e árvore UI.
2. Implementar adapter Windows UI Automation de leitura.
3. Resolver janela/processo e lidar com elemento stale/ambíguo.
4. Minimizar captura e retenção; mascarar dados sensíveis quando possível.
5. Expor observações ao modelo como dados não confiáveis.
6. Adicionar capability read-only sem ações de mutação.
7. Criar testes que comprovem ausência de clique/tecla/side effect.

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

- [ ] **AC-M0013-01:** Modo read-only não envia input nem altera estado externo.
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-01.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0013-02:** Alvos e janelas são identificados por evidência atual.
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-02.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0013-03:** Falha de UIA/captura resulta em estado explícito.
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-03.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0013-04:** Dados coletados são minimizados e não persistidos além da política.
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-04.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0013-05:** Capability read-only não contém APIs de mutação.
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-05.md` ou referência equivalente.
  - Estado inicial: `NOT_VERIFIED`.
- [ ] **AC-M0013-06:** Testes provam que ações mutáveis são inacessíveis neste modo.
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-06.md` ou referência equivalente.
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
| M0013-R1 | Premissa ou dependência técnica divergente do estado real | Pode invalidar implementação | Confirmar em fonte oficial e ambiente real antes da decisão | OPEN |
| M0013-R2 | Evidência incompleta | Falsa conclusão | Manter AC como `NOT_VERIFIED` até validação | OPEN |

## 11. Relatório de execução

## Relatório de execução — atualização 2026-12-30

- Ambiente: alterações via GitHub API; validação automática em Windows Server 2022 x64 / Rust 1.100.1.
- Repo/branch: `lmacrifilho-prog/Capri`, `mission/M0013-computer-use-read-only-independent-base`.
- Base: `mission/M0009-controlled-tool-execution` (`5284c50a5e525fe2db7d963769384f17390ed964`).
- Código atual testado: `f91727b715da24c3bfc7dcb7df19c906e95e621e`; HEAD atual inclui apenas documento de revisão de dependências `8ed39a23a244e2cb4a0f2ed689949b2eae46f4fc` além desse código.
- Implementado: contratos Domain e serviço Application estritamente read-only, hard limits, IDs opacos, proteção de password fields, árvore UIA validada e captura BGRA transitória. Testes unitários com fake adapter adicionados.
- Revisão de dependências: `07_STATE/EVIDENCE/M0013/ADAPTER-DEPENDENCY-REVIEW-2026-12-30.md`. Sem dependência nova; Cargo.lock sem alteração.
- CI #1797 / run `52886522157`: FAIL em `cargo fmt --all -- --check`, diferenças nos dois módulos.
- CI #1804 / run `52887096765`: FAIL em `cargo fmt`, diferenças residuais em `capri-application/src/computer_use.rs`.
- CI #1808 / run `52887305254`: FAIL em `cargo fmt`, duas diferenças residuais na aplicação.
- CI #1809 / run `52887567191`: Windows x64 `in_progress` na última consulta; job Windows 11 GUI `skipped` por ser evento push. Validar logs e resultado final antes de qualquer PR.
- Nenhuma CI ainda passou pelo conjunto completo de verificações do workspace; os erros anteriores ocorreram na etapa `fmt` antes de clippy/test/build completos.
- Critérios aprovados: 0/6.
- Critérios reprovados: 0.
- Critérios não verificados: 6/6.
- Riscos residuais: falta adapter Windows real (UIA worker COM MTA e captura), OCR local ainda não selecionado, lifecycle de alvos/buffers e prova real de ausência de input/side effects.
- DEC-022/CR-0001: M0012 MCP-only, não reabrir; Browser continua Must em M0017A; R5/R2/R8 continuam sob M0017 sem aceite.
- Estado: `IN_PROGRESS`; não concluir até DoD completo.

## Relatório de execução — atualização 2027-01-01

- Repo: `lmacrifilho-prog/Capri`; branch `mission/M0013-computer-use-read-only-independent-base`.
- Código inspecionado: `088af664af0162c779b98f5b041696924f798e24`; base `mission/M0009-controlled-tool-execution` (`5284c50a5e525fe2db7d963769384f17390ed964`).
- Implementação adicional observada: adapter `capri-infrastructure::windows_computer_use`, com worker COM MTA dedicado, fila bounded, enumeração de janelas visíveis, IDs opacos, bounds, identidade PID/TID/process start e revalidação de HWND/alvo. Sem exposição de HWND/COM ao Application.
- Cancelamento/deadline: worker responde com polling limitado a 50 ms; timeout/desconexão tornam a instância fail-closed indisponível, sem retry automático.
- Segurança: módulo e crate preservam `forbid(unsafe_code)`; dependência Windows `winsafe 0.0.29` pinada e registrada no Cargo.lock. Metadata upstream indica MIT. Evidência estática: `07_STATE/EVIDENCE/M0013/WINDOWS-OBSERVER-ADAPTER-REVIEW-2027-01-01.md`.
- Limitações: `inspect_window` e `capture_window` retornam `Unsupported`; UIA/árvore real, Windows Graphics Capture, OCR, composition GPUI e testes de ausência de input ainda não estão demonstrados.
- CI #1956 / run `53209345943` no commit de código `088af...`: Windows x64 em andamento na última consulta; job Windows 11 GUI skipped por evento push. Não há PASS. Run #1809 no commit anterior foi cancelado.
- Testes executados por esta sessão: nenhum comando Cargo local. Foi realizada inspeção remota de código/manifesto/lockfile e do estado do workflow GitHub Actions. CI atual ainda não concluiu.
- Critérios aprovados: 0/6. Reprovados: 0. Não verificados: 6/6.
- Estado: `IN_PROGRESS`. Próximo gate: conclusão x64; se SUCCESS, abrir Draft PR para `mission/M0009-controlled-tool-execution` e executar Windows 11 GUI. Não mesclar.

## 12. Encerramento

Aplicar DoD. Só alterar estado para `DONE` após todos os AC obrigatórios estarem `PASS` ou `N/A_APPROVED`, entregáveis revisados e riscos críticos resolvidos/aceitos. Se houver critério em aberto, estado permanece `IN_PROGRESS`, `IN_REVIEW` ou `BLOCKED`. Atualizar `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, `BACKLOG.md` e `DECISION_LOG.md` quando aplicável.

## 13. Prompt de execução

> ## Prompt autocontido para executar M0013

Você é o agente de desenvolvimento da Capri. Antes de atuar, leia `README.md`, `AGENTS.md`, `AI_RULES.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `01_GOVERNANCE/DEFINITION_OF_DONE.md`, `01_GOVERNANCE/SECURITY_RULES.md`, `01_GOVERNANCE/HUMAN_APPROVALS.md`, `01_GOVERNANCE/DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `02_PRODUCT/V1_SCOPE.md`, `02_PRODUCT/REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `07_STATE/MISSION_BOARD.md` e esta missão integralmente.

Confirme repo/branch/commit/working tree e que dependências (M0003, M0004, M0009) estão `DONE` com evidências. Execute exclusivamente **M0013 — Computer Use — inspeção somente leitura**. Objetivo: Construir captura e inspeção do desktop em modo estritamente read-only. Resultado esperado: Adapters de screen/window/accessibility com capability read-only e relatório sanitizado. Siga tarefas, limites e ACs. Não invente estado, APIs, comandos ou resultados. Faça mudanças incrementais e preserve trabalho existente. Para tecnologias mutáveis, consulte a documentação oficial da revisão realmente usada. Não faça merge/publicação/ação sensível sem aprovação humana. Ao terminar, valide cada AC, atualize estado/board/risco/backlog/decisões, preencha este relatório e escreva o próximo prompt em `09_PROMPTS/NEXT_SESSION_PROMPT.md`. Apresente resumo, evidências, testes e limitações. Se bloqueado, pare no limite seguro e registre o próximo passo específico.


## Relatório de execução — atualização 2027-01-01

- Branch: `mission/M0013-computer-use-read-only-independent-base`; HEAD `088af664af0162c779b98f5b041696924f798e24`; `main` segue `4940282a88f95b113654cf379df26d96cdd484f2`.
- Corrigida exclusivamente a formatação Rustfmt de `crates/capri-infrastructure/src/windows_computer_use.rs`, conforme o log do CI #1834. Commit: `088af664af0162c779b98f5b041696924f798e24`.
- CI #1834: falhou no `cargo fmt --all -- --check` no adapter Windows. O smoke crate da toolchain passou 1/1; a validação workspace foi interrompida. Windows 11 GUI skipped por evento push.
- CI #1956 / run `53209345943` no HEAD atual: `in_progress/sem conclusão`; resultado ainda não concluído na última consulta. Não declarar testes workspace PASS.
- O adapter Windows agora enumera janelas visíveis por worker MTA e revalida HWND/PID/thread/process start time. `inspect_window` e `capture_window` continuam `Unsupported`.
- Sem UIA real, captura real, OCR, integração visual GPUI ou teste de desktop comprovando ausência de input/side effects.
- Critérios: **0/6 PASS; 6/6 NOT_VERIFIED**. Estado permanece `IN_PROGRESS`.
- Evidência de CI #1834: `07_STATE/EVIDENCE/M0013/CI-RUN-1834-2026-12-31.md`.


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

## Relatório de execução — atualização após CI #1957 (2027-01-01)

- Branch: `mission/M0013-computer-use-read-only-independent-base`; HEAD corretivo: `b6ef5c0fac175338e9929bf4e6441afaa3875714`; `main`: `4940282a88f95b113654cf379df26d96cdd484f2`.
- CI #1957 / `53209743030`, commit `33587d9be2e67738804149611760db48cbd183a3`: FAILURE no Clippy workspace em `windows_computer_use.rs:227`; lint `unnecessary_lazy_evaluations`. O script parou antes dos testes/build do workspace. GUI skipped por push.
- Correção no commit `b6ef5c0fac175338e9929bf4e6441afaa3875714`: duas expressões `and_then(|()| Err(DesktopAdapterFailure::Unsupported))` foram substituídas por `.and(Err(DesktopAdapterFailure::Unsupported))`. Nenhuma operação foi promovida de Unsupported.
- CI #1958 / `53210056603` está em execução no SHA corretivo; Windows x64 job `164776587889` em curso; GUI skipped por evento push.
- Nenhum teste Cargo local foi executado; evidência é remota do GitHub Actions.
- Critérios: 0/6 PASS; 6/6 NOT_VERIFIED. Estado permanece `IN_PROGRESS`.
- Próximo gate: aguardar CI #1958. Se x64 passar, abrir Draft PR para M0009 para executar GUI. Não mesclar.
- Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-1957-2027-01-01.md`.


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

## Relatório de execução — bloqueio upstream UIA e restauração do baseline (2027-01-01)

- Foram avaliadas as versões upstream `uiautomation 0.26.0`, `0.25.2` e `0.25.3`. As versões examinadas mantêm `use crate::inputs::MouseButton` em `core.rs`, enquanto `inputs` é condicionado por `feature = "input"`.
- CI #1976 push / run `53216494012` e CI #1977 PR / run `53216497956`, ambos no snapshot experimental `53696749f0df8795c10cbcc8a985156a74d6631c`, falharam em Clippy ao compilar o pacote upstream com `error[E0432]: unresolved import crate::inputs`. O lockfile foi parseado; `cargo tree --workspace --locked` e as verificações de fronteira arquitetural passaram. A compilação não avançou para testes/build do workspace.
- Não foi ativada a feature `input`, pois isso ampliaria a capacidade de teclado/mouse no modo OBSERVE. Métodos mutáveis de foco/context menu também são expostos por `UIElement` independentemente dessa feature.
- O incremento UIA foi retirado. `Cargo.lock`, `crates/capri-infrastructure/Cargo.toml` e `crates/capri-infrastructure/src/windows_computer_use.rs` foram restaurados ao snapshot de código validado na CI #1963 (`7e34af00f2eb1a23b43ac8693b6d7c981d106ae6`), preservando a documentação/estado subsequente.
- Evidência: `07_STATE/EVIDENCE/M0013/UIA-UPSTREAM-COMPATIBILITY-BLOCKER-2027-01-01.md`; handoff: `07_STATE/HANDOFFS/HANDOFF_M0013_UIA_BLOCKER_2027-01-01.md`.
- Estado funcional restaurado: enumeração/revalidação de janelas no worker MTA; `inspect_window` e `capture_window` continuam `Unsupported`.
- **Critérios: 0/6 PASS; 6/6 NOT_VERIFIED.** Nenhum AC foi promovido.
- PR #37 permanece Draft/open/unmerged; `main` inalterada em `4940282a88f95b113654cf379df26d96cdd484f2`.
- Próximo gate: escolher uma fonte UIA com API read-only compilável sem features de input, ou projetar wrapper mínimo privado; não ativar input e não relaxar `forbid(unsafe_code)` dos crates Capri.

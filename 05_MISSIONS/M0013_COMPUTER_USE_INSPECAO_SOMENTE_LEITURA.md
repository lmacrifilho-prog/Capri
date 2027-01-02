# M0013 — Computer Use — inspeção somente leitura

**Fase:** P04  
**Ordem:** 12  
**Estado:** `IN_PROGRESS` (iniciado em 2026-12-30).
**Branch ativa:** `mission/M0013-computer-use-read-only-isolated`.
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

## Relatório de execução — isolamento da integração (2027-01-01)

- A branch anterior mission/M0013-computer-use-read-only-independent-base foi comparada com a base e contém 110 commits à frente e 39 arquivos alterados, incluindo conteúdo de M0012/M0017A e documentos de outras frentes. Ela não será usada como origem de PR para M0013.
- Para preservar o histórico sem misturar missões, o código M0013 foi transportado em um commit isolado sobre mission/M0009-controlled-tool-execution (5284c50a5e525fe2db7d963769384f17390ed964) na branch mission/M0013-computer-use-read-only-isolated.
- O snapshot de código transferido é b6ef5c0fac175338e9929bf4e6441afaa3875714; somente arquivos de Domain/Application/Infrastructure e dependências diretas desta missão foram transplantados. A documentação transportada limita-se à M0013 e suas evidências.
- CI #1958 / run 53210056603 da branch anterior continuava in_progress na última consulta; o job x64 não tinha conclusão e o job GUI havia sido skipped pelo evento push. Nenhum resultado foi presumido.
- A nova branch isolada deverá ser validada por seu próprio CI antes de qualquer PR. Não usar o resultado da run #1958 como PASS da nova branch.
- Critérios continuam 0/6 PASS; 6/6 NOT_VERIFIED. UIA e captura continuam Unsupported; sem prova end-to-end de ausência de efeitos externos.
- Nenhuma alteração em main, nenhum merge e nenhuma PR criada nesta etapa.


## Relatório de execução — integração isolada e CI (2027-01-01)

- A branch anterior tinha 110 commits à frente e 39 arquivos alterados contra M0009, incluindo conteúdo de outras missões. Para não misturar escopos, foi criada a branch `mission/M0013-computer-use-read-only-isolated` diretamente sobre `mission/M0009-controlled-tool-execution` (`5284c50a5e525fe2db7d963769384f17390ed964`).
- Commit isolado: `2ece88ac7ec54c95d3eee70e135ed1bc03bdfe09`. Compare com M0009: 1 commit à frente, 0 atrás, 22 arquivos M0013.
- Os nove blobs de código/manifests/lockfile foram comparados individualmente com a origem do snapshot validado #1958; todos os SHAs são idênticos.
- CI #1958 terminou SUCCESS no Windows x64 para o código `b6ef5c0`: fmt, Clippy `-D warnings`, testes workspace, Release, Ollama real e smoke de janela nativa passaram. Windows 11 GUI foi skipped no evento push.
- A CI independente da branch limpa é #1960 / run `53211896579`, no commit `2ece88a`; permaneceu `in_progress` na última consulta, com job x64 no step de validação e GUI skipped por evento push.
- PR #37 é a PR Draft da branch antiga e não deve ser usada para integrar o snapshot limpo.
- Nenhum teste Cargo local foi executado; não há prova end-to-end UIA/captura nesta etapa.
- Critérios: **0/6 PASS, 6/6 NOT_VERIFIED**. Estado M0013: `IN_PROGRESS`.


## Relatório de execução — reconciliação das PRs #38/#39 (2027-01-01)

- Repositório exclusivo: `lmacrifilho-prog/Capri`. `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`; sem escrita ou merge nesta branch.
- A PR #38 mantém a integração isolada M0013, baseada diretamente em M0009 (`5284c50a5e525fe2db7d963769384f17390ed964`): branch `mission/M0013-computer-use-read-only-isolated`, head de código `246057218530243df0738c1962e5cb8cd51e60cf`, 23 arquivos alterados, Draft.
- A PR #39 adiciona correção empilhada: branch `fix/M0013-worker-queue-contention`, base na branch #38, head de código `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`, 2 arquivos alterados, Draft.
- Semântica adicionada em #39: fila cheia é `Busy` sem envenenar `unavailable`; canal desconectado é `WorkerUnavailable` e marca indisponibilidade. Foram adicionados testes unitários de ambos os casos e mensagem de erro explícita na Application.
- CI #1964 / run `53212481787` (PR #38) estava `in_progress` nos jobs Windows x64 e Windows 11 GUI.
- CI #1965 / run `53213119464` (PR #39) estava `in_progress` nos jobs Windows x64 e Windows 11 GUI.
- Status é fotografia de execução, não resultado: não houve conclusão final/logs finais inspecionados. Testes locais Cargo NÃO EXECUTADOS nesta sessão, pois não havia workspace local montado.
- Critérios permanecem 0/6 PASS; 0/6 FAIL; 6/6 NOT_VERIFIED. `inspect_window` e `capture_window` continuam `Unsupported`; UIA, captura nativa, OCR, integração GPUI e prova end-to-end de ausência de input/side effects ainda não demonstradas.
- PR #37/branch antiga acumulada permanece Draft e fora da linha de integração limpa. Não usar como base. M0012 não é dependência e não foi reaberta.
- Próximo gate: concluir e inspecionar #1964/#1965; revisar diffs e artefatos; corrigir apenas falhas observadas. Não mesclar nem alterar `main`.

## Relatório de execução — CI da integração limpa #1960/#1964 (2027-01-01)

- PR #38 / branch mission/M0013-computer-use-read-only-isolated, SHA 246057218530243df0738c1962e5cb8cd51e60cf, base M0009: CI #1964 terminou 2/2 SUCCESS, job x64 e job Windows 11 Enterprise GUI.
- Logs x64: Rust/Cargo 1.100.1; fmt, Clippy locked com -D warnings, testes workspace (305/305, zero falhas), Release build, smoke toolchain, verificações arquiteturais/forbid unsafe, integração real Ollama 1/1 e lifecycle da janela nativa concluídos.
- Windows 11: build Release, smoke da janela, captura e upload de artefato concluídos. Artifact 18429994806; screenshot Agents Recovery 1044×788/DPI 96 inspecionado. Foreground activation não estava disponível; captura via PrintWindow no HWND identificado. Aprovar/Negar/Retomar aparecem separados; nenhum controle de decisão foi acionado.
- Run #1960 / SHA anterior 2ece88ac7ec54c95d3eee70e135ed1bc03bdfe09 terminou SUCCESS x64; GUI skipped por evento push. Compare com o SHA da PR #38: 1 commit/8 arquivos, todos Markdown; nenhum código, manifesto ou lockfile mudou.
- PR #39 / run #1967: ainda in_progress no job x64; job GUI cancelado; logs retornam BlobNotFound. A correção da fila ainda não tem validação própria concluída.
- Nenhum comando Cargo local foi executado neste ciclo; workspace local não disponível.
- Critérios M0013 permanecem 0/6 PASS; 6/6 NOT_VERIFIED. CI genérica/GUI da app não prova UIA/captura read-only nem ausência de input/side effects. inspect_window e capture_window continuam Unsupported.

### Reconsulta operacional — 2027-01-01 (após nova consulta aos jobs e logs)

- Repositório confirmado via GitHub: `lmacrifilho-prog/Capri`; default branch `main`. O commit resolvido de `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- PR #38: aberta/Draft; CI #1964 confirmada em 2/2 SUCCESS (x64 e Windows 11 GUI).
- PR #39: aberta/Draft; head documental `858113c5adae7a53dbfdca0fe46e4270b92bd8e8`; o código validado pela tentativa corrente é `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`.
- CI #1965 tentativa 3 / run `53213119464`: jobs x64 `164791500836` e Windows 11 `164791500395` continuam `in_progress`. Steps ativos: validação workspace x64 e build/test Windows 11; captura/upload GUI ainda pendentes.
- Logs dos dois jobs retornaram `BlobNotFound`; artefatos ainda não listados. Nenhum PASS/FAIL pode ser inferido desta indisponibilidade.
- Revisão estática do diff #39: alteração de fila limitada; `Full → Busy` sem marcar worker indisponível e `Disconnected → WorkerUnavailable` com marcação. Os dois testes unitários estão presentes; não foram adicionadas operações de input.
- `inspect_window` e `capture_window` seguem explicitamente `Unsupported`. Dependência UIA não adicionada; nenhum novo teste de integração executado localmente.
- Testes Cargo locais: NÃO EXECUTADOS; workspace não montado. M0013 continua `IN_PROGRESS`, 0/6 PASS e 6/6 NOT_VERIFIED. Não alterar `main`, não mesclar e não mover PRs de Draft.

### Reconsulta CI #1965 — job Windows 11 GUI SUCCESS (2027-01-01)

- Run #1965 / `53213119464`: job Windows 11 `164791500395` **SUCCESS**; artifact `18432106762` baixado e inspecionado (21 arquivos, ZIP SHA-256 `e4e378a07299d377a820b6c23d0bcc07ed9583ed6b2f3432713b25b3846aefb1`).
- Capturas Agents Recovery e Skills Review (1044×788) e janela principal (1040×759) inspecionadas. Metrics: build Windows 26200, DPI 96, foreground activation false. Navegação geral por Tab/Enter; não constitui evidência M0013 de ausência de input.
- Job Windows x64 `164791500836` permanece `in_progress`; validação do workspace/lifecycle ainda ativa; logs indisponíveis com `BlobNotFound`.
- Estado da run permanece `in_progress`; aguardar conclusão e inspeção do x64 antes de fechar a correção da fila.
- Não alterar `main`, não mesclar ou mover PRs de Draft, não iniciar UIA nesta etapa.


## Encerramento do gate CI #1965

- Run #1965 / `53213119464`, tentativa 3, SHA de código `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`: **completed / success, 2/2 jobs**.
- Windows x64 `164791500836`: fmt, Clippy `-D warnings`, arquitetura/forbid unsafe, 307 testes workspace (0 falhas), Release build, Ollama real 1/1 e lifecycle de janela SUCCESS.
- Windows 11 GUI `164791500395`: SUCCESS, incluindo capturas e upload do artifact `18432106762`; digest `e4e378a07299d377a820b6c23d0bcc07ed9583ed6b2f3432713b25b3846aefb1`.
- A correção Busy/WorkerUnavailable está validada por CI no SHA informado. Os 16 commits seguintes na branch PR #39 são documentação Markdown apenas.
- A implementação UIA ainda não foi iniciada. Próxima tarefa é criar branch separada da PR #39 e implementar o slice UIA read-only, mantendo todos objetos COM/UIA no worker MTA; antes, gerar Cargo.lock pelo Cargo em Windows (não editá-lo manualmente) e passar CI x64/Windows 11.
- M0013 mantém 0/6 AC PASS e 6/6 NOT_VERIFIED. Testes Cargo locais NÃO EXECUTADOS. Main não alterada; PRs #38/#39/#40 continuam Draft e sem merge.


## Atualização operacional M0013 — UIA (2027-01-01)

- CI #1965 finalizada 2/2 SUCCESS; correção Busy/WorkerUnavailable validada.
- Iniciada branch mission/M0013-uia-read-only-inspection baseada no HEAD documental PR #39.
- Dependência pinada uiautomation 0.25.1, default features false, restrita a Infrastructure. Worker COM MTA cria UIAutomation com new_direct; código de inspeção read-only e bounded traversal em andamento.
- Password redaction: is_password é consultado antes de get_name; falha ao consultar impede leitura do name. Dados limitados/sanitizados; árvore revalidada.
- CI #1984 push está pendente sem jobs; lockfile ainda precisa ser gerado pelo Cargo no runner. Não classificar qualquer AC.
- Capture e OCR permanecem fora desta etapa.
## Relatório incremental — inspeção UIA e fixture ao vivo (2027-01-01)

- PR #42 continua aberta/Draft; HEAD f389f06245e6e48497d992d102fa7e9d051476d1, branch mission/M0013-uia-read-only-inspection.
- Adapter UIA read-only em worker COM MTA; TreeWalker control-view bounded; is_password precede AutomationId/Name; revalidação do HWND/PID/TID/process start; sanitização/bounds/element limits. capture_window continua Unsupported.
- O guard de arquitetura lista 32 métodos de input/foco/patterns/eventos/mutação compilados fora e proíbe módulos e feature input.
- Fixture live UIA adicionada e chamada no x64/Windows 11: inicia Capri, seleciona PID da janela visível, chama somente enumerate_windows/inspect_window, exige uma árvore não vazia/raiz única e ausência de AutomationId/Name para qualquer elemento classificado password. Resultado ainda não observado: CI #2022 push e #2023 PR estão in_progress.
- O caso password positivo ainda não foi provado porque a janela principal pode não possuir password controls. Não promover AC-04/05/06 por esta asserção condicional.
- O vendor uiautomation 0.25.2 contém unsafe COM internamente; first-party crates mantêm forbid unsafe. O limite de aceitação da dependência precisa ser revisado explicitamente.
- O artefato Cargo #2023 contém lockfile autêntico: 165.098 bytes, SHA-256 2b0239f188a874ef5b76ddadf89bb19255db42bc3a2a9e3569ed8089213a8c35. Ainda não foi commitado. Não editar manualmente.
- Revisão identificou truncamento silencioso quando mais de max_windows são encontradas; corrigir para erro explícito após os runs atuais.
- Estado da missão: 0/6 AC PASS; 6/6 NOT_VERIFIED. Testes locais Cargo NÃO EXECUTADOS. Sem merge ou alteração na main.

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

## Atualização reconciliada — 2027-01-02 (CI #2032–#2040)

- Fonte atual: repositório `lmacrifilho-prog/Capri`; branch `mission/M0013-uia-read-only-inspection`; HEAD `7cd1782e22dd5d16f2b76fd8c8da742aeeed693f`. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- PR #42 está aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`; sem merge.
- Commit `5be095c` faz o Domain rejeitar snapshot password com AutomationId ou Name. Commit `937aa42` acrescenta helper que não invoca getters de rótulos quando password e testes do contador de chamadas. Esses commits não adicionam APIs mutáveis, dependências ou unsafe first-party.
- CI #2033 (run `53227960587`) é 2/2 SUCCESS apenas em `bda2a7f`: 311 testes em cada target e live UIA smoke 1/1 em Windows x64/Windows 11, 19 elementos limitados, sem APIs de input. Não atribuir esse PASS ao HEAD atual.
- CI #2036 push (run `53299144778`) no SHA `937aa42` ainda estava `in_progress`, com job x64 em validação e GUI skipped por push. #2037 (PR no mesmo SHA) foi cancelada; #2038/#2039 também foram canceladas após novos commits. #2040 (PR, SHA documental `7cd1782`) foi cancelada antes de validação workspace/UIA. Nenhuma execução PR 2/2 atual foi concluída.
- Cargo.lock versionado segue sem UIA (blob `83832c1`, 163682 bytes). O artefato autêntico de #2036 (ID `18466132356`) gerou lock de 165098 bytes, SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`, incluindo `uiautomation 0.25.2`/derive 0.7.10. Bootstrap temporário e upload continuam no workflow.
- M0013 permanece **IN_PROGRESS, 0/6 AC PASS e 6/6 NOT_VERIFIED**. `capture_window` continua `Unsupported`; OCR e composição GPUI ainda não entregues. A evidência unitária password não substitui uma fixture UIA live com controle password real.
- Ver evidência consolidada em `07_STATE/EVIDENCE/M0013/CI-RUN-2032-2040-AND-PASSWORD-PRIVACY-2027-01-02.md` e handoff `07_STATE/HANDOFFS/HANDOFF_M0013_UIA_READONLY_2027-01-02.md`.
- Próximos gates: estabilizar branch e obter CI PR 2/2; versionar o lock autêntico sem edição manual e validar `--locked`; remover bootstrap/steps obsoletos somente depois; concluir captura bounded/cancelável e evidência AC por AC.
- Não reabrir missões concluídas nem iniciar M0014; não alterar `main`, merge, acesso, publicação ou estado Draft.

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


## Estado complementar — integração read-only ao consumidor (2027-01-02)

A tarefa 5 da seção 5 (“expor observações ao modelo como dados não confiáveis”) continua **NOT_VERIFIED**. Os crates de Domain, Application e Infrastructure exportam os contratos e o adapter, mas a inspeção de `apps/capri-desktop/src/lib.rs` e `apps/capri-desktop/src/main.rs` no HEAD funcional `d447cdb3913dedd0d87ebe8a7ccb718f1add24d0` não encontrou referências a `computer_use`, `ReadOnlyDesktopService` ou `WindowsReadOnlyDesktopAdapter`. Os smoke tests instanciam o adapter diretamente e não demonstram fluxo até agente/modelo/GPUI. Evidência: `07_STATE/EVIDENCE/M0013/MODEL-OBSERVATION-INTEGRATION-GAP-2027-01-02.md`. M0013 não pode ser fechada apenas com os seis ACs se esta tarefa permanecer sem implementação.

# M0013 — Computer Use — inspeção somente leitura

**Fase:** P04  
**Ordem:** 12  
**Estado:** `IN_PROGRESS` (iniciado em 2026-12-30).
**Branch ativa:** `mission/M0013-uia-read-only-inspection` (PR #42 Draft; base empilhada na integração limpa M0013).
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
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-01.md`.
  - Estado: `NOT_VERIFIED` — lacuna descrita na ficha individual.
- [x] **AC-M0013-02:** Alvos e janelas são identificados por evidência atual.
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-02.md`.
  - Estado: `PASS`.
- [x] **AC-M0013-03:** Falha de UIA/captura resulta em estado explícito.
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-03.md`.
  - Estado: `PASS`.
- [ ] **AC-M0013-04:** Dados coletados são minimizados e não persistidos além da política.
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-04.md`.
  - Estado: `NOT_VERIFIED` — lacuna descrita na ficha individual.
- [x] **AC-M0013-05:** Capability read-only não contém APIs de mutação.
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-05.md`.
  - Estado: `PASS`.
- [x] **AC-M0013-06:** Testes provam que ações mutáveis são inacessíveis neste modo.
  - Evidência: `07_STATE/EVIDENCE/M0013/AC-M0013-06.md`.
  - Estado: `PASS`.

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


## Relatório de execução — PR #42 e falha de compilação UIA (2027-01-01)

- Repo: `lmacrifilho-prog/Capri`; `main` = `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada. Branch de continuação `mission/M0013-uia-read-only-inspection`; código HEAD `a2ad3e611dc80e57732e24240ef2fd39512d88f2`. PR #42 aberta/Draft, sem merge.
- PR #42 adiciona inspeção UIA limitada no worker COM MTA, usando `uiautomation 0.25.1`. O código verifica `is_password()` antes de consultar o nome acessível, mas consulta AutomationId antes do password flag; rever minimização dos dados.
- CI #1986 / run `53217842611` no SHA anterior `695ffeb`: FAILURE 2/2. Ambos os jobs falharam no primeiro `cargo check` com `E0432 unresolved import crate::inputs` dentro de `uiautomation 0.25.1` com default features off; workspace tests/Clippy/captura não foram concluídos.
- Errata: o SHA `a2ad3e6` não ligou a feature upstream `input`. A falha #2001 confirmou o import incondicional do upstream; a branch migrou para `vendor/uiautomation 0.25.2`, subconjunto read-only sem módulo público `inputs`.
- A feature upstream `input` permanece desabilitada. O vendor não publica módulos de input/pattern/eventos e compila operações mutáveis fora. A guarda de arquitetura está preparada; ainda é necessária evidência em runtime.
- `capture_window` permanece `Unsupported`; OCR e composição GPUI não foram entregues. Não há evidência end-to-end de ausência de input/side effects.
- Testes Cargo locais NÃO EXECUTADOS (workspace local não montado). Nenhum teste do código UIA declarado PASS nesta fotografia.
- Evidência central: `07_STATE/EVIDENCE/M0013/CI-RUN-1986-AND-1989-STATUS-2027-01-01.md`. Estado: `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED.


## Atualização após correção estrutural do adapter — 2027-01-01

**Código/CI observado:** branch `mission/M0013-uia-read-only-inspection`; código `a1e68a02963f33dc831c06a52119ee69b3044c9e`; HEAD da branch incluindo ajuste do workflow `43a7a9b6f1537dd411b2effa025985563953abcf`. PR #42 permanece aberta e Draft, base `mission/M0013-computer-use-read-only-isolated`. `main` não foi alterada e permanece `4940282a88f95b113654cf379df26d96cdd484f2`.

- CI #1988 / run `53218273215`, no SHA `a2ad3e611dc80e57732e24240ef2fd39512d88f2`, falhou no `cargo check` por 26 erros em `windows_computer_use.rs`: helpers UIA estavam posicionados dentro do `impl ReadOnlyDesktopPort`, criando itens sem correspondência no trait e duplicando `inspect_window`. Esse erro antecede o commit de correção.
- Correção em `a1e68a0`: helpers movidos para escopo de módulo; o impl contém somente os três métodos definidos pelo port. Comentário de topo atualizado para refletir a inspeção UIA implementada e a captura ainda Unsupported.
- Ainda em `a1e68a0`, a leitura de metadados agora consulta `is_password()` antes de AutomationId e Name; em controles password ambos são omitidos, e erro do provider encerra a inspeção sem consultar esses valores.
- Ajuste de workflow em `43a7a9b`: remove a emissão de Base64 grande no log e publica `Cargo.lock` gerado como artefato `capri-generated-cargo-lock-<run_id>` após bootstrap. Não há Cargo.lock versionado confirmado neste snapshot.
- CI #2001 / run `53218800697`, evento pull_request, SHA `43a7a9b`: **in_progress** na última consulta. Windows 11 ARM64 job `164804342574` estava em `Test and build Capri x64 on Windows 11 ARM64`; Windows x64 job `164804343100` estava em `Bootstrap generated Cargo.lock (temporary)`. Conclusões dos jobs: ainda inexistentes. Nenhum artefato havia sido listado.
- CI #2000 / run `53218795182`, evento push, mesmo SHA: job x64 `164804395039` em bootstrap do lockfile; job Windows GUI foi skipped por evento push. Não tratar o run push como validação GUI.
- PR #42 continua Draft. Testes Cargo locais: **NÃO EXECUTADOS**; workspace não está montado. Não declarar testes, compilação ou GUI smoke PASS neste snapshot.
- Risco residual: o vendor contém unsafe interno de interop COM, isolado como dependência, enquanto os crates Capri proíbem unsafe. Preservar o guard read-only e não expor API mutável. AC-05/06 continuam NOT_VERIFIED até os testes/execução real.
- Estado de M0013: `IN_PROGRESS`, **0/6 AC PASS; 6/6 NOT_VERIFIED**. Não mesclar, não alterar `main`, não promover PR Draft e não reabrir missões concluídas.


## Errata e estado atual — vendor read-only / CI #2006 a #2010 (2027-01-01)

- A afirmação anterior de que o SHA `a2ad3e6` habilitou a feature `input` é incorreta. A dependência 0.25.1 permaneceu com `default-features = false`; a CI #2001 confirmou o import upstream incondicional `crate::inputs`.
- A implementação atual usa `vendor/uiautomation 0.25.2`, baseada no upstream v0.25.2, path dependency e excluída do workspace root. A feature `input` não existe no manifesto local; `lib.rs` não publica `inputs`, `patterns`, `events`, `clipboards`, `screenshots`, `controls`, `actions`, `processes` ou `dialogs`.
- 27 métodos de input/foco/context menu/event handlers/mutação de pattern/cache estão precedidos por `#[cfg(any())]`. Um guard em `test-architecture-boundaries.ps1` foi preparado para validar essa condição e a ausência dos módulos exportados.
- O vendor contém unsafe interno de COM herdado do upstream; os crates Capri proíbem unsafe no código first-party. A superfície vendorizada permanece isolada e requer revisão contínua.
- CI #2006 / SHA `5f3d5b8`: `cargo check --workspace --all-targets --locked` passou em Windows x64, mas `cargo fmt --all -- --check` falhou incluindo fonte vendorizada; Clippy/testes do workspace e captura GUI não foram alcançados. Toolchain smoke isolado passou 1/1.
- CI #2008 / SHA `09bf32d`: falhou 2/2 no mesmo `cargo fmt --all`, com diffs em `vendor/uiautomation/src/variants.rs`; o job GUI não chegou à captura de screenshot.
- Commit `aa14cb3ff65a9b2775b74bcb0c5f30564636d9a8` adicionou `#[rustfmt::skip]` aos módulos do vendor para preservar o conteúdo upstream. CI #2009 (push, run `53220501018`) e #2010 (PR, run `53220506364`) estavam em andamento nesse SHA; os jobs ainda não haviam concluído.
- Estado permanece `IN_PROGRESS`, 0/6 AC PASS, 6/6 NOT_VERIFIED. Testes Cargo locais não executados; workspace não montado.

## Relatório de execução — CI #2016 / smoke GUI Windows 11 (2027-01-01)

- Snapshot: `ef22da26320a66c538889427577f93fc976c091a`; PR #42 continua Draft.
- Job Windows 11 Enterprise desktop / native GUI smoke (ID 164813770539) concluiu SUCCESS no run #2016. Comandos de fmt, Clippy `-D warnings`, testes workspace e build Release passaram.
- Testes reportados: Application 134, Desktop lib 29, Desktop main 2, Domain 47, Infrastructure 98, `skill_catalog_import` 1 — total 311 passed / 0 failed.
- Capturas e ciclo de vida passaram nos cenários shell, Skills review e Agents recovery; resize/DPI e saída limpa ExitCode=0 foram verificados. Artefato 18434457735.
- Limitação do runner: foreground activation não foi concedida; o script confirmou HWND e obteve capturas via PrintWindow. Nenhum controle de aprovação/rejeição/retomada foi ativado no cenário Skills/Agents.
- O job independente Windows x64 da #2016 ainda estava `in_progress` na consulta; run #2015 de push também não tinha conclusão. Não declarar CI global verde.
- Este smoke não invoca o serviço UIA Computer Use para inspecionar janela externa. `capture_window` permanece `Unsupported`; sem evidência end-to-end para os ACs da missão.
- Critérios aprovados: **0/6**. Reprovados: 0. Não verificados: **6/6**. Estado: `IN_PROGRESS`.
- Evidência detalhada: `07_STATE/EVIDENCE/M0013/CI-RUN-2015-2016-WINDOWS-2027-01-01.md`.

## Relatório de execução — atualização 2027-01-02 — privacidade password e reconciliação de CI

- Repositório: `lmacrifilho-prog/Capri`; branch `mission/M0013-uia-read-only-inspection`.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- HEAD de código: `937aa427aaa58be6f7bf734490a22241911d36e8`; PR #42 continua aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`.
- CI #2033 / run `53227960587` passou 2/2 no HEAD anterior `bda2a7f9cf29c9c26f67a8eb5aee690b00308aca`, incluindo job Windows x64, job Windows 11 GUI, suite/build e `-UiaReadOnlySmoke`. A evidência não cobre os dois commits de privacidade posteriores.
- Commit `5be095c`: o domínio rejeita snapshots password que exponham tanto AutomationId quanto nome acessível; teste verifica as duas condições.
- Commit `937aa42`: o adapter consulta `is_password()` antes dos metadados e usa helper cujo contador de chamadas confirma que a closure de AutomationId/Name não executa em elemento password. O caminho comum continua lendo labels normalmente.
- CI #2036 / run `53299144778` (push) permanecia em andamento no job x64. CI #2037 / run `53299149519` (PR) teve tentativa 1 cancelada durante a compilação, sem erro de compilador observado. A tentativa 2 reiniciou apenas o job Windows 11 GUI ID `165062815702`; o job x64 `165062817358` permaneceu cancelled. Aguardar estados finais antes de declarar resultado.
- Cargo.lock versionado não inclui a dependência vendorizada `uiautomation 0.25.2`. Artefato Cargo gerado em #2033 foi inspecionado; tamanho 165098 bytes, SHA-256 `2b0239f188a874ef5b76ddadf89bb19255db42bc3a2a9e3569ed8089213a8c35`. O workflow regenera lock temporário antes de `--locked`; corrigir o lock versionado com saída autêntica do Cargo.
- Testes Cargo locais: NÃO EXECUTADOS; workspace local indisponível e Cargo não instalado neste ambiente. Branch remota atual foi validada por GitHub Actions.
- Limitações ainda presentes: `capture_window` retorna `Unsupported`; OCR e composição GPUI do observer não entregues. Nenhum AC promovido; 0/6 PASS, 6/6 NOT_VERIFIED até evidência individual.
- Nenhum merge, alteração de `main`, promoção da PR Draft, publicação ou mudança de acesso.

### Primeiro passo na retomada

Reconsultar runs #2036/#2037 no SHA `937aa427...`; concluir a avaliação dos jobs/logs/artefatos e, em seguida, versionar o Cargo.lock gerado pelo Cargo. Retomar M0013, sem repetir a correção da fila e sem reabrir missões anteriores.


## Relatório de execução — atualização WGC e CI #2050–#2053 (2027-01-02)

- HEAD de código observado: `2dc7b60b756d3dc6bf51b1850cb6928add66564f`; PR #42 Draft, aberta e não mesclada; `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- A captura deixou de ser `Unsupported`: o commit `7691cce` introduziu Windows Graphics Capture 2.1.0 com entrega de um frame BGRA8 bounded, cursor desabilitado e buffer transitório. O commit `2dc7b60` corrigiu somente Rustfmt/import.
- #2050/#2051 no SHA `7691cce` terminaram FAILURE no gate Rustfmt. Os logs mostram `cargo check` concluído no runner Windows 11, mas o fluxo não chegou ao teste de captura. #2052 push e #2053 PR no SHA `2dc7b60` estavam em andamento na última consulta.
- Finding estático a corrigir: o caminho no-padding de `as_nopadding_buffer` não preenche o vetor de destino, mas `copy_bgra_frame` usa o vetor como pixels. Corrigir com extração explícita de linhas safe e testes para linhas com/sem padding e buffer truncado.
- A nova dependência `windows-capture 2.1.0` precisa revisão formal das transitivas/licenças/manutenção/advisories/SBOM e acrescenta uma nova família Windows `0.101.x` ao grafo existente. O lock versionado também precisa ser reconciliado com resolução autêntica e reproduzível do Cargo.
- Nenhum AC promovido: **0/6 PASS, 6/6 NOT_VERIFIED**. UIA/WGC ainda precisam de smoke ao vivo, prova de ausência de input/efeitos colaterais e evidências individualizadas. OCR local e integração GPUI não estão demonstrados.
- Testes Cargo locais NÃO EXECUTADOS; workspace local não montado. Não alterar `main`, não mesclar, não promover PR #42 de Draft.
- Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-2050-2053-WGC-IMPLEMENTATION-REVIEW-2027-01-02.md`.


## Relatório de execução — CI #2060 / Windows 11 UIA + WGC (2027-01-02)

- Código validado: `74ff48830147f95ae035d8797f809e66c23f5b4a`; branch de execução `mission/M0013-uia-read-only-inspection`; PR #42 continua Draft.
- Job Windows 11 ARM64/x64 de #2060 terminou SUCCESS. `cargo check`, Rustfmt, Clippy `-D warnings`, testes workspace e build Release passaram.
- Testes do workspace: 317 passed, 0 failed, 2 ignored; ambos os testes ignorados de Computer Use foram executados explicitamente depois e passaram: UIA ao vivo (19 elementos) e WGC ao vivo (1026×752 BGRA8, 3.086.208 bytes).
- O artefato 18468416908 contém capturas e métricas do shell, Skills e Agents; o primeiro cenário encerrou com ExitCode=0. Foreground activation foi negada pelo runner e PrintWindow foi usado no HWND verificado.
- O harness executa UIA/WGC antes da navegação genérica; as ações Tab/Enter posteriores pertencem ao smoke de navegação do shell, não ao adapter read-only. Manter esta distinção no AC-01.
- CI #2060 ainda estava in_progress por causa do job Windows x64; #2059 push também continuava no job x64. Não declarar CI global verde.
- M0013 permanece IN_PROGRESS, 0/6 AC PASS e 6/6 NOT_VERIFIED até as evidências individuais e a revisão final dos ACs.
- Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-2060-WIN11-UIA-WGC-2027-01-02.md`.


## Execução adicional — CI #2064/#2065 e correção da matriz WGC (2027-01-02)

- HEAD validado: d447cdb3913dedd0d87ebe8a7ccb718f1add24d0; PR #42 aberta/Draft; main inalterada.
- #2065 Windows 11 GUI: SUCCESS. Cargo check, fmt, Clippy, testes workspace e build Release passaram. UIA vivo observou 19 elementos e WGC capturou 1026×752 BGRA8 (3.086.208 bytes). Testes de screenshot, resize/DPI e shutdown também passaram. Artefato: 18469855207.
- #2064 x64 push e #2065 x64 PR: FAILURE no smoke WGC ao vivo. O runner Server 2022 reportou CaptureOptionUnsupported (não ausência geral da API). Isso é incompatibilidade de opções no runner não interativo, não motivo para relaxar as opções de privacidade.
- Próximo incremento separa UIA e WGC: Server 2022 executa UIA somente; Windows 11 executa UIA e WGC real no mesmo processo observer, sem screenshot/navigation harness. Screenshots e navegação ficam em processos separados.
- Artefato vendor corrigido para copiar fonte vendor/uiautomation 0.25.2.
- R10 corrigido e validado em #2065. R7 lockfile versionado, R9 supply-chain transitive audit, R11 limite interno de resize FramePool permanecem abertos.
- Critérios aprovados: 0/6; não verificados: 6/6; estado IN_PROGRESS. Os novos arquivos de workflow/scripts ainda precisam de nova CI.


## Relatório de execução — CI #2066/#2067 no HEAD d9eb02b (2027-01-02)

- Evidência atual: `07_STATE/EVIDENCE/M0013/CI-RUN-2066-2067-2027-01-02.md`; handoff: `07_STATE/HANDOFFS/HANDOFF_M0013_CI_2066_2067_2027-01-02.md`.
- SHA de código validado: `d9eb02b087f00cc87e6946ae8254b692e7a89b9b`; `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- PR #42 permanece aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`, não mesclada.
- #2066 push: Windows x64 SUCCESS. #2067 pull_request: Windows x64 SUCCESS e Windows 11 GUI SUCCESS. O job GUI executa somente no evento pull_request.
- Ambos os ambientes passaram check, fmt, Clippy `-D warnings`, testes do workspace e build Release. Testes agregados por pacote: 320 passed, 0 failed, 2 ignored. Integração real com Ollama passou no job x64.
- Windows 11 executou UIA e WGC live no processo observer separado: 19 elementos e um frame BGRA8 1026×752 / 3.086.208 bytes. Nenhuma API de input foi invocada pelo adapter; screenshots e navegação Tab/Enter ocorreram em processos distintos.
- Server 2022 executa UIA e mantém falha explícita/fail-closed para opções WGC não suportadas; nenhuma opção de captura foi relaxada.
- Guard arquitetural passou: direção das camadas, composição GPUI, ausência de I/O direto na view, `forbid(unsafe_code)` nos crates first-party, módulos UIA input não exportados e 32 métodos mutáveis/foco/eventos compilados fora.
- Cargo gerou lockfile idêntico nos dois runs: 169.346 bytes, SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`. O arquivo ainda não está versionado; R7 continua OPEN.
- Reconciliação de riscos: R1 CLOSED para a matriz de runner atual; R2 CLOSED para o isolamento do observer; R6 CLOSED após revalidação do guard; R10 já era CLOSED. R5 permanece mitigado em código, aguardando fixture password real; R7, R9 e R11 permanecem OPEN.
- R11 continua bloqueio técnico: windows-capture 2.1.0 recria internamente o FramePool na alteração de ContentSize antes do callback; o limite posterior do frame não prova limite rígido para a alocação D3D. Não fechar sem controle antes da alocação e teste de resize.
- Não promover AC-M0013-01..06 com base somente na CI agregada: permanecem 0/6 PASS e 6/6 NOT_VERIFIED até provas individuais.
- Nenhum merge, alteração de main, publicação, mudança de acesso ou promoção da PR Draft.


## Revisão individual dos critérios — 2027-01-02

Revisão direta do código no SHA `d9eb02b087f00cc87e6946ae8254b692e7a89b9b`, validado pela CI PR #2067 (Windows x64 e Windows 11 GUI, 2/2 SUCCESS).

| Critério | Estado | Ficha |
|---|---|---|
| AC-M0013-01 | NOT_VERIFIED | `07_STATE/EVIDENCE/M0013/AC-M0013-01.md` — falta comparação independente before/after do estado externo da fixture. |
| AC-M0013-02 | PASS | `07_STATE/EVIDENCE/M0013/AC-M0013-02.md` — identidade opaca, revalidação PID/thread/process creation e UIA live. |
| AC-M0013-03 | PASS | `07_STATE/EVIDENCE/M0013/AC-M0013-03.md` — falhas tipadas, explícitas, propagadas e fail-closed. |
| AC-M0013-04 | NOT_VERIFIED | `07_STATE/EVIDENCE/M0013/AC-M0013-04.md` — retenção/egress e integração GPUI/model ainda não demonstrados. |
| AC-M0013-05 | PASS | `07_STATE/EVIDENCE/M0013/AC-M0013-05.md` — port read-only e APIs mutáveis compiladas fora. |
| AC-M0013-06 | PASS | `07_STATE/EVIDENCE/M0013/AC-M0013-06.md` — teste da superfície e guard executado no CI. |

**Resultado:** 4/6 PASS, 0 FAIL, 2 NOT_VERIFIED. M0013 continua `IN_PROGRESS`; a CI verde não resolve as lacunas AC-01/04 nem os riscos R5/R7/R9/R11.


## Relatório de execução — CI #2077 e governança do R11 (2027-01-02)

- Estado remoto verificado na branch `mission/M0013-uia-read-only-inspection`, HEAD `948c5399d2d3add9b92cae9b7f4b55ab4a09bb9e`; `main` permaneceu `4940282a88f95b113654cf379df26d96cdd484f2`.
- PR #42 permanece aberta/Draft, base `mission/M0013-computer-use-read-only-isolated`, sem merge.
- CI #2077 / run `53312682477` estava `in_progress` na consulta 14:46:20 UTC. Windows x64 concluiu bootstrap/artefatos e executava validação; Windows 11 concluiu setup/toolchain/linker e executava build/testes. O smoke vivo Windows 11 ainda estava pendente.
- Critérios: AC-02, AC-03, AC-05, AC-06 PASS; AC-01 e AC-04 NOT_VERIFIED. Resultado 4/6, sem reclassificar com base apenas no status agregado da CI.
- CR-0001 foi registrada em branch separada apenas como proposta de mudança crítica do caminho WGC. Não houve autorização explícita, portanto nenhuma dependência ou código foi alterado. R11 continua OPEN.
- Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-2077-STATUS-2027-01-02.md`.
- Nenhuma alteração de código, dependência, workflow, acesso, Draft, merge ou main nesta atualização documental.


## Relatório de execução — revalidação CI #2120/#2121 — 2027-01-02

- Código: `23eeb3d99b6cb2f47d4d1cb0bb0f19d53df6ede8`; branch M0013; main inalterada.
- CI push #2120 SUCCESS; CI PR #2121 **2/2 SUCCESS** em Windows x64 e Windows 11 ARM64.
- UIA live observou 19 elementos limitados; WGC capturou um frame BGRA8 1026×752 (3.086.208 bytes). O processo observer não chamou APIs de input e foi separado dos processos de screenshot/navegação.
- GPUI Desktop 32/32; os testes de clear, saída da rota e destruição da root view cancelando `ObservationContext` passaram.
- AC-01/AC-04 continuam NOT_VERIFIED; não há prova externa de estado before/after/event log e nem instrumentação completa de persistência/logging/egress. Manter 4/6 PASS, 2/6 NOT_VERIFIED.
- R5/R7/R9/R11 continuam OPEN; CR-0001 proposta sem aprovação. M0013 IN_PROGRESS.

Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-2120-2121-2027-01-02.md`.


## M0013 — fixture password real e prova de observer (2027-01-02)

- HEAD observado na branch de trabalho: 895fc1a14d29e31bee701795b117f96b78de29bf; PR #42 permanece aberta/Draft.
- Run #2139 Windows 11 SUCCESS: UIA 19 elementos bounded, fixture EDIT ES_PASSWORD redigida, fingerprint inalterado, log de mensagens monitoradas vazio; WGC executado na mesma fixture (446×173 BGRA) e na janela Capri (1026×752 BGRA). Windows x64 ainda estava em execução nesta fotografia.
- AC-02/03/05/06 continuam PASS; AC-01 e AC-04 continuam NOT_VERIFIED. Não contar a evidência de janela/fingerprint de #2124 (PR #45, revisão anterior) como integração validada no HEAD corrente.
- R5 passa a MITIGATED (fixture real validada em Windows 11, escopo limitado). R7/R9/R11 continuam OPEN.
- PR #43 Windows 11 passou no #2136 e x64 seguia em execução; PR #44 passou nos dois ambientes no #2137.
- A ficha de CI e limitações está em 07_STATE/EVIDENCE/M0013/CI-RUN-2136-2139-AND-OBSERVER-FINGERPRINT-2027-01-02.md.

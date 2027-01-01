# PROMPT DE CONTINUIDADE — CAPRI / M0013 COMPUTER USE READ-ONLY

Retome exclusivamente a missão M0013 no repositório oficial `lmacrifilho-prog/Capri`. Não use `macrifilho13-netizen/Capri` como repositório de trabalho.

## Estado remoto observado em 2027-01-01 (America/Sao_Paulo)

- URL oficial: https://github.com/lmacrifilho-prog/Capri
- Branch ativa: `mission/M0013-computer-use-read-only-independent-base`.
- Último HEAD de código inspecionado: `088af664af0162c779b98f5b041696924f798e24`.
- Base da branch: `mission/M0009-controlled-tool-execution`, commit `5284c50a5e525fe2db7d963769384f17390ed964`.
- Documentos de continuidade/evidência já foram adicionados à branch; consulte o HEAD remoto e os blobs atuais antes de editar.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, sem alteração.
- PRs encontradas: #32 M0012 Draft/open/unmerged; #34 CR-0002 open/unmerged; #35 CR-0003 open/unmerged. Não foi encontrada PR de M0013 até a consulta de 2027-01-01.
- Working tree local não observável pela integração GitHub: NOT_VERIFIED.

## Missão e dependências

- Ativa: M0013 — Computer Use — inspeção somente leitura; estado IN_PROGRESS.
- Dependências M0003, M0004 e M0009: DONE por evidência.
- M0012 não é dependência. DEC-022/CR-0001: M0012 DONE apenas FR-014-MCP (7/7 PASS) e nunca deve ser reaberta.
- FR-014-BROWSER segue Must em M0017A e fail-closed. R5/licenças e R2/R8/DNS continuam em M0017 sem aceite.

## Implementação já presente no código

- Domain: `crates/capri-domain/src/computer_use.rs` — IDs opacos, snapshots, bounds, árvore UIA, password redaction, limites e frame BGRA transitório com zeroização.
- Application: `crates/capri-application/src/computer_use.rs` — `ReadOnlyDesktopPort` com somente enumerate/inspect/capture; deadline e cancelamento cooperativo; validação de limites/identidade/árvore/frame; fake adapter tests.
- Infrastructure: `crates/capri-infrastructure/src/windows_computer_use.rs` — worker Windows COM MTA, fila limitada, enumeração de janelas visíveis e revalidação HWND/PID/TID/process-start. HWND/objetos nativos ficam privados ao worker.
- Dependência: `winsafe = "=0.0.29"`, feature `ole`, pinada e presente no Cargo.lock; metadata upstream indica MIT. Revisão em `07_STATE/EVIDENCE/M0013/WINDOWS-OBSERVER-ADAPTER-REVIEW-2027-01-01.md`.
- O módulo e a crate proíbem unsafe code.
- Limitações reais: `inspect_window` e `capture_window` retornam `Unsupported`; ainda não há UIA/árvore acessível real, Windows Graphics Capture, OCR ou integração plena à composition root GPUI. Não afirmar que Computer Use está funcional.

## Critérios

M0013 mantém **0/6 AC PASS e 6/6 NOT_VERIFIED**. Não promover qualquer AC apenas por revisão estática ou fake tests.

## CI — primeiro passo obrigatório

- Run #1956 / ID `53209345943`: https://github.com/lmacrifilho-prog/Capri/actions/runs/53209345943
- O HEAD testado é `088af664af0162c779b98f5b041696924f798e24`.
- Na última consulta de 2027-01-01 (~19:29 BRT), o job Windows x64 MSVC / Rust 1.100.1 estava IN_PROGRESS; o step de validação do workspace também estava IN_PROGRESS. Windows 11 GUI estava SKIPPED porque o evento foi push.
- Run #1809 / `52887567191` no commit anterior `f91727b...` terminou CANCELLED. Runs anteriores #1797/#1804/#1808 falharam em Rustfmt. Não contar nenhuma como sucesso.
- **Ação imediata:** consultar run #1956, job x64, steps e logs. Não assumir sucesso pelo estado anterior.
- Se x64 SUCCESS no SHA exato, criar uma Draft PR da branch M0013 para base `mission/M0009-controlled-tool-execution`; isso é o caminho documentado para executar a CI Windows 11 GUI. Não transformar Draft em Ready e não mergear.
- Se x64 falhar, analisar logs e corrigir apenas a falha demonstrada; manter os gates.

## Restrições técnicas/governança

- Preservar Rust + GPUI e arquitetura de quatro crates (Domain, Application, Infrastructure, Desktop).
- Não adicionar APIs de clique, teclado, Invoke, Select, SetValue ou outros caminhos mutáveis ao modo OBSERVE.
- Nenhuma permissão sensível ou mutável; fail-closed em timeout, worker indisponível, target stale ou capability Unsupported.
- Não executar ações de sistema/privilegiadas. Não afrouxar testes ou remover asserções.
- Não reabrir M0012, não investigar Browser nesta missão.
- Não fazer merge, release, publicação, force-push, nem alterar `main`.
- Antes de qualquer escrita, verificar branch HEAD e blob SHA atuais. Fazer commits pequenos e manter histórico.
- Atualizar estado/evidências apenas com resultados efetivamente observados. Esta sessão não executou cargo local; a CI #1956 ainda estava em andamento no último check.

## Arquivos de estado atualizados

- `07_STATE/CURRENT_CONTEXT.md`
- `07_STATE/MISSION_BOARD.md`
- `07_STATE/PROJECT_STATE.md`
- `07_STATE/RISK_REGISTER.md`
- `05_MISSIONS/M0013_COMPUTER_USE_INSPECAO_SOMENTE_LEITURA.md`
- `07_STATE/EVIDENCE/M0013/WINDOWS-OBSERVER-ADAPTER-REVIEW-2027-01-01.md`
- `07_STATE/HANDOFFS/HANDOFF_M0013_PROGRESS_2027-01-01.md`

## Primeiro passo de execução

Confirme o estado atual do run #1956 e da branch. Se a CI x64 tiver concluído SUCCESS, abra a Draft PR para habilitar a CI Windows 11 GUI e inspecione seu artefato. Caso contrário, trabalhe sobre a falha concreta. Em qualquer caso, continue M0013 e mantenha todos os ACs NOT_VERIFIED até evidência direta.

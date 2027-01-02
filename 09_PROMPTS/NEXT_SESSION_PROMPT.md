# PROMPT DE CONTINUIDADE — CAPRI / M0013 COMPUTER USE READ-ONLY

Você está iniciando um chat novo, sem acesso ao histórico da conversa anterior. Use este prompt como cápsula inicial e reconcilie tudo no GitHub antes de escrever.

## Repositório e autoridade

Trabalhe exclusivamente em https://github.com/lmacrifilho-prog/Capri (owner/repo: `lmacrifilho-prog/Capri`). **Não use `macrifilho13-netizen/Capri` como repositório de trabalho.** Não altere `main`, não faça merge, não publique release e não mova PR para Ready sem aprovação humana explícita.

Produto: Capri 1.0, arquitetura Rust + GPUI, camadas Domain → Application → Infrastructure, apresentadas pelo Desktop GPUI. Preservar `#![forbid(unsafe_code)]`, Policy Engine deny-by-default, fail-closed, menor privilégio e ausência de execução arbitrária de scripts. M0013 é estritamente observacional; não adicionar foco, clique, teclado, Invoke, Select, SetValue ou qualquer ação mutável. Windows 10 22H2 é alvo de compatibilidade; Windows 11 é alvo secundário.

## Missão e dependências

Missão ativa: **M0013 — Computer Use — inspeção somente leitura**. Tipo de handoff: `MISSION_INCOMPLETE`. Estado: `IN_PROGRESS`, **0/6 AC PASS; 6/6 NOT_VERIFIED**. Não iniciar outra missão no mesmo ciclo.

Dependências M0003, M0004 e M0009 estão concluídas por evidência persistente. M0012 não é dependência e não deve ser reaberta.

Leia antes de editar: `AGENTS.md`, `AI_RULES.md`, `README.md`, `QUICK_REFERENCE.md`, `01_GOVERNANCE/OPERATING_CONTRACT.md`, `DEFINITION_OF_DONE.md`, `SECURITY_RULES.md`, `HUMAN_APPROVALS.md`, `DECISION_LOG.md`, `02_PRODUCT/PRODUCT_VISION.md`, `V1_SCOPE.md`, `REQUIREMENTS.md`, `03_ARCHITECTURE/ARCHITECTURE_PRINCIPLES.md`, `04_ROADMAP/ROADMAP.md`, `07_STATE/PROJECT_STATE.md`, `MISSION_BOARD.md`, `CURRENT_CONTEXT.md`, `RISK_REGISTER.md`, `BACKLOG.md`, a ficha M0013 e o handoff mais recente em `07_STATE/HANDOFFS/`.

## Fotografia remota observada em 2027-01-01

- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`; sem alteração nesta sessão.
- PR #38: Draft, branch `mission/M0013-computer-use-read-only-isolated`, base `mission/M0009-controlled-tool-execution` (`5284c50a5e525fe2db7d963769384f17390ed964`), head `246057218530243df0738c1962e5cb8cd51e60cf`. O diff listado tem 23 arquivos, restritos à integração M0013 e suas evidências.
- CI #1964 / run `53212481787`: valida a PR #38; jobs Windows x64 MSVC/Rust 1.100.1 e Windows 11 Enterprise GUI estavam `in_progress` na última consulta. Nenhum resultado final foi visto.
- PR #39: Draft, branch `fix/M0013-worker-queue-contention`, empilhada sobre a branch da PR #38, head `09925182d8a9c901e5a7d517618c2f7bbfbbeba3`. O diff contém 2 arquivos: aplicação e adapter Windows.
- CI #1965 / run `53213119464`: valida a PR #39; jobs Windows x64 e Windows 11 GUI estavam `in_progress` na última consulta. Nenhum resultado final foi visto.
- PR #39 altera a semântica de erro da fila bounded: fila cheia → `DesktopAdapterFailure::Busy` sem marcar o worker indisponível; canal desconectado → `WorkerUnavailable` e marca indisponibilidade. Dois testes unitários cobrem esses resultados.
- PR #37 permanece Draft na branch anterior acumulada (110 commits/39 arquivos reportados no diagnóstico da missão); não usar como origem limpa. Não alterar PRs não relacionadas (#32, #34, #35).
- A branch #39 já recebeu commits documentais de estado/evidência nesta sessão. Confirme o HEAD atual; o SHA acima é o snapshot do código submetido ao CI, não necessariamente o HEAD após os commits Markdown.
- Working tree local e comandos Cargo locais: `NOT_VERIFIED` / NÃO EXECUTADOS. O workspace não foi montado neste ambiente.

## Situação funcional conhecida

- Domain: contratos de observação, snapshots, IDs opacos, limites e proteção de dados sensíveis.
- Application: `ReadOnlyDesktopPort`, validações, deadlines/cancelamento e testes com fake adapter.
- Infrastructure: worker COM MTA, enumeração e revalidação de janelas.
- `inspect_window` e `capture_window` continuam `Unsupported`. Ainda faltam UI Automation real em modo read-only, captura nativa transitória, OCR, integração GPUI e prova end-to-end de ausência de input/side effects.
- A correção #39 não conclui nenhum AC. CI iniciada não é PASS.

## Primeiro passo obrigatório

1. Consultar `main`, branches, PRs #37/#38/#39, bases/heads, changed files, reviews e histórico.
2. Consultar novamente runs #1964 e #1965. Quando concluídos, obter jobs, logs e artefatos; distinguir x64 e Windows 11 GUI. Se ainda estiverem em execução, não duplicar workflow nem registrar resultado.
3. Revisar os diffs contra M0009 e entre PRs; garantir que #38 continue somente M0013 e que #39 continue somente a correção da fila mais seus documentos de estado.
4. Se houver falha, corrigir apenas o erro observado e reexecutar os testes aplicáveis. Não relaxar lint, testes, Policy Engine ou segurança para obter verde.
5. Retomar a implementação read-only pendente somente depois da reconciliação e validação da correção da fila. UIA/COM/HWND permanecem encapsulados em Infrastructure; nenhum `unsafe` nem input mutável. Verificar dependências, APIs e licenças antes de adicionar crate.

## Critérios de aceitação da M0013

- AC-M0013-01: read-only não envia input nem altera estado externo.
- AC-M0013-02: alvos/janelas identificados por evidência atual.
- AC-M0013-03: falha de UIA/captura produz estado explícito.
- AC-M0013-04: dados minimizados e não persistidos além da política.
- AC-M0013-05: capability read-only não contém APIs de mutação.
- AC-M0013-06: testes provam inacessibilidade de ações mutáveis.

Todos seguem `NOT_VERIFIED`. Não promover AC com base em mocks, inspeção estática, compilação isolada ou CI sem prova correspondente. Só marcar `DONE` quando DoD estiver satisfeito e cada critério tiver evidência direta revisável.

## Encerramento deste ciclo

Atualizar missão, `PROJECT_STATE.md`, `MISSION_BOARD.md`, `RISK_REGISTER.md`, evidências por AC quando existentes, `CURRENT_CONTEXT.md`, handoff novo e este `NEXT_SESSION_PROMPT.md`. Manter backlog/decision log inalterados quando não houver mudança real. Registrar separadamente FEITO, TENTADO, FALHOU, BLOQUEADO e NÃO EXECUTADO. Não tocar em `main` nem mesclar PRs; preservar aprovação humana.


## Estado mais recente — após CI #1964/#1967 (2027-01-01)

- PR #38 / CI #1964: Windows 11 GUI job terminou SUCCESS, com captura de janela e upload; Windows x64 job permanece in_progress, portanto a run inteira não concluiu.
- PR #39 / CI #1967: head `3b86cb149b0d8db00c7e86b5ba794659ff6691f3`; Windows x64 e Windows 11 continuam in_progress após setup/checkout/toolchain, com validação/build em execução.
- PR #39 permanece Draft; PR #38 permanece Draft. Não mesclar e não alterar main.
- #1965 e #1966 foram cancelados devido a atualizações posteriores da branch; não os classificar como PASS.
- Nenhum teste Cargo local foi executado nesta sessão; workspace local não estava disponível. Os logs da run #1964 retornaram BlobNotFound no endpoint consultado.
- M0013 segue IN_PROGRESS: 0/6 AC PASS, 6/6 NOT_VERIFIED. UIA/captura real em Computer Use continuam incompletas. Primeiro passo do próximo ciclo: obter estados finais e logs/artefatos de #1964/#1967.

## Estado atualizado após CI #1960/#1964 — 2027-01-01

- PR #38 / run #1964 / SHA 246057218530243df0738c1962e5cb8cd51e60cf: 2/2 SUCCESS, Windows x64 e Windows 11 Enterprise GUI. Logs x64 confirmam fmt, Clippy -D warnings, 305 testes workspace sem falhas, Release build, Ollama real 1/1 e janela nativa; GUI captura e artefato 18429994806.
- Run #1960 / SHA 2ece88ac7ec54c95d3eee70e135ed1bc03bdfe09: SUCCESS x64. Compare #1960→#1964 = 1 commit/8 arquivos Markdown; nenhum código/manifesto/lockfile mudou. Evidência em 07_STATE/EVIDENCE/M0013/CI-RUN-1960-1964-SUCCESS-2027-01-01.md.
- PR #39 / run #1967, código no SHA 3b86cb149b0d8db00c7e86b5ba794659ff6691f3: x64 in_progress; GUI foi cancelado; logs x64 ainda BlobNotFound. O head documental atual é 858113c5adae7a53dbfdca0fe46e4270b92bd8e8; sete commits posteriores são Markdown somente.
- M0013 permanece 0/6 AC PASS e 6/6 NOT_VERIFIED; UIA/captura M0013 não implementadas. Testes Cargo locais não executados; workspace não montado.
- Próximo passo: obter resultado final/artefatos do run #1967; garantir nova GUI válida para o código #39; então retomar implementação de UIA read-only, sem unsafe e com UIA restrita ao worker MTA privado. Não tocar em main nem mesclar PR.



## Próxima fatia técnica — UI Automation read-only (proposta, 2027-01-01)

Antes de implementar, ler 07_STATE/EVIDENCE/M0013/UIA-READONLY-IMPLEMENTATION-PLAN-2027-01-01.md. Não adicionar dependência nem alterar Cargo.lock antes da validação própria da correção PR #39/CI #1968.

Pesquisa verificada: chamadas UIA do binding windows 0.62.2 são unsafe e não devem ser usadas diretamente sob forbid(unsafe_code). A candidata de wrapper é uiautomation 0.25.1 com default-features=false, mas os tipos UIAutomation/UIElement/UITreeWalker são !Send/!Sync e a API base ainda expõe click, send_keys, set_focus e try_focus. A crate deve ficar estritamente privada no worker MTA de Infrastructure; nunca exportar tipos UIA e nunca chamar métodos mutáveis. Usar new_direct dentro do COM guard existente e percorrer com TreeWalker de forma limitada, não materializar Vec de todos os filhos. Consultar o plano para requisitos de password redaction, revalidação, lockfile e testes Windows.

## Atualização de continuidade — CI #1965 tentativa 3 (2027-01-01)

- PR #39 / run #1965 / tentativa 3 / código 09925182d8a9c901e5a7d517618c2f7bbfbbeba3: job x64 e job Windows 11 em andamento após setup/checkout/toolchain; x64 workspace validation e GUI build/test continuam ativos.
- Compare desse commit ao HEAD documental 858113c5adae7a53dbfdca0fe46e4270b92bd8e8: 16 commits, nove arquivos exclusivamente Markdown; código permanece idêntico.
- Runs #1967 e #1968 foram canceladas; #1965 tentativa 3 é a execução atual. Não atribuir PASS antes da conclusão.
- PR #38 / #1964 é 2/2 SUCCESS; #1960 também SUCCESS no x64 e difere de #1964 apenas por Markdown.
- M0013 permanece 0/6 AC PASS e 6/6 NOT_VERIFIED. Depois de terminar #1965, iniciar a fatia UIA pelo plano 07_STATE/EVIDENCE/M0013/UIA-READONLY-IMPLEMENTATION-PLAN-2027-01-01.md.
- Não adicionar dependência, não editar Cargo.lock manualmente, não tocar em main, não mesclar.


undefined

## Continuidade atual — M0013 / 2027-01-02

Repositório exclusivo `lmacrifilho-prog/Capri`; main `4940282a88f95b113654cf379df26d96cdd484f2` inalterada. Branch M0013 HEAD `7cd1782e22dd5d16f2b76fd8c8da742aeeed693f`; PR #42 aberta/Draft, sem merge. M0013 `IN_PROGRESS`, 0/6 AC PASS e 6/6 NOT_VERIFIED. Não reabrir M0003/M0004/M0009/M0012 nem iniciar M0014.

#2033 foi 2/2 SUCCESS no SHA antigo `bda2a7f`. #2036 push no SHA `937aa42` estava in_progress sem job GUI; #2037 foi cancelada; #2038/#2039 canceladas após novos commits; #2040 PR no SHA `7cd1782` cancelada antes da validação. Exigir CI PR 2/2 no HEAD atual; resultados anteriores não são transferíveis.

Commits password: `5be095c` rejeita AutomationId e Name em snapshots password; `937aa42` não executa getters desses campos para password. Cargo.lock versionado segue sem UIA. Artifact Cargo #2036: 165098 bytes, SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`. Não editar checksums/grafo; usar arquivo autêntico gerado pelo Cargo e validar `--locked`.

Preservar Rust + GPUI, deny-by-default, fail-closed, first-party `#![forbid(unsafe_code)]`, sem APIs mutáveis nem scripts arbitrários. Vendor UIA contém unsafe upstream privado para COM; não expandir superfície. `capture_window` Unsupported; OCR/GPUI observer pendentes. Próximos passos: obter CI PR verde no HEAD estável; versionar lock; retirar bootstrap e upload registry 0.25.1 depois de locked CI; concluir captura bounded/cancelável e produzir evidência AC por AC. Sem merge/publicação/acesso/main.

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


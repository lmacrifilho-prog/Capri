# Handoff — Capri M0013 UIA read-only — 2027-01-02

## Repositório e governança

Trabalhar exclusivamente em `lmacrifilho-prog/Capri`. A `main` permanece em `4940282a88f95b113654cf379df26d96cdd484f2`. Não mesclar, publicar, mudar acesso, alterar `main`, mover PR para Ready ou mudar base sem autorização explícita. PR #42 permanece aberta/Draft. Não consultar nem utilizar outro repositório como fonte de trabalho.

Produto: Rust + GPUI, camadas Domain/Application/Infrastructure/Desktop. Preservar deny-by-default, fail-closed, `#![forbid(unsafe_code)]` nos crates Capri e o princípio OBSERVE/read-only. Não adicionar input, foco, clique, teclado, Invoke, Select, SetValue, clipboard write ou execução arbitrária de scripts.

## Missão

M0013 — Computer Use — inspeção somente leitura. **IN_PROGRESS; 0/6 AC PASS; 6/6 NOT_VERIFIED.** M0003/M0004/M0009 concluídas; M0012 não é dependência; M0014 não pode iniciar até o encerramento formal de M0013.

## Estado remoto observado

- Branch: `mission/M0013-uia-read-only-inspection`.
- HEAD remoto: `7cd1782e22dd5d16f2b76fd8c8da742aeeed693f`.
- PR #42: aberta/Draft; base `mission/M0013-computer-use-read-only-isolated` em `246057218530243df0738c1962e5cb8cd51e60cf`.
- Os commits funcionais mais recentes são `5be095c` (domínio rejeita snapshot password com AutomationId ou Name) e `937aa42` (helper e testes para não invocar getters em password). `5c23224`, `f094af7` e `7cd1782` são atualizações documentais/evidências.
- A PR #42 não foi mesclada. PR #40 é a linha documental separada; PR #37 é legado e não deve ser usada como branch de trabalho.

## CI por SHA — não misturar snapshots

- #2033 (run `53227960587`) passou 2/2 em `bda2a7f`, com 311 testes em cada target e smoke UIA ao vivo 1/1 no Windows x64 e Windows 11. O smoke viu 19 elementos da janela Capri e não chamou APIs de input. Isso NÃO valida `5be095c` nem `937aa42`.
- #2036 push (run `53299144778`) no SHA `937aa42` ainda aparecia `in_progress`, com Windows x64 na validação integrada e GUI skipped por evento push.
- #2037 (PR no SHA `937aa42`) foi cancelado.
- #2038/#2039 foram cancelados após avanço da branch.
- #2040 (PR no SHA documental `7cd1782`) foi cancelado antes de executar validação de workspace e smoke GUI. Não classificar como sucesso nem falha funcional.
- Reconsultar primeiro a branch e todos os runs mais recentes. A validação PR 2/2 mais recente continua sendo a #2033 no SHA antigo.

## Cargo.lock

- O lock versionado não contém `uiautomation 0.25.2`: blob `83832c1fe15e560e3afb21d27687bde8863abc75`, 163682 bytes.
- Artefato gerado pelo Cargo em #2036: ID `18466132356`; arquivo extraído 165098 bytes, SHA-256 `1f8c8e44353e06ecd2c41a4c108aa96f520930acd9a82804be7a69e786635b6c`; contém UIA 0.25.2 / derive 0.7.10.
- Não editar Cargo.lock manualmente. Incorporar bytes autênticos do artefato gerado pelo Cargo, então executar CI com `--locked` sem bootstrap temporário. Remover somente passos antigos que referenciam registry `uiautomation-0.25.1` depois de validar o lock versionado.

## Implementação / lacunas

- Worker COM MTA isolado em Infrastructure; TreeWalker Control View bounded; revalidação HWND/PID; snapshots com IDs opacos e dados minimizados.
- Password-first: `is_password()` antes de AutomationId/nome; erro de consulta falha fechado. Validador Domain agora também rejeita AutomationId e Name em snapshot password.
- 32 métodos de input/mutação/foco/eventos permanecem sob `#[cfg(any())]`; nenhum módulo público de input/pattern/eventos no vendor. Vendor 0.25.2 contém unsafe COM herdado upstream, confinado à dependência; first-party segue `forbid(unsafe_code)`.
- `capture_window` é ainda `Unsupported`; OCR/GPUI composition não implementados.
- Teste unitário password não prova UIA runtime com controle password real.
- Testes Cargo locais: NÃO EXECUTADOS; workspace/toolchain não disponíveis nesta sessão.

## Próximo passo válido

1. Verificar HEAD e PR #42 atuais; esperar/consultar CI de PR no SHA estabilizado.
2. Versionar o Cargo.lock exato autêntico (sem editar checksums manualmente) e validar locked builds.
3. Atualizar o workflow: remover bootstrap e upload do lock apenas depois de locked CI verde; remover fetch/upload registry 0.25.1 obsoleto, sem remover o vendor 0.25.2.
4. Adicionar/validar fixture password real (ou documentar a falta e manter AC não verificado).
5. Continuar captura bounded, transient, cancelável, sem bloquear MTA; não introduzir input.
6. Analisar AC-M0013-01..06 individualmente e anexar evidência direta; não promover critério só com build/CI ou unit test.

## Fonte de continuidade

Evidência: `07_STATE/EVIDENCE/M0013/CI-RUN-2032-2040-AND-PASSWORD-PRIVACY-2027-01-02.md`.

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

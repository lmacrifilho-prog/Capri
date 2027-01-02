# Revisão de implementação — captura WGC M0013 — commit 7691cce — 2027-01-02

## Identidade / escopo

- Repositório oficial: `lmacrifilho-prog/Capri`.
- Branch funcional observada: `mission/M0013-uia-read-only-inspection`.
- Commit revisado: `7691cce721ee0726c05b32f2ea2dfa86707fae79`.
- PR #42 permanece aberta/Draft; `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- A revisão é estática; não declara que compilou, executou ou validou a captura ao vivo. CI #2050/#2051 estava em andamento na fotografia consultada.

## Incremento observado

- Adiciona `windows-capture = 2.1.0` com versão exata no manifesto de Infrastructure.
- Implementa `CaptureOneFrame`, seleciona um HWND já validado, configura BGRA8, sem cursor e sem secondary windows, deixa a borda do sistema em Default e usa `start_free_threaded`.
- Callback envia por canal bounded de capacidade 1 e pede parada após um frame.
- Captura roda em supervisor separado do worker UIA; validação do alvo é refeita após a cópia.
- Há teste Windows live ignorado pela suíte normal e acionado pelo lifecycle script; ele verifica dimensões, BGRA8, stride, byte length e orçamento. Não verifica a imagem visual em si e não prova por si só ausência de efeito colateral em todos os caminhos.

## Achados

### BLOCKER — vetor de pixels permanece vazio em frames sem padding

No `copy_bgra_frame`, o código faz `Vec::with_capacity(expected_bytes)`, chama `buffer.as_nopadding_buffer(&mut pixels)` e mede o slice retornado. No crate `windows-capture 2.1.0`, `FrameBuffer::as_nopadding_buffer` retorna diretamente `raw_buffer` quando `has_padding() == false`; nesse caminho ele não redimensiona nem copia para o Vec passado. A função então recebe um slice do tamanho correto, mas `pixels.len() == 0`; `CapturedFrame::new` exige `pixels.len() == stride_bytes * height` e rejeita o frame como inválido. O caminho provavelmente ocorre em larguras cujo BGRA row bytes já estão alinhados ao row pitch, por exemplo 1280 ou 1600 pixels se o row pitch for exatamente largura × 4.

Referências:
- Fonte upstream de FrameBuffer: https://docs.rs/crate/windows-capture/2.1.0/source/src/frame.rs (ver `as_nopadding_buffer`, ramificação sem padding e resize apenas na ramificação com padding).
- Contrato local: `crates/capri-domain/src/computer_use.rs`, `CapturedFrame::new`, exige igualdade entre tamanho do Vec e bytes esperados.

Correção necessária: copiar o slice retornado para um Vec próprio (ou separar explicitamente os caminhos padded/unpadded), mantendo a checagem de dimensões e orçamento **antes** da alocação. Adicionar testes determinísticos para ambos os caminhos e garantir que o Vec enviado ao Domain contém exatamente os bytes retornados.

### HIGH — cancelamento não é observado durante a espera pelo primeiro frame

`capture_one_frame` calcula `remaining` uma única vez e faz `frame_receiver.recv_timeout(remaining)`. Se `ObservationContext` for cancelado pelo chamador antes do deadline, esse receiver não acorda por causa do token de cancelamento; a captura pode continuar e fazer readback/cópia depois do cancelamento. O worker externo percebe o cancelamento na sua própria poll, marca o adapter indisponível e retorna, mas o supervisor da captura continua usando o prazo antigo.

Correção necessária: propagar um token de cancelamento para `CaptureFlags`, conferir antes do buffer readback/cópia e usar espera em intervalos limitados (por exemplo, 50 ms) com `context.check()/remaining()`. Após cancelamento, parar a sessão e descartar/zerar qualquer buffer parcial.

### HIGH — stop/wait do crate faz join sem prazo

`CaptureControl::wait()` chama join do thread de captura; `CaptureControl::stop()` envia WM_QUIT e depois também faz join. Esses métodos não oferecem timeout de join. O supervisor separado impede que um driver/callback bloqueado congele o thread COM/UIA, mas o worker outer marca o adapter indisponível enquanto o supervisor pode permanecer preso e reter a thread/recursos WGC. O timeout da resposta ao Application não prova shutdown do thread interno.

Fonte upstream:
https://docs.rs/crate/windows-capture/2.1.0/source/src/capture.rs (CaptureControl::wait/stop e join_capture_thread).

Correção/mitigação necessária: documentar o estado terminal e ownership de recursos; provar o caminho de encerramento em callback normal, target fechado e timeout; estabelecer um mecanismo supervisor que não faça join infinito no thread de UIA nem aceite nova operação após timeout. Se o thread nativo não puder ser terminado com garantia, registrar limitação explícita e evitar alegar cancelamento completo.

### MEDIUM — validar pitch e buffer span antes do unpadding

O código confere somente `buffer.row_pitch() >= stride_bytes`. O FrameBuffer também expõe `depth_pitch()`; a rotina upstream usa `row_pitch * y` para ler cada linha. Antes de chamar `as_nopadding_buffer`, validar aritmeticamente `row_pitch * height`, comparar com `depth_pitch`, exigir limites plausíveis e verificar que não excede o máximo temporário admitido (incluindo padding por linha). Não depender apenas do tamanho final sem padding para limitar o readback/temporary memory.

### MEDIUM — lint / documentação stale

- `PixelFormat` aparece no import de topo de `windows_computer_use.rs`, mas nas linhas revisadas seu uso explícito está somente no teste `#[cfg(test)]`. Verificar o build não-test de Infrastructure com Clippy `--all-targets -- -D warnings`; mover o import para o módulo de teste se o target normal acusar `unused_imports`.
- O comentário de módulo no início do arquivo ainda diz que captura nativa permanece `Unsupported`, embora o commit a implemente. Atualizar somente depois de a capacidade estar validada; não transformar implementação parcial em claim de suporte.

## Segurança preservada / pontos positivos

- Captura é por HWND específico, nunca picker/monitor/desktop inteiro.
- O HWND permanece privado de Infrastructure; o worker revalida PID/thread/process creation time antes e depois.
- Callback tem resposta de capacidade 1; configura BGRA8, sem cursor, sem secondary windows.
- `DrawBorderSettings::Default` mantém comportamento nativo do Windows; não pedir Borderless permission nem usar configuração para remover a borda.
- `CapturedFrame::Drop` zera bytes do frame. Não foi observada persistência em disco ou envio remoto na alteração revisada.
- O crate terceiro contém internals `unsafe` para WinRT/D3D e marca `Window` Send por implementação upstream. A API continua confinada ao adapter Infrastructure; não afirmar que dependências externas são livres de unsafe. Os crates Capri first-party continuam com `#![forbid(unsafe_code)]`.

## CI e evidência

Na última consulta, #2051 (PR) e #2050 (push) estavam em andamento no HEAD `7691cce`. Ainda não há resultado final. O teste live de WGC está marcado `#[ignore]` e foi adicionado ao lifecycle script; só a conclusão da job Windows 11 após a execução desse teste poderá fornecer runtime evidence. Não marcar AC de captura PASS antes de logs e teste ao vivo no SHA exato.

## Próxima sequência

1. Concluir #2050/#2051 no SHA `7691cce`; guardar logs/artefatos e separar resultados de push e PR.
2. Corrigir o caminho no-padding e acrescentar testes unitários determinísticos.
3. Propagar cancelamento e testar encerramento/cancelamento/target fechado sem bloquear o worker UIA.
4. Validar row_pitch/depth_pitch e limites da área temporária.
5. Reexecutar Clippy/testes Windows x64 e Windows 11 ARM64; depois repetir smoke de UIA e captura ao vivo.
6. Só então promover evidência de AC-M0013-01..06 individualmente. M0013 permanece `IN_PROGRESS`, 0/6 PASS e 6/6 NOT_VERIFIED.

Nenhuma alteração de código, dependência ou Cargo.lock foi feita por esta revisão.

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


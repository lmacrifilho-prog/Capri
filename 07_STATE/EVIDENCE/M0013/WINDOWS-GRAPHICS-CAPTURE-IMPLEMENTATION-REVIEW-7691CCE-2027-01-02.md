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

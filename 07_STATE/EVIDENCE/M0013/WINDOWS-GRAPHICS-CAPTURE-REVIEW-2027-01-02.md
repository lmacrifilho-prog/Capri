# Revisão técnica — Windows Graphics Capture para M0013 — 2027-01-02

## Estado e escopo

Este documento registra uma avaliação técnica, não uma decisão de dependência nem autorização de implementação. Foi consultado o repositório oficial `lmacrifilho-prog/Capri`; a branch funcional observada estava em `6a095f4566dfdc67fb8714dbf3443d131378a7cf`, PR #42 aberta/Draft. `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`.

A interface `ReadOnlyDesktopPort` já prevê `capture_window`, `CapturedFrame` e `ObservationLimits.max_frame_bytes`. O método do adapter ainda responde `Unsupported`. A captura deve permanecer OBSERVE-only e não pode ativar, focar ou enviar input à janela.

## Candidata examinada: wgc 3.1.0

Fontes públicas consultadas em 2027-01-02:

- Docs/API e construtores: https://docs.rs/wgc/3.1.0/wgc/ e https://docs.rs/wgc/3.1.0/wgc/capture/struct.Wgc.html
- Manifesto e licença: https://docs.rs/crate/wgc/3.1.0/source/Cargo.toml
- Código de captura: https://docs.rs/crate/wgc/3.1.0/source/src/capture.rs
- Código do frame: https://docs.rs/crate/wgc/3.1.0/source/src/frame.rs
- Código do builder: https://docs.rs/crate/wgc/3.1.0/source/src/builder.rs
- Microsoft CreateForWindow: https://learn.microsoft.com/windows/win32/api/windows.graphics.capture.interop/nf-windows-graphics-capture-interop-igraphicscaptureiteminterop-createforwindow
- Microsoft CreateFreeThreaded: https://learn.microsoft.com/uwp/api/windows.graphics.capture.direct3d11captureframepool.createfreethreaded
- Microsoft IsBorderRequired: https://learn.microsoft.com/uwp/api/windows.graphics.capture.graphicscapturesession.isborderrequired

Pontos favoráveis: `wgc 3.1.0` (MIT OR Apache-2.0) dispõe de `Wgc::new_from_hwnd(HWND)`, captura um `GraphicsCaptureItem` de janela específica, oferece RGBA8/BGRA8, fila configurável e pixels por frame. A API Win32 `CreateForWindow` requer Windows 10 versão 1903/build 18362 ou posterior.

Dependências declaradas pelo crate: `smart-default 0.7.1`, `thiserror 2.0.18`, `tracing 0.1.44`, `windows 0.62.2` e `windows-future 0.3.2`. `windows 0.62.2` já existe na linha do vendor UIA; ainda seria necessário avaliar o delta real do grafo, a licença de cada dependência transitiva e a compatibilidade com Rust 1.100.1.

## Bloqueadores para adoção direta

1. `Wgc` é `!Send` e `!Sync`; sessão e frames devem nascer e ser usados na mesma thread proprietária. A API não pode atravessar o limite de worker como objeto COM/WinRT.
2. O iterador de `Wgc` bloqueia até chegar frame. O código-fonte usa `GetMessageW` num loop sem timeout/cancelamento cooperativo; isso não corresponde ao deadline de `ObservationContext` e pode deixar um worker preso. A implementação atual também cria uma DispatcherQueue e usa `Direct3D11CaptureFramePool::Create`, não a variante free-threaded.
3. `Frame::pixels_fitted` aloca com multiplicação `u32` de largura × altura × bytes por pixel antes de devolver o buffer. O Capri teria de validar dimensões e bytes com aritmética checked **antes** de solicitar os pixels; confiar no limite posterior de `CapturedFrame::new` seria tarde demais.
4. `Frame::pixels` devolve RGBA/BGRA com canais premultiplicados. O contrato Capri é BGRA8; a configuração/cópia teria de ser explícita e testada, incluindo alpha e stride.
5. A sessão do WGC apresenta normalmente uma borda colorida de indicação de captura. Desativar essa borda exige consentimento do usuário via `GraphicsCaptureAccess.RequestAccessAsync(Borderless)` e capacidade `graphicsCaptureWithoutBorder`; não solicitar essa permissão nem definir `display_border(false)`. Manter a indicação do sistema.
6. O crate contém blocos `unsafe` internos para COM/D3D/D2D. A API Rust externa ser segura não transforma a implementação upstream em código sem unsafe; qualquer adoção deve manter isolamento/inspeção de fonte e licença.

**Conclusão:** não integrar `wgc 3.1.0` diretamente na implementação atual. O construtor por HWND é útil, mas o iterador bloqueante, o ciclo de vida DispatcherQueue e a alocação não limitada exigiriam contornos relevantes e poderiam quebrar o isolamento do worker UIA.

## Desenho técnico preferido para protótipo controlado

Avaliar um adaptador privado mínimo sobre Windows Graphics Capture, isolado em Infrastructure/vendor, em vez de expor `wgc::Wgc` à aplicação:

1. Criar o `GraphicsCaptureItem` somente do HWND validado via `IGraphicsCaptureItemInterop::CreateForWindow`. Não usar picker, monitor ou desktop inteiro.
2. Usar `Direct3D11CaptureFramePool::CreateFreeThreaded`. A Microsoft documenta que ele remove a dependência de DispatcherQueue e dispara `FrameArrived` no worker interno do frame pool.
3. O callback deve apenas notificar uma fila/canal bounded de capacidade 1; não copiar pixels, não criar frames extras e não registrar conteúdo. O worker proprietário espera com `recv_timeout(ObservationContext::remaining())`, chama `TryGetNextFrame` e fecha sessão/frame pool em timeout/cancelamento.
4. Executar a captura num worker próprio, separado do worker UIA, para que um driver/provider bloqueado não inutilize a observação da árvore. O worker de captura tem sua própria fila bounded e estado terminal `WorkerUnavailable` em falha de cancelamento/recuperação.
5. Revalidar o token interno do alvo (HWND, PID e instante de criação do processo) imediatamente antes e depois da captura. Não exportar HWND ou interfaces WinRT para Domain/Application.
6. Rejeitar janela inválida, invisível/minimizada quando não capturável, frame vazio, resize instável e alvo stale com falha explícita; sem retry cego.
7. Antes de qualquer leitura/cópia, verificar largura/altura positivas e limites máximos; calcular `row_bytes`, `total_bytes` e `stride` com `checked_mul/checked_add`; exigir `total_bytes <= limits.max_frame_bytes` e hard maximum. Copiar somente linhas validadas para um buffer BGRA8 tightly packed.
8. Usar apenas um frame, fila de tamanho 1, sem cache, sem gravação em disco, sem persistência, sem envio remoto. Transferir diretamente o buffer para `CapturedFrame`, cuja destruição já zera os bytes.
9. Não desativar a borda de captura do Windows e não pedir capacidade Borderless. Cursor deve ser excluído por padrão; popups/secondary windows não devem entrar sem requisito separado e capacidade suportada.

A implementação de WinRT/D3D exigirá um boundary auditável para `unsafe` (preferencialmente crate vendor pequeno, API pública read-only e testes de superfície), mantendo os crates Capri first-party com `#![forbid(unsafe_code)]`.

## Gates para decisão futura

- Revisar fonte, licenças, MSRV, release pin/checksum e grafo completo antes de adotar qualquer crate.
- Provar compilação Rust 1.100.1 nos dois targets usados pela Capri.
- Testar janela real, minimized/closed, HWND reutilizado, PID/start-time mismatch, resize, frame vazio, limite de bytes, timeout, cancelamento e shutdown.
- Provar que timeout do worker de captura não desliga worker UIA.
- Testar ausência de input/foco/Invoke/Select/SetValue e ausência de armazenamento/egress.
- Só então implementar `capture_window` e anexar evidência por AC.

Até esses gates serem aprovados, `capture_window` continua `Unsupported`, OCR continua não iniciado e M0013 permanece 0/6 AC PASS, 6/6 NOT_VERIFIED.

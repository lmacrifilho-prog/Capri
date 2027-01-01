# M0013 — captura WGC de uma única frame

**Data:** 2027-01-01 (America/Sao_Paulo)  
**Repositório:** `lmacrifilho-prog/Capri`  
**Branch:** `mission/M0013-computer-use-observe`  
**HEAD de código submetido à CI:** `dc9c4f30cd5e7d1fb73a8c1d541bb343306143ff`  
**Estado:** implementação adicionada; compilação/testes Windows desta revisão ainda pendentes; nenhum AC M0013 promovido.

## 1. Superfície

O adapter `crates/capri-infrastructure/src/windows_uia_observation.rs` implementa `capture_window` via `windows-capture 2.1.0` (MIT), fixado no manifesto e no `Cargo.lock`.

O fluxo:
1. resolve o target opaco no registry efêmero da listagem;
2. reenumera UIA e exige fingerprint idêntico (HWND, PID, Runtime ID e classe);
3. testa a elegibilidade do HWND com `Window::is_valid()`;
4. inicia uma sessão WGC vinculada ao HWND, não ao desktop inteiro;
5. captura a primeira frame na callback e pede parada;
6. o caller recebe no máximo um resultado, chama `CaptureControl::stop()` e junta o worker;
7. revalida o mesmo fingerprint UIA após a captura e descarta a frame se a identidade tiver mudado.

Não existe fallback GDI, desktop-wide, screenshot de navegador ou persistência em arquivo.

## 2. Opções de captura

- Cursor: `WithoutCursor`.
- Borda: `WithBorder`.
- Janelas secundárias: `Exclude`.
- Formato solicitado à crate: `ColorFormat::Rgba8`.
- Apenas uma frame é transportada pela `sync_channel(1)`; a callback descarta a capacidade de enviar depois da primeira utilização.

O contrato Domain `CapturedWindowFrame` guarda `width`, `height` e `rgba8`. Não presume alpha straight ou premultiplicado. Não foi validada captura HDR, metadados de cor ou conversão para perfil de tela; a implementação atual é limitada ao RGBA8 solicitado.

## 3. Limites de memória

Antes de copiar a textura GPU para CPU, o código valida:
- dimensões não nulas;
- até 32.768 pixels por dimensão;
- até 16 megapixels;
- exatamente 4 bytes/pixel;
- máximo de 64 MiB de pixels por frame;
- comprimento copiado exatamente igual a `width * height * 4`.

Testes puros do helper cobrem uma frame 1920×1080 e limites de dimensão/área. Isso não comprova a captura de um HWND real.

## 4. Target e stale state

A captura não confia apenas em HWND. UIA valida a fingerprint antes e depois da sessão WGC. Janela destruída, HWND reutilizado, PID/Runtime ID/classe alterados ou target expirado resultam em erro explícito e a imagem recém-capturada é descartada.

## 5. Threading e timeout — risco residual explícito

A crate WGC usa worker dedicado. A callback envia a primeira frame e pede parada via `InternalCaptureControl`. O caller consome `CaptureControl::stop()`, que solicita `WM_QUIT` e executa `join()` do worker.

O timeout controla a espera por uma frame no canal, mas **não é garantia de interrupção forçada** de uma chamada nativa/driver que esteja bloqueada dentro do callback. `stop()` faz join síncrono e pode levar mais tempo do que o prazo inicialmente solicitado se a API nativa não retornar. O worker in-flight bounded do Application impede que novas chamadas criem uma fila ilimitada de threads bloqueadas; não consegue interromper uma chamada nativa bloqueada. Até ensaio com janela real, esse residual permanece aberto e a observação deve ser tratada como possivelmente demorada.

Se `stop()` não conseguir encerrar/juntar o worker, a captura retorna `ProviderFailure`, não entrega pixels e o slot do worker Application permanece ocupado até o encerramento real do worker de observação.

## 6. Dependências e supply chain

- `windows-capture = 2.1.0`, MIT.
- `windows = 0.101.0` com feature `Win32_UI_WindowsAndMessaging`, necessária ao build do upstream `uiautomation 0.26.0`.
- `uiautomation = 0.26.0`, Apache-2.0, `default-features=false`, feature upstream `input` necessária por import incondicional de `MouseButton`; Capri não reexporta nem usa inputs.
- `windows-core = 0.101.0`.
- Cargo.lock canônico gerado pelo Cargo 1.100.1. Foram corrigidos `zbus 6.11.1 → 6.12.0` e `zgvariant 2.0.0 → 2.1.0` para resolver RUSTSEC-2026-0752 e RUSTSEC-2026-0751.

## 7. Validação observada

- CI #53158212761: RustSec e SBOM passaram; job Windows falhou antes dos testes, com erros no escopo do helper `resolve_window_context`, teste duplicado e dereference do `OnceLock`. Esses erros foram corrigidos.
- CI #53158768441: falhou em Rustfmt por uma linha em branco excedente após o método de captura; nenhum erro novo de compilação foi observado.
- CI #53158968564: após a correção de Rustfmt, o workflow oficial está em execução sobre o código atual. Não registrar compile/Clippy/test/Release PASS até sua conclusão.
- O job Windows 11 desktop é ignorado no evento `push`. Nenhuma prova de captura WGC real ou de lifecycle UIA foi executada em desktop Windows nesta evidência.

## 8. Próximos gates

1. Fechar CI #53158968564 e corrigir compile/Clippy/tests/RustSec caso haja falha.
2. Criar ensaio Windows 11 com janela descartável e HWND conhecido, provar listagem, inspeção, uma única frame, dimensões/bytes, cursor OFF/border ON, close/stale e encerramento/join.
3. Testar timeout sem frame e observar o comportamento real do join; documentar a latência e manter fail-closed.
4. Determinar tratamento de HDR/perfis de cor antes de prometer fidelidade a todos os displays.
5. Implementar OCR local obrigatório em região explícita após UIA/WGC: assets locais hash-pinned, sem egress e sem retenção.
6. Manter os seis AC M0013 como `NOT_VERIFIED` até evidência por critério.

**Estado da missão:** `IN_PROGRESS`; 0/6 AC PASS.

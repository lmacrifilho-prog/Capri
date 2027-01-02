# M0013-R11 — revisão técnica de orçamento do WGC FramePool — 2027-01-02

## Escopo e estado

- Repositório: `lmacrifilho-prog/Capri`.
- Branch de trabalho: `mission/M0013-uia-read-only-inspection`.
- Branch/PR #42 permanecem Draft; `main` não foi alterada.
- Tipo de evidência: revisão de fonte e documentação pública; **não é validação de implementação nem teste ao vivo**.
- R11 permanece **OPEN**. Nenhuma dependência foi trocada e nenhum código de captura foi alterado por esta revisão.

## Achado no windows-capture 2.1.0

Na implementação `GraphicsCaptureApi`:

1. O FramePool inicial é criado com `item.Size()` antes de iniciar a sessão.
2. No evento `FrameArrived`, a implementação consulta `frame.ContentSize()`.
3. Quando o tamanho muda, descarta o frame atual e chama `frame_pool_recreate.Recreate(..., frame_content_size)`.
4. O callback da aplicação `on_frame_arrived` somente é chamado depois desse bloco.

Portanto, o limite aplicado pela Capri ao frame recebido é posterior à recriação interna. O preflight do HWND não elimina uma mudança de tamanho entre a consulta inicial e o evento, nem uma mudança posterior durante a captura.

Fonte inspecionada: [windows-capture 2.1.0 — graphics_capture_api.rs](https://docs.rs/crate/windows-capture/2.1.0/source/src/graphics_capture_api.rs), especialmente a criação inicial do pool e o handler `FrameArrived` (linhas aproximadas 835–952).

## Alternativa examinada: xcap 0.11.0

A implementação WGC de screenshot do xcap usa um ciclo manual:

- cria o pool com o tamanho atual em `CreateFreeThreaded`;
- compara `ContentSize` à dimensão da textura recebida;
- retorna `FrameRead::Resize` quando o conteúdo excede a textura;
- o ciclo externo define `size = content_size` e tenta novamente, criando outro pool.

Essa estrutura permite inserir uma verificação de limite antes da próxima criação do pool; porém, **xcap 0.11.0 não deve ser adotado sem alterações**: o fluxo examinado não verifica um teto antes de aceitar o novo tamanho, então a próxima iteração pode criar um pool maior. O caminho de janela também usa operações WinRT/D3D marcadas como `unsafe` internamente, e o código trata `SetIsCursorCaptureEnabled(false)` como best-effort, registrando a falha e prosseguindo. Este último comportamento não satisfaz a exigência Capri de opções obrigatórias e fail-closed.

Referências:
- [xcap 0.11.0 — wgc.rs](https://docs.rs/crate/xcap/0.11.0/source/src/windows/wgc.rs), em particular `read_frame`, `wgc_capture` e `capture_once` (linhas aproximadas 646–829, 878–888).
- [xcap 0.11.0 — wgc_video_recorder.rs](https://docs.rs/crate/xcap/0.11.0/source/src/windows/wgc_video_recorder.rs), criação do pool e política best-effort para cursor/borda (linhas aproximadas 338–414).
- [xcap 0.11.0 — Cargo.toml](https://docs.rs/crate/xcap/0.11.0/source/Cargo.toml): licença Apache-2.0, dependência Windows 0.101.0 e outras dependências multiplataforma. A árvore transitiva ainda exigiria a auditoria R9.
- [windows-rs 0.62.2 — IGraphicsCaptureItemInterop](https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/System/WinRT/Graphics/Capture/struct.IGraphicsCaptureItemInterop.html): `CreateForWindow` é declarado `unsafe`.
- [Microsoft Learn — Screen capture](https://learn.microsoft.com/en-us/windows/apps/develop/media-authoring-processing/screen-capture): a superfície do frame tem o tamanho definido na criação/recriação do pool; conteúdo maior é recortado e conteúdo menor deixa dados indefinidos fora de `ContentSize`.

Conclusão: xcap é uma referência útil para o ciclo manual, não uma solução pronta. O seu código atual também precisa de um guard pré-alocação e de uma política de captura obrigatória/sem fallback.

## Caminho técnico recomendado para R11

Preferir uma alteração mínima e isolada no backend WGC já utilizado, em vez de trocar a API de captura inteira por xcap:

1. Validar `GraphicsCaptureItem.Size()` **antes** da criação inicial do FramePool.
2. Validar todo `frame.ContentSize()` imediatamente após leitura e **antes** de qualquer `Recreate`.
3. Usar dimensões positivas, conversões verificadas e aritmética checked para calcular `width × height × 4` (BGRA8); comparar também cada dimensão aos limites máximos configurados.
4. Se exceder o limite: descartar o frame, parar e fechar a sessão/pool, retornar erro tipado e explícito (por exemplo, `CaptureFrameTooLarge`); não recriar, não redimensionar silenciosamente e não truncar sem uma decisão de produto.
5. Se estiver dentro do limite: recriar com a dimensão validada, mantendo o número de buffers limitado e constante (um buffer para captura de quadro único).
6. Preservar as opções de privacidade atuais, inclusive cursor desabilitado, sem degradar para best-effort; manter `UnsupportedOptionPolicy::Error` e o comportamento fail-closed.
7. Acrescentar testes puros para dimensões negativas/zero, limites exatos, overflow, bytes máximos e dimensões excedidas; acrescentar um teste de resize que demonstre que a função de criação/recriação não é chamada para dimensão rejeitada; executar smoke Windows 11 com resize acima e dentro do teto.
8. Documentar que o limite controla as dimensões e os bytes nominais solicitados ao FramePool. A API não expõe o overhead interno do driver/GPU; não alegar um teto físico exato para metadados/alinhamento internos do driver sem evidência adicional.

Uma implementação adequada pode exigir uma versão localmente corrigida e isolada do `windows-capture` (ou camada equivalente que permita interceptar a recriação antes da chamada WinRT). Qualquer mudança desse tipo deve preservar a origem/licença, auditoria de dependências e `#![forbid(unsafe_code)]` dos crates Capri first-party. Não introduzir blocos `unsafe` first-party.

## Gates ainda necessários

- R11 permanece OPEN até haver guard anterior à criação/recriação e prova por teste.
- R9 permanece OPEN: nenhuma auditoria completa de transitivas/SBOM/licenças/advisories/manutenção foi concluída nesta revisão.
- R7 permanece OPEN: o Cargo.lock autêntico gerado pelo Cargo ainda não está versionado e validado por CI `--locked`.
- R5 permanece mitigado em código; fixture viva de controle password continua pendente.
- AC-M0013-01..06 continuam sem promoção automática. A evidência agregada #2066/#2067 não substitui a revisão individual.

## Limites de governança

Esta revisão não autoriza substituir dependências, alterar baseline, criar código de produção, mudar permissões, promover a PR, mesclar ou publicar. A próxima alteração de dependência deverá ser isolada, revisada quanto à licença e à árvore transitiva e validada na CI; qualquer mudança de escopo ou decisão arquitetural deve seguir o processo de CR/ADR existente.

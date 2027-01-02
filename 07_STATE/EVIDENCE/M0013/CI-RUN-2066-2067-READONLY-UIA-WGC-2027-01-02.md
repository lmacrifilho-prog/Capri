# M0013 — CI #2066/#2067 e reconciliação de captura read-only — 2027-01-02

## Identidade e escopo

- Repositório oficial: `lmacrifilho-prog/Capri`.
- Branch: `mission/M0013-uia-read-only-inspection`.
- HEAD validado: `d9eb02b087f00cc87e6946ae8254b692e7a89b9b`.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2`, inalterada.
- PR #42: aberta, Draft, não mesclada; base `mission/M0013-computer-use-read-only-isolated` (`246057218530243df0738c1962e5cb8cd51e60cf`).
- Escopo: somente evidência e reconciliação de M0013. Nenhuma alteração a `main`, merge, publicação, permissões ou status Draft.

## CI atual — mesmo HEAD

- PR workflow #2067 / run `53309162611`, evento `pull_request`, HEAD exato acima: **SUCCESS 2/2**.
  - Windows x64 MSVC / Rust 1.100.1 — job `165092179681`: SUCCESS.
  - Windows 11 Enterprise desktop / native GUI smoke (host ARM64, target x64) — job `165092179244`: SUCCESS.
- Push workflow #2066 / run `53309155496`, mesmo HEAD: SUCCESS no job Windows x64; GUI skipped por desenho do evento `push`. O run #2067 é a evidência completa de PR 2/2.
- Etapas do job Windows 11, todas SUCCESS: instalação/toolchain e linker, check/fmt/Clippy/test/build, **isolated read-only UIA/WGC smoke and separate desktop screenshots**, upload do artefato, post-checkout.
- Etapas do job x64, todas SUCCESS: bootstrap Cargo.lock gerado pelo Cargo, upload do lock, preparação/upload da fonte UIA vendorizada, validação workspace e ciclo de janela nativa.

## Testes e observações ao vivo

### Windows x64 — Windows Server 2022

- `cargo check --workspace --all-targets --locked`, `cargo fmt --all -- --check`, Clippy com `-D warnings`, suíte de workspace e build Release: SUCCESS.
- Contagens observadas: Application 134, Desktop library 29, Desktop binary 2, Domain 47, Infrastructure 107 aprovados e 2 ignorados; integração do catálogo 1 aprovado.
- Guard arquitetural: direção Domain/Application/Infrastructure aprovada; GPUI restrito à composição Desktop; view sem I/O/rede/processos diretos; todos os crates Capri próprios com `forbid(unsafe_code)`; vendor UIA sem módulos públicos de input e 32 métodos de input/mutação/foco/eventos compilados fora.
- Smoke UIA vivo: alvo PID 3516, **19 elementos limitados**, sem invocar APIs de mouse, teclado, foco, Invoke, Select ou SetValue. Processo da fixture fechou com ExitCode 0.
- WGC não é executado neste runner não interativo; a matriz reserva o WGC real para o job Windows 11. Não inferir WGC x64 neste ambiente.

### Windows 11 Enterprise — host ARM64 / target x64

- Check, Rustfmt, Clippy `-D warnings`, testes workspace e Release build: SUCCESS.
- UIA vivo: **19 elementos limitados**; nenhuma API de mouse/teclado/foco/Invoke/Select/SetValue invocada.
- WGC vivo: **um único frame BGRA**, 1026 × 752, stride width × 4, **3.086.208 bytes**, dentro do orçamento configurado; teste 1/1 PASS e nenhum input/mutação.
- A observação UIA/WGC executou primeiro em processo dedicado, sem caminho de screenshot ou harness de navegação. O processo observador fechou com ExitCode 0.
- Screenshots, resize/DPI e navegação Tab/Enter ocorreram em processos Capri separados, posteriores ao observer. O runner não concedeu foreground activation; os screenshots foram capturados no HWND verificado via PrintWindow. Não afirmar ativação de foreground.
- Artefato Windows 11: `capri-windows11-desktop-53309162611`, ID `18470616136`, 640.228 bytes, retenção até 2027-01-09.

## Cargo.lock — R7 continua aberto

- O job x64 gerou o lockfile com Cargo e registrou SHA-256 `0a877e3117fa0c1281067745d756dd0fc3057b64feeb80ae45a033417829e267`; tamanho do arquivo: 169.346 bytes. Artefato #2067: ID `18469568966`.
- O mesmo hash já havia sido observado em diversos artefatos independentes, confirmando resolução reproduzível para a execução registrada.
- O `Cargo.lock` versionado na branch permanece no blob `83832c1fe15e560e3afb21d27687bde8863abc75`, 163.682 bytes; não inclui `uiautomation 0.25.2`/`uiautomation_derive 0.7.10` e continua fixando `windows-capture 1.5.0`.
- O workflow ainda gera um lock temporário antes de `--locked`. Portanto, sucesso de CI com lock temporário **não** prova reprodutibilidade a partir do lockfile versionado. Não editar versão/checksum manualmente. R7 só fecha após versionar saída autêntica do Cargo e executar CI `--locked` usando o lock versionado.

## Revisão de fonte — risco R11 confirmado, não resolvido

- A fonte publicada de `windows-capture 2.1.0`, módulo `src/graphics_capture_api.rs`, verifica `frame.ContentSize()`; ao detectar alteração, descarta o frame e chama `frame_pool_recreate.Recreate(..., frame_content_size)` antes de invocar `on_frame_arrived`.
- Assim, a validação de dimensões e orçamento dentro do callback Capri ocorre depois da possível recriação/alocação interna do FramePool. O preflight da janela protege apenas as dimensões iniciais; não constitui limite rígido para resize concorrente.
- Fonte consultada: https://docs.rs/crate/windows-capture/2.1.0/source/src/graphics_capture_api.rs (lógica de resize/recreate no evento FrameArrived).
- Consequência: **M0013-R11 permanece OPEN**. Não há teste nesta CI que demonstre limite rígido da alocação interna em resize. Não afirmar proteção completa contra esse cenário.
- A versão 2.1.0 declara dependências normais `parking_lot`, `rayon`, `thiserror`, `windows-collections`, `windows-core`, `windows-future`, `windows-reference` e `windows-time` na família 0.101.x; a auditoria completa de licença/transitivas/manutenção/advisories/SBOM ainda não foi concluída. R9 permanece OPEN. O registro público de segurança do crate não listava advisories para o crate no momento da consulta; isso não substitui auditoria das transitivas.
- Licença MIT e metadata/dependências: https://docs.rs/crate/windows-capture/2.1.0.

## Reconciliação dos critérios e estado de missão

- M0013 permanece **IN_PROGRESS**.
- AC-M0013-01..06: **0/6 PASS; 6/6 NOT_VERIFIED**. Os logs/artefatos acima constituem evidência técnica por SHA, mas ainda não foram revisados e promovidos individualmente nas fichas AC.
- R2 (isolamento do observer): evidência atual de mitigação; UIA/WGC em processo separado, sem input; screenshots/navegação em processos posteriores e distintos. Manter AC-01 NOT_VERIFIED até a revisão formal da ficha.
- R1 segue OPEN enquanto a validação de captura/compatibilidade e a integração funcional completa não forem reconciliadas por AC.
- R5: mitigado em código/testes unitários; fixture real de controle password ainda não comprovada.
- R6: guard arquitetural e CI atuais passaram; o vendor UIA contém unsafe COM herdado upstream isolado dentro de Infrastructure. Não afirmar ausência global de unsafe no repositório.
- R7 OPEN — lock versionado desatualizado.
- R9 OPEN — auditoria de dependências transitivas incompleta.
- R10 CLOSED — cópia BGRA row-by-row e testes tight/padded/truncated já passaram, além do WGC vivo.
- R11 OPEN — FramePool pode ser recriado com tamanho reportado antes do callback Capri.

## Próximos passos específicos

1. Resolver R7 com arquivo Cargo.lock gerado e validado por Cargo, sem edição manual; depois remover o bootstrap temporário somente se a CI `--locked` passar no lock versionado.
2. Completar R9: auditoria de dependências transitivas, licenças, manutenção, advisories e SBOM da árvore real.
3. Projetar uma solução para R11 que imponha limite antes da alocação/recriação interna, sem adicionar `unsafe` first-party nem operações de input. Se isso exigir fork/vendor com unsafe upstream adicional ou mudança de dependência crítica, registrar alternativa e pedir decisão antes.
4. Inspecionar os critérios AC-M0013-01..06 um por um; manter NOT_VERIFIED até evidência direta, incluindo fixture password real quando necessária.
5. Atualizar o contrato de observação/model integration gap sem introduzir efeito externo nem capacidade futura.

Nenhuma validação Cargo local foi executada nesta sessão; os resultados citados são exclusivamente CI remota e fonte pública consultada.

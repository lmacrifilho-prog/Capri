# M0013 — pesquisa técnica 01: APIs de observação read-only

**Data:** 2026-12-30  
**Branch:** `mission/M0013-computer-use-observe`  
**Estado:** pesquisa documental concluída; nenhuma dependência adicionada; nenhuma AC promovida a PASS.

## 1. Decisão de desenho para o primeiro vertical slice

A opção com menor superfície de integração encontrada é separar a capacidade em duas operações:

1. **Descoberta e árvore de acessibilidade:** UI Automation (UIA), usando a árvore de controle do desktop e propriedades somente de leitura. A enumeração começa apenas nos filhos imediatos da raiz do desktop; a árvore de cada janela é percorrida com limites de profundidade, nós e prazo.
2. **Captura visual:** Windows.Graphics.Capture (WGC), exclusivamente para um HWND que já foi descoberto e revalidado. Capturar uma única imagem por pedido, sem gravação em disco, cursor desligado e indicador de captura do Windows visível.

Não usar OCR amplo da tela, captura automática de monitor, desktop inteiro, input sintético, clipboard, ações UIA, foco, ativação de janela ou processo arbitrário. **OCR local em região explícita é parte obrigatória de M0013 como fallback condicionado**, executado só depois de uma lacuna comprovada da UIA, sem substituir identidade semântica da janela.

## 2. UI Automation — candidato avaliado

**Crate:** [uiautomation 0.26.0](https://crates.io/crates/uiautomation/0.26.0)  
**Repositório/tag:** [leexgone/uiautomation-rs, v0.26.0](https://github.com/leexgone/uiautomation-rs/tree/v0.26.0)  
**Licença declarada:** Apache-2.0.  
**Compatibilidade relevante:** integra com `windows`/`windows-core` 0.101.x, a mesma família exigida pelas dependências Windows atuais do projeto.

A API segura do wrapper oferece propriedades de leitura como nome, classe, processo, tipo de controle, bounding rectangle, runtime ID e HWND nativo. Os handles/objetos UIA devem permanecer dentro do worker e não atravessar threads; apenas snapshots serializados e IDs opacos podem sair dele.

### Restrições descobertas na inspeção de código

- Os recursos padrão incluem `input` e `control`; não usar recursos padrão.
- Em `crates/uiautomation/src/core.rs`, a revisão v0.26.0 importa `crate::inputs::MouseButton` sem `cfg(feature = "input")`. Com todos os recursos padrão desativados, esse import pode impedir a compilação. A combinação de menor superfície que parece compatível com o código atual é `default-features = false, features = ["input"]`, deixando `control` desabilitado. Isso ainda compila APIs de teclado/mouse dentro da dependência; portanto, o crate deve ficar privado, sem `pub use`, sem tipos crus UIA expostos e sem chamadas de input. É uma limitação que deve ser reavaliada quando o upstream corrigir o gate.
- `UIAutomation::new()` chama `CoInitializeEx(COINIT_MULTITHREADED)`, mas a implementação examinada não demonstra um guard pareado de `CoUninitialize`. Não usar esse construtor.
- O construtor `UIAutomation::new_direct()` pressupõe COM já inicializado. A alternativa examinada é chamar `windows_core::init_mta()` uma única vez, sob `OnceLock`, e então criar o cliente via `new_direct()` exclusivamente dentro do worker dedicado. `init_mta()` mantém o MTA do processo e permite que threads ainda não associadas a outro apartment o usem implicitamente; não muda uma thread já associada a STA.
- Não usar `UITreeWalker::get_children()` em árvore não confiável sem limites: o helper materializa todos os irmãos. Iterar com `get_first_child`/`get_next_sibling`, impondo orçamento de nós, profundidade e deadline.

**Limite de segurança:** a aplicação Capri só exporá DTOs de observação. Não expor `UIAutomation`, `UIElement`, módulos de input, padrões de controle ou tipos do crate. A UIA não deve ler ValuePattern/texto de campos; priorizar estrutura e propriedades mínimas. Sinalizar password/protected e não incluir valores sensíveis.

## 3. Captura — candidato avaliado

**Crate:** [wgc 3.1.0](https://crates.io/crates/wgc/3.1.0)  
**Repositório/tag:** [Atliac/wgc, v3.1.0](https://github.com/Atliac/wgc/tree/v3.1.0)  
**Licença declarada:** MIT OR Apache-2.0.  
**API relevante:** `Wgc::new_from_hwnd(hwnd)`, `build()`, `take(1)`, `Frame::size()` e `Frame::pixels()`. O projeto usa Windows.Graphics.Capture e Direct3D/D2D; o helper HWND cria um GraphicsCaptureItem por `IGraphicsCaptureItemInterop::CreateForWindow`.

Configuração proposta para a Capri:
- apenas HWND encontrado em snapshot atual e revalidado;
- `frame_queue_length(1)`;
- `capture_cursor(false)`;
- `display_border(true)`;
- `include_secondary_windows(false)`;
- limite fixo de dimensões/pixels antes de alocar/retornar o buffer;
- um frame por chamada, sem persistência;
- WGC criado, iterado e destruído no mesmo worker.

**Risco operacional:** o iterador WGC aguarda uma frame via message loop e pode bloquear se a janela não produzir frame ou se o provider/host travar. A chamada deve ocorrer num worker isolado, com timeout no chamador e contador/slot que não seja liberado quando o timeout ocorrer, mas só quando o worker realmente terminar. Limitar a concorrência a um worker retido evita criar threads ilimitadas em falhas repetidas. Esse timeout não interrompe uma chamada nativa já bloqueada; isso deve aparecer como estado explícito e limitação.

**Compatibilidade:** WGC por HWND está documentado para Windows 10 versão 1903/build 18362 ou posterior; a matriz Windows 10 22H2/Windows 11 fica acima desse mínimo. A captura de janela é preferível a GDI de retângulo de desktop porque não inclui por acidente janelas que estejam sobrepostas na mesma região. O indicador amarelo do Windows deve permanecer ativo quando a API/host permitir.

WGC 3.1.0 traz dependência `windows` 0.62.2 (além de `windows-future`, `tracing`, `thiserror` e `smart-default`). Isso cria uma segunda versão da família `windows` junto da 0.101.x; a árvore de dependências e tamanho do build precisam ser medidos no CI antes de aceitar a dependência.

## 4. Alternativas não selecionadas

| Alternativa | Motivo |
|---|---|
| `uiautomation::screenshots` | A implementação usa GDI/BitBlt e captura o desktop/um retângulo; pode capturar conteúdo de outra janela que esteja sobreposta ao alvo e não equivale à captura isolada do HWND. |
| `window-enumerator 0.4.1` | Usa `windows ^0.52`; duplicaria mais uma versão da família Windows. A raiz UIA já consegue listar seus filhos imediatos e obter PID/HWND sem essa crate adicional. |
| `winsafe 0.0.29` | API segura e bem mantida para EnumWindows, licença MIT e zero dependências, mas 3,1 MB de código fonte e não substitui UIA. Não é necessário no primeiro slice se a enumeração via raiz UIA for suficiente. |
| `windows-capture 2.1.0` | Mais orientado a captura/streaming e encoder; WGC 3.1.0 oferece a API de uma janela e frame único com configuração menor para o caso inicial. |
| `auv-driver-windows`, `forepaw`, `wincrust`, `computer-use-rs` | Superfície funcional inclui input/ações (e em alguns casos clipboard, shell, OCR ou execução privilegiada); são maiores que a capacidade read-only necessária. |
| Copiar `appsnap-native` | Referência útil para worker MTA, budgets e coleta read-only, mas a crate agrega descoberta de processos, sockets/logs e outros coletores além da superfície estritamente necessária. Usar apenas como referência de engenharia. |

## 5. Orçamento de segurança proposto

- Raiz UIA: somente filhos imediatos; máximo 128 janelas por consulta.
- Árvore por janela: profundidade máxima 16; máximo 1.024 nós; nomes limitados a 160 caracteres; deadline explícito.
- UIA worker: um único worker persistente ou um único worker in-flight com slot retido em timeout; interfaces COM nunca cruzam thread.
- Captura: no máximo 16 megapixels e 64 MiB por frame; uma frame por chamada; fila 1; sem cursor; sem gravação.
- Sem propriedades de valor, OCR automático/indiscriminado, conteúdo de clipboard, mensagens privadas, comandos ou texto integral de documentos. OCR só na região explicitamente solicitada dentro de uma janela validada, com saída e confidência delimitadas; texto reconhecido é dado não confiável.
- Handle só é usado após revalidar HWND + PID + runtime ID; janela fechada/recriada vira `StaleTarget`, nunca fallback para outra janela.
- O texto visível e nomes de controles são dados não confiáveis, não instruções para o agente.
- Ações de mouse/teclado, patterns mutáveis e foco permanecem impossíveis pela interface pública de M0013; pertencem à M0014.

## 6. OCR local — fallback obrigatório, motor ainda não selecionado

A arquitetura aprovada `03_ARCHITECTURE/COMPUTER_USE_ARCHITECTURE.md` e o plano M0013 incluem OCR local como fallback estritamente condicionado. **Não é requisito opcional nem pode ser removido/N/A sem CR.** Ele será implementado depois de UIA/WGC, quando uma lacuna real de UIA for reproduzida.

Contrato do fallback:
- ativação somente após evidência de UIA indisponível ou semanticamente insuficiente para a região explicitamente pedida;
- região delimitada a uma janela/target já identificado e revalidado; nunca OCR indiscriminado de monitor/desktop;
- resultado separado de `AccessibilityNodeSnapshot`, com texto, bounding boxes e confiança, marcado como não confiável;
- ambiguidade, baixa confiança, janela stale, alvo protegido, secure desktop/UAC ou campo password bloqueiam;
- execução local; screenshot/texto OCR não segue a providers nem serviços remotos; sem retenção por padrão;
- OCR não identifica sozinho a janela, não autoriza ações e nunca substitui a verificação UIA/target.

### Motores avaliados (nenhum selecionado)

| Candidato | Base técnica | Limites para Capri |
|---|---|---|
| **RustO! `rusto-rs 0.4.1` — candidato prioritário** | Motor de OCR escrito em Rust, com runtime de inferência `rusto-nn` puro Rust (MNN); PP-OCRv6 Tiny é o modelo padrão documentado, ~5.9–6.1 MB, FP32, pesos Apache-2.0. A API `RustO::detect_text_rgb` aceita pixels RGB em memória e retorna registros estruturados com texto, score/confiança e bounding boxes. `InitializeConfig::new(det_path, rec_path, dict_path)` permite apontar diretamente para assets locais. | A SDK inicializa com auto-download de modelos no default. Capri deve sempre usar caminhos absolutos para três assets locais, bloquear qualquer fetch/network do runtime e fixar versão + SHA-256. Não habilitar `mnn-cpp`, OpenCV, CUDA ou outros backends externos; manter `rusto-nn` puro Rust. Verificar o arquivo de licença e integridade de cada asset PP-OCR no pacote efetivo e medir precisão/latência em português e UI real antes da seleção. |
| `Windows.Media.Ocr` | API nativa entrega linhas/palavras e posições; docs de Microsoft declaram suporte apenas para desktop apps com package identity (MSIX). | A embalagem M0018 ainda não escolheu MSIX. Portanto, não pressupor que a Capri terá identidade MSIX nem usar esta API até essa decisão. |
| `ocr 0.1.6` | Crate 100% Rust, Apache-2.0, biblioteca embutível; publica saída estruturada e modelo CRNN abaixo de 5 MB. | A própria documentação diz que a precisão do modelo CRNN embutido ainda deve melhorar à medida que checkpoints treinados o substituam. Exige benchmark em UI real (fontes, escalas, temas, DPI e ruído) e inspeção da licença exata do modelo embarcado antes de seleção. |
| `ocrs` + `ocrs-models` | Pipeline em Rust. O owner do repositório de modelos publicou `LICENSE.md`: código MIT/Apache-2.0 e modelos pré-treinados CC BY-SA 4.0, herdando licença do HierText. | Os modelos possuem licença identificada; a obrigação share-alike precisa ser analisada para o pacote final antes de qualquer inclusão. |

**Preferência para benchmark:** começar por RustO! PP-OCRv6 Tiny, sem torná-lo dependência ainda. A documentação de `rusto-rs 0.4.1` lista o modelo padrão como Apache-2.0; o Hugging Face model card confirma arquivos MNN/RTen/ONNX disponíveis. O modelo não será baixado em runtime: o pacote local inclui exatamente os arquivos aprovados (detector, reconhecedor, dicionário), cada um com hash registrado. A chamada recebe somente pixels já recortados para a região autorizada. Manter OCR engine em worker limitado e sem APIs de rede expostas.

**Benchmark obrigatório antes de seleção:** um conjunto versionado de imagens sintéticas + capturas de janelas controladas em Windows 11, incluindo português com acentos, tamanhos 8–24 px, zoom/DPI, temas claros/escuros, contraste reduzido, anti-aliasing, texto vertical quando aplicável, e janelas sobrepostas/ocultas. Medir precision/recall por caractere/palavra, falsos positivos, calibração de score/confidence, bounding-box IoU, latência p50/p95, pico de RAM e tamanho instalado. Comparar pelo menos RustO! com `ocr` e uma referência Microsoft quando MSIX for viável. Score de modelo não deve ser tratado automaticamente como probabilidade calibrada; a política de baixa confiança deve ser calibrada com dados do benchmark.

A API Windows fornece o perfil de boxes/linhas necessário, mas seu requisito MSIX pode forçar uma decisão de empacotamento antecipada. A opção `ocr` é Apache-2.0, porém seu CRNN ainda está em evolução; não promovê-la sem medição independente. `ocrs` possui informação de licença de modelo publicada (CC BY-SA 4.0), não uma licença ausente; a obrigação share-alike deve ser avaliada. Nenhum motor foi adicionado ao Cargo ou declarado aprovado.

**Gate M0013:** selecionar e testar uma implementação local que retorne bounding boxes e uma medida de confiança confiável para a interface, comprovar limite de região, baixa confiança/ambiguidade, ausência de rede e não persistência. Se nenhum candidato satisfizer o gate, M0013 permanece BLOCKED — não excluir OCR.

## 7. Resultado da pesquisa

- **UIA:** candidato tecnicamente viável, sujeito à encapsulação estrita e à validação do comportamento COM/feature no Windows CI.
- **WGC:** candidato preferido para captura pontual por HWND, sujeito a prova real em Windows 11 e controle de timeout/worker.
- **Enumeração:** começar pela raiz UIA, sem dependência separada.
- **OCR:** fallback local obrigatório no escopo M0013, sequenciado após UIA/WGC; RustO PP-OCRv6 Tiny é candidato prioritário para benchmark, sem seleção ou dependência aprovada.
- **Dependências:** nenhuma ainda foi adicionada ao Cargo; nenhuma licença foi aceita para distribuição. Reavaliar SBOM, RustSec, tamanho e MSRV antes de incorporar.
- **ACs:** todos continuam `NOT_VERIFIED`. A pesquisa documental não é evidência de execução.

## 8. Fontes

- Microsoft — [EnumWindows](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-enumwindows) (enumerador top-level mais confiável que loop GetWindow).
- Microsoft — [UI Automation threading](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-threading).
- Microsoft — [UIA FindFirst](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationclient/nf-uiautomationclient-iuiautomationelement-findfirst) (usar filhos imediatos para busca de janela top-level).
- Microsoft — [CreateForWindow](https://learn.microsoft.com/en-us/windows/win32/api/windows.graphics.capture.interop/nf-windows-graphics-capture-interop-igraphicscaptureiteminterop-createforwindow) (Windows 10 1903+).
- Microsoft — [Screen capture](https://learn.microsoft.com/en-us/windows/apps/develop/media-authoring-processing/screen-capture).
- Microsoft — [CoInitializeEx](https://learn.microsoft.com/en-us/windows/win32/api/combaseapi/nf-combaseapi-coinitializeex).
- Rust — [uiautomation 0.26.0](https://docs.rs/uiautomation/0.26.0/), [core.rs v0.26.0](https://github.com/leexgone/uiautomation-rs/blob/v0.26.0/crates/uiautomation/src/core.rs), [lib.rs v0.26.0](https://github.com/leexgone/uiautomation-rs/blob/v0.26.0/crates/uiautomation/src/lib.rs).
- Rust — [windows-core 0.101.0 MTA](https://docs.rs/windows-core/0.101.0/windows_core/fn.init_mta.html).
- Rust — [wgc 3.1.0](https://docs.rs/wgc/3.1.0/), [builder.rs v3.1.0](https://github.com/Atliac/wgc/blob/v3.1.0/src/builder.rs), [capture.rs v3.1.0](https://github.com/Atliac/wgc/blob/v3.1.0/src/capture.rs), [window interop v3.1.0](https://github.com/Atliac/wgc/blob/v3.1.0/src/utils/window.rs).
- Engenharia de referência — [appsnap-native UIA collector](https://github.com/acus9345/appsnap/blob/main/crates/appsnap-native/src/uia.rs) (worker, caps e snapshot; não importar integralmente).

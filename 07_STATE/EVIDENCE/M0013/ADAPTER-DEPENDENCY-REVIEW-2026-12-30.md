# M0013 — revisão de dependências do adapter Windows

**Data:** 2026-12-30 (America/Sao_Paulo)  
**Decisão:** nenhuma dependência nativa de Computer Use será adicionada até que os pontos abaixo sejam verificados no Windows CI e sua superfície seja compatível com OBSERVE.

## 1. UI Automation

### `uiautomation`

- Versão consultada mais recente: `0.26.0`, Apache-2.0, edition 2024.
- A documentação declara `input` e `control` como features default; `control` habilita `pattern` e `input` adiciona APIs de teclado. O default precisa ser desativado, mas isso, sozinho, não prova ausência de API mutável.
- A inspeção do código fonte `0.26.0` mostra `UIAutomation::new()` chamando `CoInitializeEx(..., COINIT_MULTITHREADED)`; também expõe `UIElement::set_focus()` fora de qualquer feature gate de input. Portanto, a crate não é uma fronteira estrutural read-only, mesmo com defaults desativados.
- A versão `0.25.1` tem defaults equivalentes (`input` e `control`) e já foi publicada com `windows 0.62.2`, alinhado ao grafo existente; isso resolve alinhamento de bindings, não a exposição do método de foco.
- Decisão: não adicionar ainda. Antes de escolher, verificar API pública, versão, feature graph, política de timeout, ciclo de vida COM, licença e possibilidade de manter toda superfície mutável fora de `capri-infrastructure`.

Fontes: [uiautomation 0.26.0 features](https://docs.rs/crate/uiautomation/latest/features), [source core.rs](https://docs.rs/crate/uiautomation/latest/source/src/core.rs), [uiautomation 0.25.1 features](https://docs.rs/crate/uiautomation/0.25.1/features).

## 2. Captura de janela

### `wgc`

- Versão consultada: `3.1.0`, license `MIT OR Apache-2.0`, edition 2024.
- API documentada tem `Wgc::new_from_hwnd`, configuração `PixelFormat::BGRA8` e entrega dos pixels por `frame.pixels()`.
- Dependências incluem `windows 0.62.2` e `windows-future 0.3.2`; essas versões já aparecem no `Cargo.lock` desta base, mas a presença prévia não substitui a revisão do feature graph e do SBOM após inclusão.
- Decisão: candidato preferencial para prova de captura, condicionado a teste Windows 10/11 e validação da propriedade do `HWND`, lifecycle da sessão e liberação dos frames. Não assumir que o wrapper resolve seleção de target ou revalidação.

Fontes: [wgc 3.1.0 API](https://docs.rs/wgc/latest/wgc/), [manifesto e dependências](https://docs.rs/crate/wgc/latest/source/Cargo.toml), [changelog 3.1.0](https://docs.rs/crate/wgc/latest/source/CHANGELOG.md).

## 3. Worker COM / MTA

Microsoft orienta que, ao inspecionar o desktop incluindo a própria UI do cliente, as chamadas de UI Automation ocorram em thread separada, sem janelas próprias, inicializada como COM MTA por `CoInitializeEx(COINIT_MULTITHREADED)`. Isso evita chamadas no thread de renderização e problemas de afinidade de apartment.

Implicações obrigatórias para o adapter:

1. Um worker MTA de longa duração, com ownership explícito de UIAutomation, UIElement e UITreeWalker.
2. Nenhum objeto COM, interface pointer ou HWND cru cruza a fronteira para Domain, Application ou GPUI; somente snapshots e IDs opacos.
3. Fila limitada e no máximo uma chamada UIA ativa por worker; nunca criar threads sem limite para contornar uma chamada travada.
4. Timeout sem confirmação de conclusão produz `TIMED_OUT`/`UNKNOWN`, marca o worker como indisponível e não dispara retry cego.
5. Revalidar HWND/PID/start-time no instante de cada observação. PID sozinho não é identidade estável.
6. Shutdown e `CoUninitialize` precisam ser verificados no ciclo de vida efetivo da implementação, sem depender de comportamento não documentado de crate.

Fonte oficial: [Microsoft — Understanding Threading Issues](https://learn.microsoft.com/windows/win32/winauto/uiauto-threading).

## 4. Gap de OCR local

A arquitetura aprovada para Computer Use define OCR local como fallback apenas quando UIA estiver ausente ou materialmente incompleta para uma janela/região explicitamente solicitada. OCR deve permanecer local, limitado ao target, não confiável, sem egress e sem retenção por padrão. Nenhuma crate de OCR foi selecionada nesta revisão; não adicionar um engine/modelo antes de auditar licenças, tamanho, distribuição, desempenho, precisão e tratamento de regiões sensíveis. OCR isolado jamais transforma texto reconhecido em identidade ou autorização.

## 5. Estado da decisão

- Nenhuma dependência adicionada neste incremento.
- `Cargo.lock` permanece inalterado.
- M0013-R1 permanece `OPEN` até existir adapter Windows real validado.
- Nenhum critério de aceitação M0013 passa por esta revisão documental.
- A próxima etapa é concluir CI do contrato inicial; depois implementar e testar o adapter em etapas independentes.

**Fontes principais:** Microsoft Learn UIA threading; crates.io/docs.rs de `uiautomation`, `wgc` e `win-desktop-utils`, consultados em 2026-12-30.
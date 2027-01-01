# M0013 — Pesquisa de dependências para UIA read-only e captura — 2027-01-01

## Escopo e estado

Pesquisa documental preliminar para preparar a implementação de UI Automation e captura transitória de janela em M0013. Não altera o contrato da missão, não aprova dependência e não constitui evidência de aceitação.

- Repositório: `lmacrifilho-prog/Capri`.
- Branch: `mission/M0013-computer-use-read-only-independent-base`.
- Código submetido à CI #1958: `b6ef5c0fac175338e9929bf4e6441afaa3875714`.
- HEAD documental consultado: `31e06efcc97c14e0556028f8ccdfe1ac383f6334`.
- `main`: `4940282a88f95b113654cf379df26d96cdd484f2` (inalterada).
- CI #1958 permanece `in_progress`; nenhum resultado foi inferido desta pesquisa.
- Nenhuma dependência foi adicionada. Nenhum comando Cargo foi executado localmente.

## 1. UI Automation

Candidato avaliado: `uiautomation = 0.26.0`.

Fontes consultadas:
- [Manifesto 0.26.0](https://docs.rs/crate/uiautomation/0.26.0/source/Cargo.toml.orig)
- [UIAutomation API](https://docs.rs/uiautomation/0.26.0/uiautomation/core/struct.UIAutomation.html)
- [core.rs — leitura de propriedades e árvore](https://docs.rs/crate/uiautomation/0.26.0/source/src/core.rs)

Observações verificadas:
- Licença declarada: Apache-2.0; edição Rust 2024.
- Features padrão incluem `input` e `control`; `control` inclui `pattern`. Para avaliar o crate no modo OBSERVE, a configuração candidata é `default-features = false`, sem ativar `input`, `control`, `pattern`, `dialog` ou `clipboard`.
- A API documentada oferece leitura de nome, AutomationId, ControlType, bounding rectangle, IsPassword e navegação pela árvore com TreeWalker.
- `UIAutomation::new()` inicializa COM; como o adapter já inicializa COM MTA no worker, o caminho a avaliar é `UIAutomation::new_direct()` dentro desse mesmo worker.
- A documentação marca `UIAutomation` como `!Send` e `!Sync`. Objetos COM/UIA devem ser criados, usados e descartados no worker MTA; nunca atravessam os canais para Application.
- Limite de segurança importante: `UIElement` ainda expõe `set_focus()` no módulo core, independentemente das features de entrada. Portanto, `default-features = false` reduz superfície, mas não torna o crate inteiro intrinsicamente read-only. O tipo e a dependência devem permanecer privados no adapter; somente snapshots sanitizados atravessam a fronteira. Não chamar nem exportar foco, padrões de ação ou qualquer método mutável.
- A leitura de `IsPassword` deve preceder a leitura do nome; se verdadeiro, não solicitar nem transportar o nome. Aplicar limites de elementos/profundidade antes de criar os DTOs e tratar elemento stale/provider indisponível como falha explícita.

Decisão: candidato para um protótipo controlado, ainda não aprovado para integração. Exigir revisão da superfície pública realmente usada, Cargo.lock com versão exata e testes Windows que demonstrem leitura e ausência de input/side effects.

## 2. Captura de janela

Candidato avaliado: `wgc = 3.1.0`.

Fontes consultadas:
- [Documentação WGC](https://docs.rs/wgc/3.1.0/wgc/)
- [API Wgc](https://docs.rs/wgc/3.1.0/wgc/capture/struct.Wgc.html)
- [Manifesto 3.1.0](https://docs.rs/crate/wgc/3.1.0/source/Cargo.toml.orig)

Observações verificadas:
- Licença declarada: MIT OR Apache-2.0; wrapper de alto nível para Windows.Graphics.Capture.
- Possui `Wgc::new_from_hwnd(HWND)`; permite selecionar a janela já identificada, sem abrir picker interativo.
- A API documenta `PixelFormat::BGRA8` e entrega pixels em `Vec<u8>`, compatível em princípio com o contrato de frame BGRA existente.
- `Wgc` é `!Send` e `!Sync`; manter a sessão no worker dedicado e não transportar objetos de captura para Application.
- O iterador de frames é bloqueante até haver frame ou erro. Um timeout no chamador não interrompe diretamente `next()`; se o protótipo usar esse caminho, deve preservar o comportamento terminal fail-closed já definido para worker que ultrapassa o prazo, sem criar worker substituto ou retry automático.
- O manifesto de documentação lista x86_64 como target padrão/documentado; não foi verificada compilação nativa ARM64. O pipeline atual compila target x64 também no host Windows 11 ARM64, o que não substitui prova de target ARM64 nativo.
- A API usa HWND do crate `windows`; qualquer conversão a partir de WinSafe deve acontecer dentro do worker e ser validada contra o HWND privado ainda vigente.

Decisão: candidato técnico para prova de conceito no worker MTA, sujeito a verificar primeiro-frame, janela minimizada/fechada, timeout, limpeza de sessão, bounded queue e limite de bytes. Não adicionar ao workspace antes de executar esses testes em Windows.

## 3. Alternativa GDI descartada para este fluxo

Candidato consultado: `gdi-capture = 0.1.0`.

Fonte: [Documentação gdi-capture](https://docs.rs/gdi-capture/0.1.0/gdi_capture/).

- `CaptureSurface::print_window` é explicitamente `unsafe`; não é compatível com o uso direto pelo crate Capri sob `#![forbid(unsafe_code)]`.
- A documentação alerta que conteúdo renderizado por GPU pode faltar em `print_window`.
- `copy_desktop` requer sessão interativa desbloqueada e captura região da área de trabalho, não apenas o HWND-alvo.

Decisão: não usar essa API como implementação do contrato de captura por janela.

## 4. Próxima implementação permitida após CI

1. Confirmar o resultado final da CI #1958 antes de qualquer alteração de código na branch.
2. Se o gate x64 terminar SUCCESS, abrir somente a Draft PR prevista no handoff para disparar o job Windows 11 GUI; não fazer merge.
3. Em seguida, implementar uma fatia UIA read-only no worker existente, com dependência privada e features minimizadas. Não exportar `UIAutomation`, `UIElement`, HWND ou padrões ao Application.
4. Testar explicitamente password redaction, stale target, provider failure, limites de árvore, timeout e cancelamento. Verificar estaticamente que não existem chamadas de foco, teclado, mouse, Invoke, Select ou SetValue.
5. Só então construir a fatia de captura transitória; manter bounded frame queue, limite de bytes, BGRA, zeroização no descarte e falha explícita. Verificar bloqueio do iterador WGC e confinamento de thread.
6. Não alterar nenhum AC para PASS com base apenas em documentação, build, mocks ou teste de dependência. Atualizar evidência por AC com ambiente, comando, exit code e resultado real.

## Resultado

Pesquisa concluída como insumo técnico; nenhuma dependência escolhida, adicionada ou testada em runtime. M0013 permanece `IN_PROGRESS`, 0/6 AC PASS e 6/6 `NOT_VERIFIED`. R-007 permanece OPEN. Nenhuma alteração em `main`, nenhuma PR criada e nenhum merge executado.


## Revisão de versão concreta — UI Automation 0.25.1 — 2027-01-01

Esta revisão complementa a avaliação preliminar de 0.26.0 acima. Foi feita contra a branch de correção da M0013; nenhuma dependência foi adicionada.

### Compatibilidade do grafo

- Versão candidata exata: `uiautomation = 0.25.1`, licença declarada Apache-2.0. Fontes: [página versionada 0.25.1](https://docs.rs/crate/uiautomation/0.25.1), [API versionada](https://docs.rs/uiautomation/0.25.1/uiautomation/core/struct.UIAutomation.html), [features](https://docs.rs/crate/uiautomation/0.25.1/features).
- O grafo dessa versão usa `windows 0.62.2` e `windows-core 0.62.2`, versões que já aparecem no Cargo.lock da Capri. A versão 0.26.0 não deve ser escolhida neste momento: seu lockfile de documentação resolve `windows 0.101.0`/ `windows-core 0.101.0`, criando uma segunda geração de bindings Windows.
- O Cargo.lock atual da branch inspecionada não contém `chrono`, `uiautomation` ou `uiautomation_derive`; já contém `syn 3.0.10`. A versão 0.25.1 tem dependência normal de `chrono` e `uiautomation_derive`; portanto haverá novos pacotes a resolver mesmo mantendo Windows bindings na versão atual. Não editar Cargo.lock manualmente: gerar pelo Cargo e validar com `--locked` no pipeline antes de aceitar a dependência.
- Configuração candidata, se aprovada: `default-features = false`; não habilitar `input`, `control`, `pattern`, `dialog`, `clipboard` ou `screenshot`. Na versão 0.25.1, os recursos padrão são `input` e `control`; `control` também ativa `pattern`.

### APIs versionadas verificadas

- `UIAutomation::new_direct()` cria a instância sem reinicializar COM; exige COM já inicializado no thread. `element_from_handle` converte o HWND alvo em elemento UIA; `get_control_view_walker` obtém um walker da Control View.
- `UIElement` disponibiliza getters para nome, AutomationId, tipo de controle localizado, IsPassword, bounding rectangle e IsOffscreen. A leitura de IsPassword tem de ocorrer antes de obter nome; para password, omitir nome e AutomationId do DTO.
- `UITreeWalker::get_first_child` e `get_next_sibling` retornam `Result<UIElement>`, não `Option`. O wrapper cria UIElement a partir do ponteiro COM retornado. A implementação precisa distinguir interface nula (fim da lista) de falha do provider/stale; não usar `get_children()` sem limite porque materializa todos os filhos antes de impor o hard cap.
- `UIAutomation`, `UIElement` e `UITreeWalker` são `!Send`/ `!Sync`. Isso é compatível com confinamento integral ao worker MTA já existente; nenhum objeto COM pode atravessar os canais para Application.
- A API 0.25.1 lista métodos mutáveis em UIElement. Em particular, o código-fonte versionado mantém `set_focus()` sem feature gate. Desativar os recursos default reduz a superfície (teclado/patterns), mas não torna a dependência intrinsecamente read-only.

### Fronteira exigida para eventual protótipo

- Confinar a dependência em submódulo privado do adapter Windows; não expor `UIAutomation`, `UIElement`, `UITreeWalker`, handles ou interfaces COM fora dele.
- Envolver elementos e walker em wrappers privados de leitura, sem `Deref`, sem conversões públicas e sem reexportar os tipos da crate. Application continua a ver somente WindowInspection/snapshots sanitizados.
- Implementar percurso iterativo, bounded por `max_elements` e `max_depth`, com deadline/cancelamento consultados entre chamadas COM. Falha de provider, interface inválida ou excesso de limites deve retornar erro explícito e descartar o snapshot parcial.
- Acrescentar teste estático no módulo privado que proíba chamadas de foco, teclado, mouse, menu contextual e padrões mutáveis; acrescentar teste Windows real do fluxo de leitura. Não considerar teste de fake/mock como prova end-to-end de ausência de input.

### Decisão atual

**Candidato condicionado, não aprovado para integração ainda.** A versão 0.25.1 tem melhor compatibilidade com o grafo atual do que 0.26.0, mas a superfície ainda inclui foco e a atualização do lockfile requer resolução Cargo real. Nenhum código UIA, dependência ou alteração no Cargo.lock foi aplicado nesta etapa. M0013 segue 0/6 AC PASS e 6/6 NOT_VERIFIED.

### Referências técnicas

- [UIAutomation 0.25.1 — new_direct / element_from_handle / Control View](https://docs.rs/uiautomation/0.25.1/uiautomation/core/struct.UIAutomation.html)
- [UIElement 0.25.1 — propriedades e set_focus](https://docs.rs/uiautomation/0.25.1/uiautomation/core/struct.UIElement.html)
- [UIElement 0.25.1 — código-fonte, set_focus](https://docs.rs/uiautomation/0.25.1/src/uiautomation/core.rs.html)
- [UITreeWalker 0.25.1](https://docs.rs/uiautomation/0.25.1/uiautomation/core/struct.UITreeWalker.html)
- [Features 0.25.1](https://docs.rs/crate/uiautomation/0.25.1/features)
- [Lockfile de referência com windows 0.62.2](https://docs.rs/crate/uiautomation/0.25.1/source/Cargo.lock)

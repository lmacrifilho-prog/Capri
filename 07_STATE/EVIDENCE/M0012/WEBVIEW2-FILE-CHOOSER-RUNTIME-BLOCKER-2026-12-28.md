# M0012 — diagnóstico do bloqueio do seletor de arquivos WebView2

Data: 2026-12-28 (BRT)
Branch: `integration/M0012-browser-supply-chain`
PR: https://github.com/lmacrifilho-prog/Capri/pull/32
HEAD examinado: `c824fc218de9559fc01488f39286efad427ec3da`

## Resultado reproduzível

CI #1714 — run https://github.com/lmacrifilho-prog/Capri/actions/runs/52326132352

- Windows x64 MSVC / Rust 1.100.1: SUCCESS.
- RustSec audit + quatro SBOMs CycloneDX 1.6: SUCCESS.
- Diagnóstico do feature graph: SUCCESS (run #13 / 52326132298).
- Windows 11 Enterprise desktop / GUI smoke: FAILURE deliberado no gate de cancelamento do seletor.
- Runtime Evergreen instalado e verificado: Microsoft WebView2 `159.0.4402.78`.
- Artefato GUI: https://github.com/lmacrifilho-prog/Capri/actions/runs/52326132352/artifacts/18064161303

O artefato contém:
```
.file-chooser-trigger.txt: triggered=true
.file-chooser-event.txt:
  opened=true
  parameters={"backendNodeId":1,"frameId":"...","mode":"selectSingle"}
.file-chooser-policy.txt: enabled=false
```

A prova sintética alcançou o evento legado do renderer. O evento tem `backendNodeId`, não contém `type`, e não contém `requestId`. Isso não comprova a interceptação no browser process. A política manteve `enabled=false`, a navegação não foi iniciada e o smoke terminou com falha; o processo foi limpo pelo harness.

## Interpretação do protocolo

O contrato CDP atual para `Page.setInterceptFileChooserDialog` define `mode: "cancel"` para interceptar no browser process e cobrir tanto `<input type="file">` quanto File System Access pickers. Nesse modo, `Page.fileChooserOpened` omite `backendNodeId`, inclui `type` (`openFile`, `saveFile` ou `directory`) e omite `requestId`.

Referências:
- https://chromedevtools.github.io/devtools-protocol/tot/Page/#method-setInterceptFileChooserDialog
- https://pkg.go.dev/github.com/chromedp/cdproto/page — a API tipada registra o parâmetro `mode` como adicionado em cdproto v0.161.4.
- https://learn.microsoft.com/en-us/microsoft-edge/devtools/protocol — a documentação Microsoft explica que a superfície de protocolo disponível depende da versão do Edge.

A versão WebView2 observada, `159.0.4402.78`, era a versão mais recente do canal Stable em 21/12/2026, conforme as notas oficiais do Edge e o Microsoft Update Catalog. A referência `cdproto v0.161.4` é uma versão de bindings Go, não uma versão do Chromium/WebView2; não há relação de versão direta demonstrada. Portanto, não se deve concluir que o runtime 159 é antigo ou que a diferença é causada apenas pela versão.

O fato comprovado é mais específico: o evento observado corresponde ao contrato renderer/legado. O CDP atual documenta que o modo `cancel` browser-process deve omitir `backendNodeId`, incluir `type` e omitir `requestId`. A causa da divergência ainda está sob investigação.

A próxima CI acrescenta um handshake de capacidade seguro: envia `Page.setInterceptFileChooserDialog` com `enabled=false` e um valor `mode` deliberadamente inválido. O runtime só será considerado conhecedor do parâmetro se devolver o erro CDP `InvalidParams` / `-32602` com a mensagem `Invalid mode`. Um runtime que silenciosamente ignore o campo será rejeitado antes de qualquer interceptação. Somente depois desse handshake o teste envia `mode: "cancel"` e exige o evento moderno.

## Decisão de segurança

- Manter fail-closed: sem prova browser-process, não navegar.
- Não aceitar o evento legado como equivalente.
- Não remover a asserção de `backendNodeId`/ `type`/ `requestId`.
- Não substituir o controle por JavaScript injection ou browser flags sem uma análise de cobertura e uma prova de segurança específica.
- Reexecutar o smoke com runtime que exponha o contrato de browser-process e confirmar o evento de cancelamento.
- Se a versão Evergreen estável ainda não suportar o contrato, registrar o Browser como bloqueado por pré-requisito externo; não declarar FR-014 concluído.

## Estado

- O controle de file chooser permanece NOT_VERIFIED / BLOCKED.
- O Browser não recebe PASS de isolamento completo.
- A CI #1714 não é verde global: dois jobs passaram e o job GUI falhou no gate de segurança.
- PR #32 permanece Draft e aberta; nenhum merge foi realizado; `main` permanece intocada.


## Correção de interpretação — runtime Stable 159 (2026-12-28)

- A CI #1714 instalou `159.0.4402.78`, que era a versão Stable mais recente publicada em 21/12/2026; ver Microsoft Edge Stable release notes e Update Catalog.
- `cdproto v0.161.4` é a versão do binding Go, não a versão do Edge/Chromium. A comparação numérica anterior não demonstrava incompatibilidade e fica expressamente retirada.
- O evento legado continua sendo evidência suficiente para negar cobertura do Browser no smoke #1714; a explicação causal da ausência de `mode` permanece NÃO VERIFICADA.
- O commit `706995e55b131bb4ad3a84fe5087ec17671775df` adiciona handshake de capacidade que testa a rejeição do modo inválido com `enabled=false`, antes de ativar o modo cancel. A validação depende da CI Windows no HEAD que inclui este teste.


## CI #1741 — prova mais recente do Runtime Stable 159 (2026-12-28)

Run: https://github.com/lmacrifilho-prog/Capri/actions/runs/52352022681  
HEAD: `796b0715772c07461497fe0cd7f623f937e1fb29`; GUI job `161922001642` — FAILURE no gate file chooser.

O Runtime Evergreen `159.0.4402.78` foi verificado. O Browser isolado abriu e o probe sintético executou (`triggered=true`). A chamada válida `Page.setInterceptFileChooserDialog` com `enabled=true, mode=cancel` não retornou erro, mas o evento observado foi:
```text
opened=true
parameters={"backendNodeId":1,"frameId":"D4F1729E25F071F8063A5D3A292FAF40","mode":"selectSingle"}
```
O marker de policy permaneceu `enabled=false`. O evento tem `backendNodeId`, não tem `type` e não tem `requestId`; não satisfaz a prova browser-process. O harness falhou em `scripts/dev/test-window-lifecycle.ps1:542`, encerrou o processo e não iniciou navegação.

Artifact GUI: https://github.com/lmacrifilho-prog/Capri/actions/runs/52352022681/artifacts/18073453703; SHA-256 `65d4d3956d5972544bf81c6cab2e29f3a1dd242f37cec2e870e3edafdd0b0d84`.

Sucesso do comando CDP não comprova que o Runtime aplicou o modo browser-process. A causa da divergência ainda não está identificada; não atribuir automaticamente à versão. `FileReadWrite` se relaciona ao acesso após seleção no File System Access API; não substitui bloqueio do seletor nativo. Manter enabled=false e bloquear navegação sem evento moderno. R6 continua OPEN/BLOCKED; FR-014 Browser não recebe PASS.


## Revalidação multiplataforma de runtimes WebView2 — 2026-12-28 (HEAD integrado 139d34e)

A sequência isolada testou versões sucessivas do Runtime, sem alterar o branch integrado:

| Canal/runtime | Execução | Resultado observado |
|---|---|---|
| Evergreen Stable 159.0.4402.78 | [CI #1742](https://github.com/lmacrifilho-prog/Capri/actions/runs/52358759883) e [CI #52367131459](https://github.com/lmacrifilho-prog/Capri/actions/runs/52367131459) | Evento renderer/legado: `backendNodeId` presente, `type` ausente; política false. |
| Beta 160.0.4443.35 | [CI #52359689173](https://github.com/lmacrifilho-prog/Capri/actions/runs/52359689173), [artefato #18077622280](https://github.com/lmacrifilho-prog/Capri/actions/runs/52359689173/artifacts/18077622280) | Mesmo evento legado; runtime x64 e build passaram. |
| Dev 161.0.4465.0 | [CI #52365912504](https://github.com/lmacrifilho-prog/Capri/actions/runs/52365912504), [artefato #18078599073](https://github.com/lmacrifilho-prog/Capri/actions/runs/52365912504/artifacts/18078599073) | Mesmo evento legado; build, testes e runtime x64 passaram. |
| Canary 162.0.4482.0 | [CI #52368969858](https://github.com/lmacrifilho-prog/Capri/actions/runs/52368969858), [artefato #18080094059](https://github.com/lmacrifilho-prog/Capri/actions/runs/52368969858/artifacts/18080094059) | Mesmo evento legado em runner Windows x64 nativo; runtime e build passaram. |

Na captura Canary 162, a prova guardada no artefato é:

```text
opened=true
parameters={"backendNodeId":2,"frameId":"AC91BEBAEBBF66BBD9470A1F95E4B2CF","mode":"selectSingle"}
enabled=false
triggered=true
```

Os outros três canais também apresentaram `backendNodeId` e ausência de `type`; em todos, a asserção manteve `enabled=false` e o harness não iniciou navegação para a URL solicitada. Isso demonstra que simplesmente avançar de runtime 159 para Beta 160, Dev 161 ou Canary 162 não resolveu o gate.

## Diagnóstico adicional do parâmetro mode — ainda não concluído

O código integrado HEAD `139d34e` continua enviando `enabled=true, mode=cancel` e validando o evento real. Ele **não** contém handshake de parâmetro.

Uma tentativa anterior de handshake no commit `706995e55b131bb4ad3a84fe5087ec17671775df` não chegou ao runtime: a CI #52339700502 falhou na compilação por erros de ownership `E0505` e `E0382`. As alterações seguintes resolveram/reverteram essa tentativa; ela não constitui evidência de suporte ou rejeição de `mode`.

A nova investigação está isolada em `research/M0012-webview2-mode-handshake`:
- commit de implementação `7002831cf71dd42c42f8c0578c6d43697af2e33f`, seguido de correção de ownership `550949224594ba1dd7eeb4d1258d937e6ac525b8` e formatação `6ecdc7eaf30f91b9c185d212d17e01d1bfd6a8fd`;
- baseline `Page.setInterceptFileChooserDialog {"enabled":false}`, que deve retornar sucesso;
- segundo comando idêntico, alterando apenas o enum `mode` para valor deliberadamente inválido;
- handshake aceito somente diante de `E_INVALIDARG` (ou envelope CDP `InvalidParams/-32602` com mensagem de modo inválido);
- após prova do parâmetro, chamada legítima `mode=cancel` e probe real; evento browser-process continua obrigatório para liberar navegação.

A primeira CI com a nova implementação, #52372920295, passou instalação do Canary e configuração MSVC, mas parou em `cargo fmt --check`; nenhum compilador nem probe foi executado. O rustfmt foi aplicado e a CI [#52373501371](https://github.com/lmacrifilho-prog/Capri/actions/runs/52373501371) está em andamento a partir do commit `6ecdc7e`. Nenhum resultado de handshake ou seletor está disponível neste registro. A branch de pesquisa não foi promovida à integração.

A API WebView2 Win32 documenta que a rejeição de parâmetros retorna `E_INVALIDARG` e disponibiliza o objeto JSON de erro no callback; a abstração Rust `windows-webview` usada pelo Capri preserva o HRESULT, mas descarta o JSON quando o HRESULT é erro. Por isso o experimento usa um baseline com o mesmo método e JSON válido e muda somente o campo `mode`, sem atribuir a qualquer `E_INVALIDARG` isolado a semântica de modo. Referência: https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2?view=webview2-1.0.4438.0

## Limite de cobertura

O probe sintético executado até agora usa `input[type=file]`. Não há evidência para `showOpenFilePicker`, `showSaveFilePicker` ou `showDirectoryPicker` individualmente. Mesmo que o handshake e o evento de `openFile` passem, não declarar cobertura completa de File System Access sem probes em contexto seguro e gesto de usuário para cada tipo.

## Estado atualizado

- R6 Browser: OPEN/BLOCKED; quatro versões reproduziram evento legado.
- Canary 162: teste sem handshake falhou no gate; novo ensaio com handshake ainda está em CI.
- Política: `enabled=false` significa não navegar; nenhum gate foi afrouxado.
- PR #32: Draft/OPEN; nenhuma mudança integrada de runtime preview.
- `main`: inalterada.


## CI Canary 162 — validação direta do evento browser-process (2026-12-28)

Run: https://github.com/lmacrifilho-prog/Capri/actions/runs/52383561174  
Commit experimental: `6426ced30758ae7819e60ce1625ca05a8f3cc01d`. Runtime: Microsoft Edge Canary / WebView2 Preview x64 `162.0.4482.0`, assinatura Microsoft validada.

A validação removeu o handshake com enum inválido e executou diretamente o fluxo correto: `Page.enable`; `Page.setInterceptFileChooserDialog({"enabled":true,"mode":"cancel"})`; probe HTML sintético `input[type=file]`. Build, rustfmt, Clippy e testes do workspace passaram. Marcadores registraram:

```text
page-enable=accepted
mode-cancel=accepted
probe=triggered
opened=true
parameters={"backendNodeId":2,"frameId":"AFDE141D3B49CC34A54A4E2FADD611CA","mode":"selectSingle"}
enabled=false
triggered=true
```

O evento ainda é legado: `backendNodeId` presente, `type` ausente. O evento moderno browser-process exigido deve incluir `type=openFile` e omitir `backendNodeId` e `requestId` no modo cancel. O comando ter sido aceito não prova que o Runtime aplicou a opção. O harness falhou de forma deliberada em `scripts/dev/test-window-lifecycle.ps1:542`; nenhuma navegação para a URL de destino ocorreu. O proxy registrou apenas `config.edge.skype.com:443`.

Artefato: https://github.com/lmacrifilho-prog/Capri/actions/runs/52383561174/artifacts/18087646814  
SHA-256: `d5be5e57113d369c1b1c43d6d2b1a4197f7d9a97b1ab5b245aa9d3acfd12f44c`.

**Resultado:** R6 permanece OPEN/BLOCKED, inclusive no Canary 162. A branch permaneceu experimental; não foi integrada. Não relaxar o teste nem habilitar navegação. FSA ainda requer três probes individuais após prova do browser-process.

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

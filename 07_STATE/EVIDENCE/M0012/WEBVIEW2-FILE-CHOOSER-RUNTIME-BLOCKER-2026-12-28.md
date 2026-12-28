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

A versão WebView2 observada é 159.0.4402.78, enquanto a geração de bindings consultada registra `mode` apenas em v0.161.4. Isso é evidência forte de incompatibilidade de versão, mas a versão do runtime por si só não substitui uma leitura direta do schema CDP exposto pelo runtime. A confirmação definitiva deverá ser feita quando houver runtime WebView2 com suporte efetivo e o evento real satisfizer o contrato.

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

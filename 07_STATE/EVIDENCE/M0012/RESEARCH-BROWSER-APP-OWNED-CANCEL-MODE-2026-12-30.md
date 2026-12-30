# Evidência de pesquisa — modo browser-process pertencente à sessão Capri

**Data:** 2026-12-30  
**Classificação:** `PASS` restrito de diagnóstico — não é AC formal nem liberação para produção.  
**Critério de pesquisa:** `BROWSER-DIAG-01` — a sessão WebView2 criada pela aplicação Capri ativa o modo browser-process `Page.setInterceptFileChooserDialog(mode=cancel)` e mantém a exclusividade desse modo no mesmo target.

## Resultado

**PASS — ativação e exclusividade do modo da sessão da aplicação comprovadas em dois ambientes Canary 162.**

A validação mostra que:

1. O código da aplicação chama `Page.setInterceptFileChooserDialog` com `enabled=true` e `mode=cancel` na sessão WebView2 que criou.
2. A resposta positiva é verificada antes de a aplicação prosseguir com a navegação.
3. O observador CDP temporário é desativado e desconectado antes da verificação de ownership.
4. Uma terceira sessão CDP, que tenta habilitar a interceptação sem o parâmetro `mode` (caminho legado), recebe o conflito esperado `already enabled with mode`. A CI só registra PASS se essa rejeição ocorrer pelo motivo esperado.
5. O handler de eventos da própria aplicação recebe `Page.fileChooserOpened` no formato browser-process: `frameId`, `mode=selectSingle`, `type=openFile`; o evento não contém `backendNodeId` nem `requestId`. O handler só marca a política como habilitada após validar esse formato.

## Execuções que sustentam o PASS

| Ambiente | Run / job | Commit testado | Runtime / arquitetura | Resultado |
|---|---|---|---|---|
| Windows Server 2022 x64 | [Run 52565732733](https://github.com/lmacrifilho-prog/Capri/actions/runs/52565732733) / job 162644387246 | `60187eb25013209d3009a6e4cf93458c119ce54a` | WebView2 Preview Canary 162.0.4494.0 x64; Capri x64 | SUCCESS |
| Windows 11 ARM64 | [Run 52570200086](https://github.com/lmacrifilho-prog/Capri/actions/runs/52570200086) / job 162659981970 | `49e664ffcd8d1e3fb7e0904d96133431bbc905a0` | WebView2 Preview Canary 162.0.4494.0 ARM64; Capri ARM64 nativo | SUCCESS |

### Evidência do artefato x64

- Artifact: [18165615174](https://github.com/lmacrifilho-prog/Capri/actions/runs/52565732733/artifacts/18165615174)
- ZIP: 260.297 bytes; SHA-256: `9847c4ccba083f1ed01ecca90c5a2c7ff74dd109e28d2708e4ea7c125094a953`.
- `*.capability.txt`: `mode-cancel=accepted`.
- `*.file-chooser-policy.txt`: `enabled=true`.
- `*.file-chooser-event.txt`: evento `Page.fileChooserOpened` com `mode=selectSingle` e `type=openFile`, sem identificadores do renderer.
- `*.embedded-runtime.txt`: runtime 162.0.4494.0, assinatura Authenticode válida, signatário Microsoft Corporation.
- Log do job registra: observador externo desabilitado antes da verificação de ownership; tentativa legada da terceira sessão rejeitada; evento browser-process reconhecido; perfil isolado removido após fechar WebView2; processo terminou com ExitCode 0.

### Evidência do artefato ARM64

- Artifact: [18166806295](https://github.com/lmacrifilho-prog/Capri/actions/runs/52570200086/artifacts/18166806295)
- ZIP: 249.952 bytes; SHA-256: `76a35d3279e693ef74bb8078c6a51b2f2ab7f6ac0ba0fd52e84b53d997dc405a`.
- `*.capability.txt`: `mode-cancel=accepted`.
- `*.file-chooser-policy.txt`: `enabled=true`.
- `*.file-chooser-event.txt`: evento `Page.fileChooserOpened` com `mode=selectSingle` e `type=openFile`, sem identificadores do renderer.
- `*.embedded-runtime.txt`: runtime 162.0.4494.0 ARM64, assinatura Authenticode válida, signatário Microsoft Corporation.
- Log do job confirma a rejeição da tentativa legada por uma terceira sessão, o encerramento limpo do processo e a remoção do perfil isolado.

## Base de código examinada

No commit x64 `60187eb25013209d3009a6e4cf93458c119ce54a`:

- `crates/capri-infrastructure/src/browser_webview.rs`: `start_file_chooser_cancel_probe` envia o comando com `mode=cancel`, valida a resposta do protocolo e registra o evento por `webview.on_dev_tools_protocol_event("Page.fileChooserOpened", ...)`.
- `scripts/dev/test-window-lifecycle.ps1`: encerra a sessão observadora antes do teste de ownership; depois abre uma sessão independente e verifica que a tentativa de modo legado é rejeitada com a mensagem esperada.

## Limites — não promovidos por este PASS

- **Não comprova** que `showOpenFilePicker`, `showSaveFilePicker` e `showDirectoryPicker` sejam cancelados exclusivamente pela sessão do Capri. Na execução usada, a sessão observadora secundária também ativa `mode=cancel` durante os probes FSA; ela poderia causar os `AbortError` observados.
- Os testes são com **Canary Preview**, não com Evergreen Stable em produção.
- O teste ARM64 usa Capri ARM64 e runtime ARM64 nativos; **não** comprova Capri x64 sob emulação no Windows 11 ARM64.
- Não conclui toda a entrega FR-014-BROWSER: permissões por domínio, downloads/uploads, autenticação/sessão e demais requisitos continuam fora do escopo deste diagnóstico.
- Não altera `AC-M0012-01..07`, `FR-014`, `CR-0001`, `B-008`, o estado da missão ou a liberação do browser.

## Próximo teste necessário

Os pipelines atualizados, com observador FSA estritamente passivo e eventos FSA registrados pelo handler da aplicação, permanecem a evidência necessária para decidir se o cancelamento dos três métodos File System Access pode receber um PASS próprio. Até lá, manter esse resultado como `NOT_VERIFIED` para a sessão da aplicação.

## Integridade do repositório

Este registro foi criado em branch de pesquisa separada. Não altera `main`, a branch `integration/M0012-browser-supply-chain`, PR #32 nem a CR-0001.

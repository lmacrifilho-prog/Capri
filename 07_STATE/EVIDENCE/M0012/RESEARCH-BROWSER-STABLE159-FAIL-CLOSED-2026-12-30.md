# Diagnóstico — Stable 159 bloqueia fail-closed evento legado de file chooser

**Data:** 2026-12-30  
**Classificação:** `PASS` de segurança restrito — não é aprovação do Browser nem AC formal.  
**Critério de pesquisa:** `BROWSER-DIAG-02` — quando o runtime WebView2 não fornece o evento browser-process exigido, Capri recusa navegação em vez de aceitar a interceptação legada do renderer.

## Resultado

**PASS — comportamento fail-closed observado em Windows 11 ARM64 com aplicação/runtime x64.**

A execução utilizou:

- Runner: GitHub Actions `windows-11-vs2026-arm64`.
- Host MSVC: `arm64`; target MSVC: `x64`.
- Executável Capri: `x86_64-pc-windows-msvc`.
- WebView2 Evergreen Runtime: `159.0.4402.78`, x64, instalado e verificado por assinatura Microsoft.
- WebView2Loader: `1.0.4443.33`, x64.

O evento efetivamente emitido pelo runtime foi:

```json
{"backendNodeId":1,"frameId":"DE4E8B1413F1176CFC6EEAA8FEDE3FCA","mode":"selectSingle"}
```

A forma do evento contém `backendNodeId` e não contém `type=openFile`; portanto, é a forma legada do renderer, não a forma browser-process necessária para a política.

O artefato inspecionado registra:

- `file-chooser-trigger.txt`: `triggered=true` — o probe sintético ocorreu.
- `file-chooser-event.txt`: evento legado acima.
- `file-chooser-policy.txt`: `enabled=false`.
- Não há marcador de navegação concluída no artefato.
- O script de CI terminou com erro porque a capacidade browser-process era requisito do teste. Essa falha da CI é intencionalmente preservada; o PASS abaixo é apenas para a propriedade separada de recusa segura.

## Por que isso comprova fail-closed

No commit testado `1bf1cec577e7cd49bc6d09655b7787e09d6813c3`, o handler Rust:

1. exige `mode=selectSingle` e `type=openFile`;
2. exige ausência de `backendNodeId` e `requestId`;
3. grava `enabled=false` quando recebe formato legado;
4. só chama `navigate(initial_url)` no ramo que validou o formato browser-process;
5. no ramo legado, registra recusa explícita e não navega.

O artefato observado coincide com esse ramo de recusa. Assim, apesar de o runtime ter exposto o mecanismo legado e o probe ter sido disparado, Capri não promoveu essa capacidade à política aceita nem carregou a URL solicitada.

## Execução e artefato

- Workflow: [Run 52580734603](https://github.com/lmacrifilho-prog/Capri/actions/runs/52580734603).
- Job: `162696700140`, Windows 11 ARM64 / GUI smoke — conclusão `failure` porque o Browser-process chooser não foi suportado por esse runtime.
- Commit testado: `1bf1cec577e7cd49bc6d09655b7787e09d6813c3`.
- Artifact: [18168934759](https://github.com/lmacrifilho-prog/Capri/actions/runs/52580734603/artifacts/18168934759).
- SHA-256 do ZIP: `50e4916a40bac14e50241f43f951f0db5d95fc88bfb84c5305db1be67bb3b9d4`.
- Arquivo de métricas confirma runtime `159.0.4402.78` e host Windows build 26200.
- Logs confirmam runner ARM64, host MSVC ARM64, target x64, runtime x64 e WebView2Loader x64.

## Limites

- Este PASS não demonstra que o Browser funciona com Evergreen Stable 159; o resultado demonstra precisamente a recusa segura quando o runtime só apresenta a forma legada.
- Não prova cancelamento dos três File System Access pickers.
- Não promove `FR-014-BROWSER`, não altera os sete ACs formais do slice MCP e não libera o Browser.
- Não substitui a execução com Canary/Dev que deve provar os eventos browser-process e cancelamento app-owned dos três FSA APIs.

## Estado

`BROWSER-DIAG-02 = PASS` para fail-closed diante do evento legado.  
`FR-014-BROWSER = OPEN`; M0012 permanece `IN_PROGRESS / NOT_READY_FOR_DONE`.

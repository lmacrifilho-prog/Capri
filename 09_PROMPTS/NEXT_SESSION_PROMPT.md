# PROMPT DE CONTINUIDADE — CAPRI / M0012

Continue diretamente a M0012 no GitHub. Repositório `lmacrifilho-prog/Capri`; branch `mission/M0012-discovery-integration`; último HEAD conhecido `7d5847ad7ac6a79680861241a03f270d1e0db6f4`. Outros agentes podem trabalhar simultaneamente: antes de cada escrita, releia branch HEAD/PR/arquivos, use `expected_sha`, fast-forward somente e nunca force-push.

## Snapshot validado — 2026-12-25
- CI PR #1594 / run `51859224284`: Windows x64 + Windows 11 GUI SUCCESS; supply-chain FAIL. Total 2/3 jobs SUCCESS.
- Windows x64: 361 testes workspace + 1 `skill_catalog_import`, Release e Ollama real com streaming `/api/chat` PASS.
- Windows 11 GUI: workspace/import/Release/smoke PASS. Artifact `17878020993` (28 arquivos), SHA-256 `0c8a2226d1c1c7026c32352ec4a20c4e01cc3921ceda21e56a6d2275a06ea4e8`; MCP fixture Disabled/sem conexão, controles não acionados; Agents Approval/Reject/Resume separados; foreground activation não concedida.
- SBOMs CycloneDX 1.6 dos quatro pacotes PASS (468/58/59/153 componentes); artifact `17877342119`. `cargo audit --file Cargo.lock --deny warnings` FAIL para RUSTSEC-2024-0436 (`paste 1.0.15`) e RUSTSEC-2026-0192 (`ttf-parser 0.25.1`). Não ignorar advisories e não enfraquecer o gate.
- Cargo tree target `x86_64-pc-windows-msvc`, root `capri-desktop`, edges `normal,build`: `paste` não está no grafo efetivo; `ttf-parser` está presente via GPUI e renderer Windows. A audit global examina o Cargo.lock inteiro e continua bloqueando.
- 25 metadados de licença transitivos não-SPDX; quatro crates Capri sem `license`. Licença do produto não presumida.
- PR #22 Draft/open, mergeable, HEAD `7d5847a`; PR #16 Draft/open, mergeable, HEAD `43cf5721079c94f94a420580bf6d3895a2c23625`. CI #1596 GUI PASS; x64 ainda em execução na última consulta. CI #1595 x64 também estava em execução. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.
- M0012 IN_PROGRESS / NOT_READY_FOR_DONE; 7/7 AC PASS apenas no slice MCP delimitado. Browser FR-014 continua Must e ausente; CR-0001 aguarda decisão. R2/R8 DNS blocking resolver tem residual. R5 audit bloqueado. B-008 GATED.

## Próximas ações prioritárias
1. Poll CI #1595/#1596 e registrar somente resultados completos; não supor sucesso pelo estado mergeable.
2. Investigar correção upstream de `ttf-parser`: GPUI declara `ttf-parser` como dependência normal. Avaliar migração upstream para `skrifa`/fontations com testes API/Windows; não substituir por override incompatível.
3. Manter `cargo audit --deny warnings`; sem ignore-list, override ou aceitação de advisories sem decisão expressa.
4. Fechar análise das licenças: investigar upstream para 25 strings não-SPDX, não normalizar automaticamente; obter decisão humana sobre licença dos quatro crates Capri.
5. Resolver CR-0001 e FR-014 Browser por decisão humana. Não alterar baseline, não usar perfil/cookies pessoais. Se CR não aprovada, browser continua gate de M0012.
6. Mitigar R2/R8 testando resolver DNS assíncrono e compatibilidade Windows hosts/VPN/split DNS/NRPT; validar timeout/cancelamento/leaks. Não declarar cancelamento total sem prova. Alternativa requer testes e avaliação de supply chain.
7. Reconciliar PR #16–#22 em ordem; comparar diffs/base/head para detectar conflitos; nunca force-push nem mesclar sem autorização.
8. Reexecutar CI Windows x64 + Windows 11 GUI no HEAD documental atualizado e inspecionar artefatos; atualizar Project State, Mission Board, Risk Register e handoff.
9. Não marcar M0012 DONE enquanto Browser/CR, R5, R2/R8, DoD e revisão humana estiverem pendentes.

## Guardrails
- Sem `tools/call`, `resources/read`, OAuth/bearer/secrets, STDIO/child process ou browser pessoal.
- B-008 permanece GATED; sem grants Sensitive/Destructive.
- Antes de cada write, revalidar HEAD e usar expected-SHA lease; nunca force-push.
- Não alterar `main`, não mesclar/fechar PR, não publicar release e não converter PR Draft para Ready sem autorização humana expressa.

## Snapshot mais recente — 2026-12-28 (substitui o snapshot antigo acima)

- Repo: `lmacrifilho-prog/Capri`; missão M0012; PR #32 Draft/open; branch `integration/M0012-browser-supply-chain`. Outros agentes podem atuar em paralelo: releia PR, branch HEAD e arquivos antes de cada escrita; use expected-SHA/fast-forward; nunca force-push.
- CI #1714 / run `52326132352` no HEAD `c824fc218de9559fc01488f39286efad427ec3da`: Windows x64 PASS; RustSec + 4 SBOMs CycloneDX 1.6 PASS; Windows 11 GUI FAIL no gate do seletor.
- Artefato GUI #18064161303 inspecionado: runtime WebView2 Evergreen `159.0.4402.78`; `Page.fileChooserOpened` apresentou `backendNodeId` e `mode=selectSingle`, sem `type`; política `enabled=false`. Navegação não ocorreu. O runtime demonstrou somente interceptação legada, não browser-process cancellation.
- Evidência: `07_STATE/EVIDENCE/M0012/WEBVIEW2-FILE-CHOOSER-RUNTIME-BLOCKER-2026-12-28.md`.
- CDP atual documenta `mode: "cancel"` para interceptar no browser process, incluindo HTML file input e File System Access pickers. A referência cdproto consultada registra `mode` como adicionado em v0.161.4. Runtime 159 aparenta estar abaixo da versão que expõe o contrato; exigir evento real compatível antes de liberar navegação.
- Manter fail-closed. Não aceitar evento legado como equivalente, não remover asserções, não substituir por JavaScript injection ou browser flags sem análise de cobertura/prova.
- PR #32 continua Draft; nenhuma merge ou alteração em `main`. Não aprovar CR-0001 por inferência.
- R5: RustSec e SBOM passaram, mas revisão de licenças/obrigações segue aberta (crates Capri sem metadados SPDX/expressões não normalizadas). R2/R8: DNS do SO permanece bloqueante, não abortável à força. M0012 IN_PROGRESS / NOT_READY_FOR_DONE. B-008 GATED.
 
## Próximas ações prioritárias

1. Identificar, em CI e em release notes/protocolo, a primeira versão WebView2 Evergreen estável que exponha browser-process `Page.setInterceptFileChooserDialog(mode)`; não presumir que o número de Edge/Chromium garante suporte.
2. Adicionar/rodar smoke no runtime que exponha o contrato; exigir evento com `type`, sem `backendNodeId` e sem `requestId` no modo cancel. Manter navegação bloqueada em qualquer falha.
3. Se o runtime estável disponível ainda não suportar, registrar o bloqueio externo e manter FR-014 Must aberto; não enfraquecer o requisito.
4. Fechar revisão formal de licenças e metadados de crates Capri, mantendo cargo audit sem ignores/allowlists.
5. Mitigar R2/R8 com resolver assíncrono cancelável que respeite DNS do Windows (NRPT/VPN/split DNS), com limites de concorrência, timeout e testes de cancelamento/recursos.
6. Reconciliar o restante da pilha de PRs e repetir CI integrada no HEAD atual; inspecionar artefatos antes de promover critérios.
7. Atualizar missão, board, project state, risk register, backlog e handoff; só concluir quando todos os gates Must estiverem PASS ou N/A_APPROVED e riscos aceitos formalmente.

## Guardrails

- Sem merge, push em `main`, fechamento de PR ou conversão de Draft sem autorização humana expressa.
- Sem `tools/call`, `resources/read`, OAuth/bearer/secrets, STDIO/child process ou browser pessoal.
- B-008 GATED; sem grants Sensitive/Destructive.
- Não declarar cancelamento forçado de DNS; não declarar proteção completa do file chooser com evento legado.


## Correção de pesquisa e novo gate de execução — 2026-12-28

- **WebView2:** runtime usado na CI #1714 `159.0.4402.78` era o Stable mais recente em 21/12/2026. A versão `cdproto v0.161.4` é do binding Go, não do Chromium/Edge; não comparar números nem presumir causa pela versão.
- Evento da CI #1714 continua provando apenas o evento renderer/legado (`backendNodeId`, sem `type`). A causa do comportamento permanece aberta.
- Novo commit de código `706995e55b131bb4ad3a84fe5087ec17671775df` adicionou handshake: chama `Page.setInterceptFileChooserDialog` com `enabled=false` e `mode` deliberadamente inválido, exige resposta CDP `InvalidParams/-32602` com `Invalid mode`, e só então tenta `mode: "cancel"` e o evento sintético. Isso evita ativar a interceptação legada caso o runtime ignore o campo. A CI do commit deve ser consultada antes de inferir sucesso.
- Fonte Chromium atual valida mode e retorna `InvalidParams` para valores que não sejam `handle` ou `cancel`; WebView2 expõe resposta assíncrona e objeto JSON do CDP. Referências oficiais: `https://chromium.googlesource.com/chromium/src/+/HEAD/content/browser/devtools/protocol/page_handler.cc` e `https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2?view=webview2-1.0.4402.50`.
- Rama DNS: candidato `rama-dns 0.5.0`, tag commit `0e74a94ad9d8302b635a5f26a41678f46144b57f`, MIT OR Apache-2.0, MSRV 1.97.0. Usa Windows `DnsQueryEx`/callback e `DnsCancelQuery`, com testes upstream de cancelamento e corrida. **Não integrado:** grafo transitivo substancial, defaults de concorrência/rajada ilimitados e parser interno acumula registros antes do adapter. `BoundedDnsResolver` limita consumo da stream, não a alocação interna. Relatório: `07_STATE/EVIDENCE/M0012/WINDOWS-NATIVE-DNS-RESOLVER-REVIEW-2026-12-28.md`.
- M0012-R2/R8 permanecem PARTIAL/OPEN com residual, sem crédito de mitigação; validar lock/audit, hosts, NRPT, VPN/split DNS, timeout/callback/shutdown e resposta A+AAAA antes de adoção.
- M0012-R6 permanece OPEN até CI validar handshake e evento browser-process. Não baixar para um runtime preview em produção e não remover asserções.
- R5 licença segue aberta mesmo com RustSec/SBOM verde. M0012 IN_PROGRESS / NOT_READY_FOR_DONE; PR #32 Draft; `main` não alterada.

### Próximas ações exatas

1. Consultar todos os jobs da CI disparada pelo commit `706995e`; inspecionar logs do job Windows e artefato GUI.
2. Se o probe invalid-mode vier como CDP error JSON no formato esperado, confirmar o comando real e o evento sem `backendNodeId`, com `type=openFile` e sem `requestId`. Se o formato de resposta diferir, ajustar parser/CI por evidência, sempre fail-closed.
3. Se o probe retorna sucesso/ignora parâmetro, marcar runtime incapaz de provar mode e manter navegação bloqueada. Não inferir causa apenas pela versão.
4. Executar protótipo separado do Rama DNS só quando disponível ambiente Cargo 1.100.1 com resolução de dependências e cargo audit; sem merge ou mudança no branch integrado até a avaliação do lock/audit.
5. Manter o resolver atual e R2/R8 abertos enquanto o protótipo não passa em CI Windows e testes de DNS local/NRPT/VPN/split DNS/cancelamento.


## Snapshot vigente — CI #1741 (2026-12-28), substitui as ações anteriores

- Repo `lmacrifilho-prog/Capri`; branch `integration/M0012-browser-supply-chain`; HEAD `796b0715772c07461497fe0cd7f623f937e1fb29`; PR #32 Draft/open, sem merge; main `4940282a88f95b113654cf379df26d96cdd484f2` inalterada.
- CI #1741: Windows x64 SUCCESS (385 testes, Rustfmt, Clippy, Release, Ollama real); RustSec/SBOM SUCCESS; Windows 11 GUI FAILURE no file chooser. Feature graph #48 SUCCESS.
- `cargo audit --deny warnings` passou; paste e ttf-parser ausentes; quatro SBOMs CycloneDX 1.6. R5 OPEN: 25 ocorrências não-SPDX e quatro crates internas sem licença.
- GUI: WebView2 159.0.4402.78; comando `mode=cancel` sem erro, mas evento legado com backendNodeId e sem type; marker enabled=false, navegação não ocorreu. Artifact #18073453703 SHA-256 `65d4d3956d5972544bf81c6cab2e29f3a1dd242f37cec2e870e3edafdd0b0d84`. Evidência #1741 em `07_STATE/EVIDENCE/M0012/CI-RUN-52352022681-2026-12-28.md`.

### Próximas ações prioritárias

1. Reconfirmar branch/PR HEAD antes de cada escrita; agentes paralelos podem estar ativos. Nunca force-push.
2. Investigar combinação exata WebView2 SDK/Runtime e suporte `Page.setInterceptFileChooserDialog(mode=cancel)`, separando CDP, wrapper `windows-webview` e Runtime. Sucesso do comando não basta.
3. Avaliar `PermissionRequested/FileReadWrite` somente para acesso posterior no FSA, não como substituto de interceptação para HTML `input[type=file]` e FSA pickers.
4. Validar futura versão Stable com smoke exigindo type=openFile, ausência de backendNodeId e requestId. Preview somente em CI experimental.
5. Fechar R5 com ledger das 25 expressões e revisão dos quatro crates Capri. Não normalizar automaticamente; obter decisão expressa do titular sobre licença.
6. Manter Rama DNS não integrada. Qualquer protótipo deve usar branch isolada, Cargo.lock gerado por Cargo 1.100.1, audit/SBOM e testes Windows de limites de alocação, concorrência, A/AAAA, NRPT/VPN/split DNS, cancelamento e shutdown.
7. Não declarar M0012 DONE enquanto Browser/FR-014, R5, R2/R8, DoD e revisão humana estiverem abertos.

### Guardrails

Sem merge, alteração de main, fechamento de PR, release, tools/call, resources/read, OAuth/bearer/secrets, STDIO/child process, browser pessoal ou grants Sensitive/Destructive. 7/7 PASS aplica-se somente ao slice MCP delimitado. Fail-closed: enabled=false implica não navegar.


## Atualização factual — Canary 162 / CI #52383561174 (2026-12-28)

- Branch de pesquisa isolada: `research/M0012-webview2-mode-handshake`; commit validado `6426ced30758ae7819e60ce1625ca05a8f3cc01d`.
- Runner Windows Server 2022 x64: Rust 1.100.1, MSVC x64 e Microsoft Edge Canary / WebView2 Preview Runtime `162.0.4482.0` instalados; assinatura Authenticode Microsoft validada. `cargo fmt --check`, Clippy `-D warnings`, testes do workspace e build Release passaram.
- O diagnóstico foi simplificado: não usa mais handshake com parâmetro inválido; envia o comando real `Page.setInterceptFileChooserDialog {"enabled":true,"mode":"cancel"}` e aciona um `input[type=file]` sintético.
- Marcador de capability: `page-enable=accepted`, `mode-cancel=accepted`, `probe=triggered`. Isso prova somente aceitação do comando e disparo do probe, não a aplicação do modo.
- Evento observado: `{"backendNodeId":2,"frameId":"AFDE141D3B49CC34A54A4E2FADD611CA","mode":"selectSingle"}`. O evento não contém `type` nem `requestId`, e contém `backendNodeId`; portanto permanece renderer/legado e não prova interceptação browser-process.
- Policy marker: `enabled=false`; trigger: `triggered=true`. O harness falhou deliberadamente em `scripts/dev/test-window-lifecycle.ps1:542`, encerrou o processo e não iniciou navegação ao destino. O screenshot mostra a shell Capri; o proxy só registrou tráfego de configuração `config.edge.skype.com:443`.
- Artefato CI: [capri-browser-mode-handshake-canary162 #18087646814](https://github.com/lmacrifilho-prog/Capri/actions/runs/52383561174/artifacts/18087646814), SHA-256 `d5be5e57113d369c1b1c43d6d2b1a4197f7d9a97b1ab5b245aa9d3acfd12f44c`.
- Conclusão: R6/FR-014-BROWSER continua OPEN/BLOCKED. Não inferir que o runtime suporta o modo a partir da resposta vazia do comando. Não habilitar navegação nem relaxar as asserções.
- Escopo restante: mesmo uma futura prova browser-process para HTML `input[type=file]` não fechará FSA sem probes individuais de `showOpenFilePicker`, `showSaveFilePicker` e `showDirectoryPicker` em contexto seguro e com user gesture.
- O branch integrado e a PR #32 não receberam código experimental. PR #32 permanece Draft/open/não mesclada; `main` continua `4940282a88f95b113654cf379df26d96cdd484f2`.

## Pesquisa DNS independente — estado de validação

- Branch: `research/M0012-dns-worker-bound`; código `b1728bfce958111599375fceb2043ca401586faa`; workflow dedicado acrescentado no commit `31bd78238628d3fa59d7686db24899c6a5aac2dc`.
- A alteração extrai o helper `run_bounded_dns_lookup` e acrescenta teste determinístico para verificar que um timeout do waiter não libera o único permit enquanto o worker `spawn_blocking` continua ativo; uma segunda resolução não inicia e a vaga só volta após o worker terminar.
- CI Windows x64 run `52384996971` estava em execução no último registro; não promover resultado nem reduzir R2/R8 até fmt/Clippy/test/build passarem e os testes serem inspecionados.
- O teste não afirma cancelamento do resolvedor do SO. O resolvedor atual continua sem cancelamento forçado; o objetivo é provar contenção de workers e evitar fan-out após timeout.


### Próximas ações revistas após Canary 162

1. Não repetir o handshake com parâmetros inválidos: as versões testadas podem aceitar o método e ainda emitir o evento legado. A única prova é o evento real com `type`, sem `backendNodeId` e sem `requestId` no modo cancel.
2. Comparar o protocolo exposto pelo runtime Canary com a versão do CDP usada pelo WebView2 e verificar se o wrapper Rust mantém exatamente a mesma sessão de eventos e comandos. Não atribuir causa só pela versão e não liberar navegação.
3. Pesquisar runtime/SDK ou extensão Chromium que realmente habilite o handler browser-process em WebView2; qualquer mudança deve demonstrar o evento novo, não apenas sucesso de comando.
4. Cobrir individualmente `showOpenFilePicker`, `showSaveFilePicker` e `showDirectoryPicker` após prova inicial de browser-process, com secure context e user gesture.
5. CI DNS #52391503285 passou em Windows x64 após ampliar para 10 s a espera do sinal de início do worker. O teste comprova somente contenção do permit/worker após timeout, sem cancelamento forçado do resolver do SO. Consulte 07_STATE/EVIDENCE/M0012/DNS-WORKER-BOUND-PROOF-2026-12-28.md.
6. Só depois de CI/testes aprovados, preparar um único commit documental integrado com evidências recentes; sempre revalidar branch HEAD/PR/main e usar expected-SHA. Sem merge ou alteração da baseline.

 
## Evidência complementar — contenção do worker DNS após timeout (2026-12-28)

- CI Windows x64: [run #52391503285](https://github.com/lmacrifilho-prog/Capri/actions/runs/52391503285), commit experimental 85abf345134205ac97d771bdbb39352a8ac170b6; conclusão **SUCCESS**.
- Rustfmt, Clippy com -D warnings, testes do workspace e Release build passaram com Rust 1.100.1/MSVC x64. A suíte de capri-infrastructure passou **136/136** testes; o caso novo dns_timeout_keeps_the_single_worker_permit_until_the_os_lookup_exits passou.
- O teste determinístico manteve o único permit ocupado enquanto o worker spawn_blocking aguardava liberação; uma segunda resolução não iniciou, o waiter expirou e, depois da liberação do primeiro worker, uma terceira chamada completou e o permit retornou ao estado disponível.
- A primeira execução [#52384996971](https://github.com/lmacrifilho-prog/Capri/actions/runs/52384996971) falhou apenas porque o worker bloqueante não iniciou dentro da janela curta do teste. A janela do sinal de inicialização foi ampliada para 10 s; a segunda execução passou.
- **Limite:** o teste usa um worker controlado por fixture. Ele comprova a posse do permit e evita fan-out de workers após timeout; não demonstra cancelamento de ToSocketAddrs, não força a interrupção do resolvedor do Windows e não substitui testes NRPT/VPN/split DNS ou de travamento real do resolver.
- Código permanece na branch isolada research/M0012-dns-worker-bound; nada dessa pesquisa foi integrado à PR #32. R2/R8 permanecem **PARTIALLY MITIGATED / RESIDUAL** até validação mais ampla e decisão sobre resolver cancelável.
- Evidência detalhada: 07_STATE/EVIDENCE/M0012/DNS-WORKER-BOUND-PROOF-2026-12-28.md.

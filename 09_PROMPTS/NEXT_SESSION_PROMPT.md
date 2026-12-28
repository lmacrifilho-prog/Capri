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

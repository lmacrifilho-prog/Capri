- **R5 novo gate:** antes de fechar, restaurar `vendor/rav1e/PATENTS` byte a byte de `xiph/rav1e@v0.8.1` (14 U+FFFD em 7 linhas foram confirmados), confirmar AV1 no build de release e inclusão do AOM Patent License em legal notices/binários quando aplicável. Backport dos 32 macro callsites passou comparação estática; não assumir que isso encerra R5. Report: https://github.com/lmacrifilho-prog/Capri/blob/research/M0012-app-owned-browser-cancel-proof/07_STATE/EVIDENCE/M0012/R5-RAV1E-PATENT-NOTICE-INTEGRITY-2026-12-30.md.
# PROMPT DE CONTINUIDADE — CAPRI / M0012

Continue diretamente a M0012 no repositório oficial `lmacrifilho-prog/Capri`, usando a conta GitHub Primary. O branch documental de pesquisa é `research/M0012-app-owned-browser-cancel-proof`, HEAD `ad4318bfc894183a0bcf1119666e46cbf6ae3979`. A PR #32 continua na branch `integration/M0012-browser-supply-chain`, head `be55c661c60d0ded69924678f06a30c4f02e7be7`; não confundir as branches. `main` permanece `4940282a88f95b113654cf379df26d96cdd484f2`.

## Snapshot prioritário — 2026-12-30
- FSA matrix: Canary Preview 162.0.4496.0 passed all three picker APIs on x64 and ARM64 with typed app-owned browser-process events and AbortError; Dev 161 omitted event `type`; Evergreen Stable 159.0.4402.78 returned enabled=false/fail-closed. Do not claim Stable pass. Report: https://github.com/lmacrifilho-prog/Capri/blob/research/M0012-app-owned-browser-cancel-proof/07_STATE/EVIDENCE/M0012/BROWSER-FSA-RUNTIME-COMPATIBILITY-MATRIX-2026-12-30.md.
- Microsoft release schedule: Stable 160 planned 07/01/2027 and Stable 162 planned 04/02/2027; Canary Preview is not production Stable.
- RustSec: integration lock has zbus 6.9.0, RUSTSEC-2026-0740. Experiment zbus 6.11.1 and related crate updates passed cargo audit, but have not been applied to integration lock. No advisory suppression.
- rav1e PATENTS stays corrupt (14 U+FFFD / 7 lines); 4 internal crates have no license decision. B-013 and B-016 remain open.
- DNS shared gate branch d8329ead19152a76e7b006d247be41c7b9856742 is running CI; do not push until run completes. Cross-subsystem gate test must be reviewed and Windows validation complete.
- FSA matrix: Canary Preview 162.0.4496.0 passed all three picker APIs on x64 and ARM64 with typed app-owned browser-process events and AbortError; Dev 161 omitted the event `type`; Evergreen Stable 159.0.4402.78 returned enabled=false/fail-closed. Do not claim Stable pass. Report: https://github.com/lmacrifilho-prog/Capri/blob/research/M0012-app-owned-browser-cancel-proof/07_STATE/EVIDENCE/M0012/BROWSER-FSA-RUNTIME-COMPATIBILITY-MATRIX-2026-12-30.md.
- Microsoft release schedule: Stable 160 planned 07/01/2027 and Stable 162 planned 04/02/2027; Canary preview is not production Stable.
- RustSec: integration lock has zbus 6.9.0, RUSTSEC-2026-0740. Experiment zbus 6.11.1 and related crate updates passed cargo audit, but have not been applied to integration lock. No advisory suppression.
- rav1e PATENTS stays corrupt (14 U+FFFD/7 lines); 4 internal crates have no license decision. B-013 and B-016 remain open.
- DNS shared gate branch d8329ead19152a76e7b006d247be41c7b9856742 is running CI; don't push until run completes. Cross-subsystem gate test must be reviewed and Windows validation complete.
- R5 adicional: restaurar `vendor/rav1e/PATENTS` byte a byte a partir de `xiph/rav1e@v0.8.1`; 14 U+FFFD foram confirmados em sete linhas. Ver https://github.com/lmacrifilho-prog/Capri/blob/research/M0012-app-owned-browser-cancel-proof/07_STATE/EVIDENCE/M0012/R5-RAV1E-PATENT-NOTICE-INTEGRITY-2026-12-30.md.

- Estado M0012: **IN_PROGRESS / NOT_READY_FOR_DONE**. 7/7 AC PASS somente no slice MCP; FR-014 Browser é Must e segue bloqueante.
- FSA runs queued: Canary x64 `52853567798`; Canary Win11 ARM64 `52853293665`; Evergreen Stable 159 `52852566002`; Dev 161 `52847356061`.
- PR #32 integrated validation `52844690388` pending; feature graph `52844690363` queued. Não declarar resultado sem logs/artifacts.
- GitHub Status update 2026-12-30 22:56 UTC: incident "Run start delays for Actions runners" remains in Investigating / Actions Degraded Performance; mitigation is rolling out broadly and faster run starts are seen on pods where applied (official: https://www.githubstatus.com). This is service-level recovery only; Capri workflow runs last queried still had no status change since 22:31 UTC.
- Stable Evergreen conhecido 159.0.4402.78 falhou em demonstrar browser-process mode; legado event com backendNodeId/type ausente deve falhar fechado. Canary/Dev não substituem Stable de produção.
- Sessão Browser fecha manualmente pela janela do SO e encerra WebView2/proxy/tenta remover perfil temporário; painel não retém handle central nem tem stop/revoke central.
- R2/R8: resolver atual usa `ToSocketAddrs` bloqueante com deadline/gate. Auditoria `rama-dns 0.5.0` identificou concorrência liberada quando stream é abandonado antes da callback native, parser sem limite de alocação interno, e semântica single-label não forçada a FQDN. NÃO integrar diretamente.
- R5: audit/SBOM anterior passou, mas quatro crates Capri continuam sem licença explícita e revisão de obrigações transitive permanece. Não inventar license.
- CR-0001 é DRAFT / AWAITING HUMAN DECISION; não alterar FR-014 Must por inferência.
- B-008 permanece GATED; nenhum tools/call, resources/read, OAuth/bearer/secrets, STDIO/child process, browser pessoal ou grants Sensitive/Destructive.
- Evidência nova DNS: https://github.com/lmacrifilho-prog/Capri/blob/research/M0012-app-owned-browser-cancel-proof/07_STATE/EVIDENCE/M0012/WINDOWS-DNS-RAMA-0.5.0-DEEP-AUDIT-2026-12-30.md

## Próxima sequência recomendada
- **R2/R8 gate:** two independent capacity-1 statics mean aggregate up to two blocked DNS workers (MCP and Browser). Do not rely on the older “global one slot” wording. Centralize/inject a single Arc<Semaphore> and add a mixed MCP↔Browser saturation test plus timeout retention test; see https://github.com/lmacrifilho-prog/Capri/blob/research/M0012-app-owned-browser-cancel-proof/07_STATE/EVIDENCE/M0012/WINDOWS-DNS-CROSS-SUBSYSTEM-GATE-AUDIT-2026-12-30.md.

1. Consultar os seis run IDs listados acima uma vez, inspecionar jobs/logs/artifacts para qualquer execução que tenha começado; não fazer novo push nas branches dos probes enquanto workflows com cancel-in-progress estiverem aguardando.
2. Se Canary/Dev passarem, atualizar apenas evidência diagnóstica; não promover FR-014. Exigir resultado em Evergreen Stable para os três pickers (open/save/directory) com evento browser-process emitido pelo handler da Capri, mode selectSingle, tipos openFile/saveFile/directory, sem backendNodeId/requestId e promessas rejeitadas com AbortError. Observer deve permanecer passivo durante probes.
3. Para DNS, não adicionar dependência a Cargo.toml ainda. Qualquer PoC isolada requer lease global mantida no estado nativo até callback final, parser interno cap 32 com rejeição da RRset inteira, FQDN-only/TREAT_AS_FQDN, gate compartilhado MCP/Browser, testes x64+ARM64 de cancelamento/NRPT/VPN/HOSTS/network changes, lock/audit/SBOM/MSRV/license.
4. Resolver R5 por meio de ledger de licenças e decisão expressa do titular para os quatro crates internos; não mudar metadados sem aprovação.
5. Manter R2/R8 como residual até cancelamento real comprovado ou aceitação formal; não alegar cancelamento forçado.
6. Revisar PR #32 file-by-file e DoD após CI completo; não mesclar, fechar ou rebasear sem autorização explícita.
7. M0012 só pode ser DONE com FR-014 atendido (ou CR-0001 aprovado com requisito Must ainda mantido para missão futura), R5 resolvido, R2/R8 resolvidos/aceitos corretamente, CI completa, artefatos inspecionados, todos ACs obrigatórios PASS/N/A_APPROVED e revisão humana.

## Guardrails

Nunca force-push, nunca enfraquecer política de segurança, nunca ocultar advisory, nunca atribuir licença por suposição, nunca ativar ferramentas MCP remotas, OAuth/bearer/secrets, STDIO/child processes, Browser pessoal ou grants Sensitive/Destructive. Sem merge/release/alteração da baseline ou aceitação de risco sem aprovação específica. Antes de qualquer escrita, verificar HEAD, PR e SHA dos arquivos para evitar conflito concorrente.

---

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
